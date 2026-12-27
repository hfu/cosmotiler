# tests/fixtures/projections.tsv: points of each projected CRS read from GeoTIFFs, by PROJ (pyproj).
from pyproj import CRS, Transformer

R = lambda a, b: range(a, b + 1)
codes = [*R(32601, 32660), *R(32701, 32760), *R(26901, 26923), *R(6328, 6348), *R(25828, 25838), *R(31965, 31985), *R(28348, 28358),
         *R(7846, 7859), *R(3097, 3101), *R(6688, 6692), *R(2443, 2461), *R(6669, 6687), *R(5185, 5188), 5179, 2193, 3031, 3976, 3413, 3995]
print("epsg\tlon\tlat\teasting\tnorthing")
for code in codes:
    crs = CRS.from_epsg(code)
    t = Transformer.from_crs(crs.geodetic_crs, crs, always_xy=True)
    p = {q.name: q.value for q in crs.coordinate_operation.params}
    lon0 = p.get("Longitude of natural origin", p.get("Longitude of origin"))
    polar = "Latitude of standard parallel" in p
    if polar:
        s = 1 if p["Latitude of standard parallel"] > 0 else -1
        points = [(lon0 + 130, 61.5 * s), (lon0 - 77, 89.9 * s), (lon0 + 10, 40 * s)]
    else:
        lat0 = p["Latitude of natural origin"] or (-40 if p["False northing"] else 40)
        points = [(lon0 + 2.9, lat0 + 1.3), (lon0 - 3.4, lat0 - 17), (lon0 + 0.01, lat0 + 33)]
    for lon, lat in points:
        lon, lat = round((lon + 180) % 360 - 180, 6), round(lat, 6)
        x, y = t.transform(lon, lat)
        print(f"{code}\t{lon:.6f}\t{lat:.6f}\t{x:.4f}\t{y:.4f}")
