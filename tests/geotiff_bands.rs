//! GeoTIFFs whose samples are not plain gray, RGB or RGBA (`tests/fixtures/geotiff`, made by GDAL):
//! every pixel is what `make.py` drew, read whole and by chunks.

use std::path::PathBuf;

use cosmotiler::core::body;
use cosmotiler::raster::geotiff::{TiledGeoTiff, read_imagery_geotiff};
use cosmotiler::raster::grid::{ImagerySource, Resampling};

const W: usize = 48;
const H: usize = 32;

fn check(name: &str, tolerance: u8, expected: impl Fn(usize, usize) -> [u8; 4]) {
    let path = PathBuf::from("tests/fixtures/geotiff").join(format!("{name}.tif"));
    let whole = read_imagery_geotiff(&path).unwrap_or_else(|e| panic!("{name}: {e:#}"));
    assert_eq!((whole.width, whole.height), (W, H), "{name}");
    let chunks = TiledGeoTiff::open_on(&path, body::default_body(), 1 << 20).unwrap();
    for y in 0..H {
        for x in 0..W {
            let at = (y * W + x) * 4;
            let got: [u8; 4] = whole.data[at..at + 4].try_into().unwrap();
            let want = expected(x, y);
            assert_eq!(got[3], want[3], "{name}: opacity at {x},{y}");
            if want[3] > 0 {
                assert!((0..3).all(|b| got[b].abs_diff(want[b]) <= tolerance), "{name}: {got:?} at {x},{y}, not {want:?}");
            }
            let (lon, lat) = (130.0 + (x as f64 + 0.5) * 0.5, 45.0 - (y as f64 + 0.5) * 0.5);
            assert_eq!(chunks.sample(lon, lat, Resampling::Nearest), Some(got), "{name}: by chunks at {x},{y}");
        }
    }
    chunks.check_error().unwrap();
}

fn rgb(x: usize, y: usize) -> [u8; 4] {
    [(x * 5) as u8, (y * 8) as u8, ((x + y) * 3) as u8, 255]
}

fn masked(x: usize, y: usize) -> [u8; 4] {
    let [r, g, b, _] = rgb(x, y);
    [r, g, b, if x < 20 { 0 } else { 255 }]
}

#[test]
fn palette_of_4_bits_with_nodata() {
    check("palette4", 0, |x, y| {
        let i = (x / 4 + y / 4) % 16;
        [(i * 17) as u8, (255 - i * 17) as u8, (i * 71 % 256) as u8, if i == 3 { 0 } else { 255 }]
    });
}

#[test]
fn ycbcr_jpeg_with_a_mask() {
    check("ycbcr-mask", 12, masked);
}

#[test]
fn strips_with_a_mask() {
    check("strips-mask", 0, masked);
}

#[test]
fn bands_of_their_own() {
    check("bands-float", 0, rgb);
    check("bands-tiled", 0, rgb);
}

/// Horizontal differencing with a fourth band was read as noise.
#[test]
fn bands_beyond_the_third_are_left_out() {
    check("infrared", 0, rgb);
    check("infrared-16", 0, rgb);
}

#[test]
fn gray_with_opacity() {
    check("gray-alpha", 0, |x, y| {
        let [g, _, _, a] = masked(x, y);
        [g, g, g, a]
    });
}

/// Whether Float32 values go to 1 or to 255 is told by the largest of the whole image, though it
/// be in one chunk only.
#[test]
fn float_bands_are_scaled_by_the_whole_image() {
    use tiff::encoder::{TiffEncoder, colortype::Gray32Float};
    use tiff::tags::Tag;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dark.tif");
    // Two bands, brightness and opacity, in 64 strips; only the 6th is bright.
    let mut enc = TiffEncoder::new(std::fs::File::create(&path).unwrap()).unwrap();
    let mut img = enc.new_image::<Gray32Float>(4, 64).unwrap();
    img.rows_per_strip(1).unwrap();
    img.encoder().write_tag(Tag::ModelPixelScaleTag, &[1.0, 1.0, 0.0][..]).unwrap();
    img.encoder().write_tag(Tag::ModelTiepointTag, &[0.0; 6][..]).unwrap();
    let v: Vec<f32> = (0..64).flat_map(|y| [if y == 5 { 200.0 } else { 1.0 }; 4]).collect();
    img.write_data(&v).unwrap();
    // Say that it is 2 pixels wide with 2 bands.
    let mut b = std::fs::read(&path).unwrap();
    let u = |b: &[u8], at: usize, n: usize| b[at..at + n].iter().rev().fold(0usize, |v, &x| v << 8 | usize::from(x));
    let ifd = u(&b, 4, 4);
    for e in (0..u(&b, ifd, 2)).map(|k| ifd + 2 + k * 12) {
        if matches!(u(&b, e, 2), 256 | 277) {
            b[e + 8] = 2;
        }
    }
    std::fs::write(&path, b).unwrap();
    let g = read_imagery_geotiff(&path).unwrap();
    assert_eq!(g.width, 2);
    assert_eq!(&g.data[..4], &[1, 1, 1, 255], "0-255 values taken for 0-1");
    assert_eq!(g.data[5 * 8], 200);
}
