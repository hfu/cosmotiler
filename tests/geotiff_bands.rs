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
