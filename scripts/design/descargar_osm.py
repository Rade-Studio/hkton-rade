"""Descarga una vez de OpenStreetMap (Overpass) las vías principales, ríos, cuerpos de agua y costa del
territorio, simplificados, para el mapa base del lienzo de diseño.

Uso: python3 scripts/design/descargar_osm.py . design/panel-funcionario/datos/osm.json [URL_OVERPASS]
Datos: © OpenStreetMap contributors, licencia ODbL (citar en cualquier vista que los muestre).
"""
import json, sys, urllib.request, urllib.parse, csv
raiz, salida = sys.argv[1], sys.argv[2]
g = json.load(open(f"{raiz}/docs/sample_datos_reto_prevencion/zonas_amenaza.geojson", encoding="utf-8"))
lon, lat = [], []
for f in g["features"]:
    cs = f["geometry"]["coordinates"]
    pts = cs[0] if f["geometry"]["type"] == "Polygon" else cs
    lon += [c[0] for c in pts]; lat += [c[1] for c in pts]
for r in csv.DictReader(open(f"{raiz}/docs/sample_datos_reto_prevencion/inmuebles.csv", encoding="utf-8")):
    a, b = float(r["latitud"]), float(r["longitud"])
    if a < 0: a, b = b, a
    lat.append(a); lon.append(b)
m = 0.03
S, N, W, E = min(lat) - m, max(lat) + m, min(lon) - m, max(lon) + m
bb = f"{S:.4f},{W:.4f},{N:.4f},{E:.4f}"
q = f"""[out:json][timeout:90];
(way["highway"~"^(motorway|trunk|primary|secondary|tertiary)$"]({bb});
 way["waterway"~"^(river|canal|stream)$"]({bb});
 way["natural"="coastline"]({bb});
 way["natural"="water"]({bb}););
out geom;"""
req = urllib.request.Request((sys.argv[3] if len(sys.argv) > 3 else "https://overpass-api.de/api/interpreter"), data=urllib.parse.urlencode({"data": q}).encode(),
                             headers={"User-Agent": "territorio-previene/0.1 (hackaton, mapa base del lienzo)"})
d = json.load(urllib.request.urlopen(req, timeout=120))

def dp(p, tol):  # Douglas-Peucker en grados
    if len(p) < 3: return p
    (x1, y1), (x2, y2) = p[0], p[-1]
    dx, dy = x2 - x1, y2 - y1; L = (dx * dx + dy * dy) ** .5 or 1e-12
    k, dm = 0, 0
    for i in range(1, len(p) - 1):
        dd = abs(dy * p[i][0] - dx * p[i][1] + x2 * y1 - y2 * x1) / L
        if dd > dm: k, dm = i, dd
    if dm > tol: return dp(p[:k + 1], tol)[:-1] + dp(p[k:], tol)
    return [p[0], p[-1]]

clase = {"motorway": "principal", "trunk": "principal", "primary": "principal", "secondary": "secundaria", "tertiary": "terciaria"}
out = {"fuente": "© OpenStreetMap contributors (ODbL), vía Overpass API", "bbox": [W, S, E, N], "vias": {}, "agua_lineas": [], "agua_areas": [], "costa": []}
for e in d["elements"]:
    p = dp([(round(x["lon"], 5), round(x["lat"], 5)) for x in e.get("geometry", [])], 0.00006)
    t = e.get("tags", {})
    if "highway" in t: out["vias"].setdefault(clase[t["highway"]], []).append(p)
    elif t.get("natural") == "coastline": out["costa"].append(p)
    elif t.get("natural") == "water": out["agua_areas"].append(p)
    else: out["agua_lineas"].append(p)
json.dump(out, open(salida, "w"), separators=(",", ":"))
print("bbox", bb, "| vías", {k: len(v) for k, v in out["vias"].items()}, "| agua líneas", len(out["agua_lineas"]), "áreas", len(out["agua_areas"]), "| costa", len(out["costa"]))
