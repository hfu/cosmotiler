# The GeoTIFFs of this folder, for tests/geotiff_bands.rs. With GDAL 3.9: python3 make.py
import numpy as np
from osgeo import gdal, osr

gdal.UseExceptions()
gdal.SetConfigOption("GDAL_TIFF_INTERNAL_MASK", "YES")
W, H = 48, 32
y, x = np.mgrid[0:H, 0:W]
RGBI = [x * 5, y * 8, (x + y) * 3, 255 - x * 5]
TILES = ["TILED=YES", "BLOCKXSIZE=16", "BLOCKYSIZE=16"]
crs = osr.SpatialReference()
crs.ImportFromEPSG(4326)


def make(name, bands, options, kind=gdal.GDT_Byte, mask=False, colours=None, nodata=None):
    t = gdal.GetDriverByName("GTiff").Create(name + ".tif", W, H, len(bands), kind, options)
    t.SetProjection(crs.ExportToWkt())
    t.SetGeoTransform((130, 0.5, 0, 45, 0, -0.5))
    if colours:
        table = gdal.ColorTable()
        for i, c in enumerate(colours):
            table.SetColorEntry(i, c)
        t.GetRasterBand(1).SetColorTable(table)
    for i, b in enumerate(bands):
        if nodata is not None:
            t.GetRasterBand(i + 1).SetNoDataValue(nodata)
        t.GetRasterBand(i + 1).WriteArray(b)
    if mask:
        t.CreateMaskBand(gdal.GMF_PER_DATASET)
        t.GetRasterBand(1).GetMaskBand().WriteArray(np.where(x < 20, 0, 255).astype("uint8"))


byte = [b.astype("uint8") for b in RGBI]
make("palette4", [((x // 4 + y // 4) % 16).astype("uint8")], TILES + ["NBITS=4", "COMPRESS=DEFLATE"],
     colours=[(i * 17, 255 - i * 17, i * 71 % 256) for i in range(16)], nodata=3)
make("ycbcr-mask", byte[:3], TILES + ["COMPRESS=JPEG", "PHOTOMETRIC=YCBCR", "JPEG_QUALITY=95"], mask=True)
make("strips-mask", byte[:3], ["COMPRESS=DEFLATE"], mask=True)
make("bands-float", [b.astype("float32") for b in RGBI[:3]], ["INTERLEAVE=BAND", "BLOCKYSIZE=5", "COMPRESS=DEFLATE", "PREDICTOR=3"], gdal.GDT_Float32)
# Tiles that end beyond the last row, in bands of their own.
make("bands-tiled", byte[:3], ["INTERLEAVE=BAND", "TILED=YES", "BLOCKXSIZE=32", "BLOCKYSIZE=48", "COMPRESS=LZW"])
make("infrared", byte, TILES + ["PHOTOMETRIC=RGB", "ALPHA=NO", "COMPRESS=DEFLATE", "PREDICTOR=2"])
make("infrared-16", [(b * 257).astype("uint16") for b in RGBI], TILES + ["PHOTOMETRIC=MINISBLACK", "ALPHA=NO", "COMPRESS=DEFLATE"], gdal.GDT_UInt16)
make("gray-alpha", [byte[0], np.where(x < 20, 0, 255).astype("uint8")], ["PHOTOMETRIC=MINISBLACK", "ALPHA=YES", "COMPRESS=DEFLATE"])
