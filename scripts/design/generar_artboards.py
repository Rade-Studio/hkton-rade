"""Genera las artboards de gentle-design con datos reales del motor.

Uso (desde la raíz del repo, después de correr el motor):
    python3 scripts/design/generar_artboards.py

Cada artboard es la app completa en una dirección visual, con todas sus pestañas:
Mapa, Plan por zona, Alertas, Calidad de datos y Consulta pública (más la ficha para la familia).
El plan se SIMULA aquí con las reglas propuestas en docs/diseno.md (sección 2.1); cuando se
aprueben, el motor (crates/riesgo) las implementa de verdad.
"""

import csv
import json
import math
from collections import defaultdict
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[2]
SALIDAS = RAIZ / "salidas"
DATOS = RAIZ / "docs" / "sample_datos_reto_prevencion"
DESTINO = RAIZ / "design" / "panel-funcionario"

NIVELES = ["critico", "alto", "medio", "bajo"]
NOMBRE_NIVEL = {"critico": "Crítico", "alto": "Alto", "medio": "Medio", "bajo": "Bajo"}
NOMBRE_TIPO = {"inundacion": "Inundación", "deslizamiento": "Deslizamiento", "incendio_forestal": "Incendio forestal"}


def leer_csv(nombre):
    with open(DATOS / nombre, encoding="utf-8") as f:
        return list(csv.DictReader(f))


inmuebles = json.loads((SALIDAS / "inmuebles.json").read_text(encoding="utf-8"))
indicadores = json.loads((SALIDAS / "indicadores.json").read_text(encoding="utf-8"))
zonas_geo = json.loads((SALIDAS / "zonas.geojson").read_text(encoding="utf-8"))
calidad = json.loads((SALIDAS / "calidad.json").read_text(encoding="utf-8"))
P = json.loads((SALIDAS / "pesos.json").read_text(encoding="utf-8"))
hogares, estaciones, lluvia, eventos, costos_csv = (
    leer_csv("hogares.csv"), leer_csv("estaciones_lluvia.csv"), leer_csv("lluvia_horaria_sep2026.csv"),
    leer_csv("eventos_historicos.csv"), leer_csv("costos_referencia.csv"))
RAW = {}
for r in leer_csv("inmuebles.csv"):
    RAW.setdefault(r["id_inmueble"], r)
COSTO = {r["intervencion"]: float(r["costo_referencia_cop"]) / 1e6 for r in costos_csv}  # millones COP
C_REUB = COSTO["Reubicación de vivienda (VIP/VIS)"]
C_MEJ = COSTO["Mejoramiento estructural de vivienda"]
C_VISITA = COSTO["Visita técnica de evaluación"]
C_CANAL = COSTO["Obra de control de inundaciones (canalización de cauce)"]
C_MURO = COSTO["Muro de contención en ladera"] + COSTO["Drenaje y manejo de aguas en ladera"]
C_FRANJA = COSTO["Franja cortafuego y limpieza de vegetación"]

# ------------------------------------------------------------------ zonas y geometría

zonas = {}
for f in zonas_geo["features"]:
    p = f["properties"]
    z = zonas.setdefault(p["id_zona"], {"id": p["id_zona"], "nombre": p["nombre_zona"], "tipo": p["tipo_amenaza"],
                                         "localidad": p["localidad"], "barrios": p["barrios"],
                                         "umbral": p.get("umbral_lluvia_mm_h"), "alta": None, "media": None, "cauce": None})
    if p["elemento"] == "zona":
        z[p["nivel_amenaza"]] = f["geometry"]["coordinates"][0]
    else:
        z["cauce"] = f["geometry"]["coordinates"]

LAT0 = 10.98
M_LAT, M_LON = 110574.0, 111320.0 * math.cos(math.radians(LAT0))


def metros(c):
    return c[0] * M_LON, c[1] * M_LAT


def largo(linea):
    pts = [metros(c) for c in linea]
    return sum(math.dist(a, b) for a, b in zip(pts, pts[1:]))


def area_ha(anillo):
    pts = [metros(c) for c in anillo]
    return abs(sum(x1 * y2 - x2 * y1 for (x1, y1), (x2, y2) in zip(pts, pts[1:] + pts[:1]))) / 2 / 10000


def lado_mayor(anillo):
    xs, ys = zip(*(metros(c) for c in anillo))
    return max(max(xs) - min(xs), max(ys) - min(ys))


def obra_zona(z):
    if z["tipo"] == "inundacion":
        m = largo(z["cauce"])
        return {"nombre": "Canalización de cauce", "cant": round(m), "unidad": "m", "costo": m * C_CANAL}
    if z["tipo"] == "deslizamiento":
        m = lado_mayor(z["alta"])
        return {"nombre": "Muro de contención y drenaje", "cant": round(m), "unidad": "m", "costo": m * C_MURO}
    ha = area_ha(z["media"]) - area_ha(z["alta"])
    return {"nombre": "Franja cortafuego", "cant": round(ha, 1), "unidad": "ha", "costo": ha * C_FRANJA}


# ------------------------------------------------------------------ simulación del plan (reglas propuestas)

NV = {"alta": P["nivel_alta"], "media": P["nivel_media"], "baja": P["nivel_baja"]}


def lineal(x, cerca, lejos, minimo):
    t = min(max((x - cerca) / (lejos - cerca), 0.0), 1.0)
    return 1.0 - t * (1.0 - minimo)


def num(v):
    return float(v) if v not in ("", None) else None


def intensidad(tipo, raw, mas_vegetacion=0.0, muro=None):
    m = P["intensidad_min"]
    if tipo == "inundacion":
        x = num(raw["distancia_cauce_m"])
        return 0.5 * (1 + m) if x is None else lineal(x, P["cauce_cerca_m"], P["cauce_lejos_m"], m)
    if tipo == "deslizamiento":
        x = num(raw["pendiente_terreno_pct"])
        base = 0.5 * (1 + m) if x is None else lineal(x, P["pendiente_alta_pct"], P["pendiente_baja_pct"], m)
        tiene = raw["tiene_muro_contencion"] == "True" if muro is None else muro
        return base * P["factor_muro"] if tiene else base
    x = num(raw["distancia_vegetacion_m"])
    return 0.5 * (1 + m) if x is None else lineal(x + mas_vegetacion, P["vegetacion_cerca_m"], P["vegetacion_lejos_m"], m)


def nivel(p):
    if p >= P["umbral_critico"]:
        return "critico"
    if p >= P["umbral_alto"]:
        return "alto"
    return "medio" if p >= P["umbral_medio"] else "bajo"


for i in inmuebles:
    raw, c = RAW[i["id"]], i["componentes"]
    a, vf, vs = c["amenaza"], c["vulnerabilidad_fisica"], c["vulnerabilidad_social"]
    it = intensidad(i["tipo_amenaza"], raw)
    nv = NV[i["nivel_amenaza"]]
    hist = (a - P["a_nivel"] * nv - P["a_intensidad"] * it) / P["a_historial"]
    aportes = {x["variable"]: x["puntos"] for x in i["aportes"]}
    i["obra"] = None
    if i["nivel"] == "critico" and i["nivel_amenaza"] == "alta" and it >= 0.85 and vf >= 0.6 and i["personas"] > 0:
        i["medida"], pp = "reubicar", 0.0
    elif i["nivel"] in ("critico", "alto"):
        if a >= P["w_fisica"] * vf + P["w_social"] * vs:
            i["medida"] = "obra"
            nv2 = NV["media"] if i["nivel_amenaza"] == "alta" and i["tipo_amenaza"] != "incendio_forestal" else nv
            if i["tipo_amenaza"] == "inundacion":
                it2 = it * 0.5
            elif i["tipo_amenaza"] == "deslizamiento":
                it2 = intensidad("deslizamiento", raw, muro=True)
            else:
                it2 = intensidad("incendio_forestal", raw, mas_vegetacion=100.0)
            a2 = P["a_nivel"] * nv2 + P["a_intensidad"] * it2 + P["a_historial"] * hist
            pp = i["puntaje"] * a2 / a
        else:
            i["medida"] = "mejoramiento"
            pp = max(0.0, i["puntaje"] - aportes.get("material_predominante", 0) - aportes.get("estado_estructural", 0))
    elif "construccion_nueva" in i["calidad"] or (
            i["tipo_ocupacion"] == "Informal" and not raw["fecha_ultima_visita"] and i["nivel_amenaza"] == "alta"):
        i["medida"], pp = "vigilar", i["puntaje"]
    else:
        i["medida"], pp = "comunicar", i["puntaje"]
    i["puntaje_con_plan"] = round(pp, 1)
    i["nivel_con_plan"] = nivel(round(pp, 1))

conteo_medidas = defaultdict(int)
for i in inmuebles:
    conteo_medidas[i["medida"]] += 1

MED_ORDEN = ["reubicar", "obra", "mejoramiento", "vigilar", "comunicar"]
plan = []
por_zona = defaultdict(list)
for i in inmuebles:
    por_zona[i["id_zona"]].append(i)
for zid, xs in por_zona.items():
    z = zonas[zid]
    mez = {m: sum(1 for i in xs if i["medida"] == m) for m in MED_ORDEN}
    ca_al = [i for i in xs if i["nivel"] in ("critico", "alto")]
    personas_med = {m: sum(i["personas"] for i in (ca_al or xs) if i["medida"] == m) for m in MED_ORDEN}
    principal = max(MED_ORDEN, key=lambda m: (personas_med[m], -MED_ORDEN.index(m)))
    obra = obra_zona(z) if mez["obra"] else None
    costo = mez["reubicar"] * C_REUB + mez["mejoramiento"] * C_MEJ + mez["vigilar"] * C_VISITA + (obra["costo"] if obra else 0)
    vul = lambda i: i["menores_5"] + i["adultos_mayores"] + i["discapacidad"]
    beneficio = sum((i["puntaje"] - i["puntaje_con_plan"]) * (1 + vul(i)) for i in xs)
    crit_a = [i for i in xs if i["nivel"] == "critico"]
    crit_d = [i for i in xs if i["nivel_con_plan"] == "critico"]
    bajan = [i for i in ca_al if NIVELES.index(i["nivel_con_plan"]) > NIVELES.index(i["nivel"])]
    partes = []
    if mez["reubicar"]:
        partes.append(f"{mez['reubicar']} reubicaciones: viviendas críticas en amenaza alta, sitio no mitigable y vivienda frágil")
    if obra:
        partes.append(f"{obra['nombre'].lower()} ({obra['cant']:,} {obra['unidad']}): la amenaza domina en {mez['obra']} inmuebles críticos o altos".replace(",", "."))
    if mez["mejoramiento"]:
        partes.append(f"{mez['mejoramiento']} mejoramientos: domina la fragilidad de la vivienda")
    if mez["vigilar"]:
        partes.append(f"{mez['vigilar']} visitas de control de ocupación (construcciones 2026 o informales sin visita)")
    regla = ("; ".join(partes) or "Sin inmuebles críticos ni altos: comunicar a las familias") + "."
    regla = regla[0].upper() + regla[1:]
    plan.append({
        "z": zid, "tipo": z["tipo"], "med": principal, "mez": mez, "obra": obra, "costo": round(costo, 1),
        "ncrub": len(ca_al), "creub": round(len(ca_al) * C_REUB, 1),
        "ca": len(crit_a), "cd": len(crit_d),
        "pa": sum(i["personas"] for i in crit_a), "pd": sum(i["personas"] for i in crit_d),
        "va": sum(vul(i) for i in crit_a), "vd": sum(vul(i) for i in crit_d),
        "pprot": sum(i["personas"] for i in bajan), "beneficio": beneficio,
        "ratio": beneficio / costo if costo else 0.0, "regla": regla,
    })
# Decisión del líder (2026-12-09): primero críticos atendidos; el costo se muestra pero no ordena.
plan.sort(key=lambda r: (-r["ca"], -r["va"], -r["pa"], r["costo"]))
for k, r in enumerate(plan, 1):
    r["orden"] = k


def totales(campo_nivel):
    cr = [i for i in inmuebles if i[campo_nivel] == "critico"]
    al = [i for i in inmuebles if i[campo_nivel] == "alto"]
    return {"crit": len(cr), "pcrit": sum(i["personas"] for i in cr), "m5": sum(i["menores_5"] for i in cr),
            "ma": sum(i["adultos_mayores"] for i in cr), "di": sum(i["discapacidad"] for i in cr),
            "alto": len(al), "palto": sum(i["personas"] for i in al)}


meta = {"antes": totales("nivel"), "despues": totales("nivel_con_plan"),
        "costo": round(sum(r["costo"] for r in plan), 1), "medidas": dict(conteo_medidas)}

# ------------------------------------------------------------------ proyección al SVG

lons = [c[0] for z in zonas.values() for k in ("alta", "media") for c in z[k]] + [i["lon"] for i in inmuebles]
lats = [c[1] for z in zonas.values() for k in ("alta", "media") for c in z[k]] + [i["lat"] for i in inmuebles]
MIN_LON, MAX_LON, MIN_LAT, MAX_LAT = min(lons), max(lons), min(lats), max(lats)
K = math.cos(math.radians((MIN_LAT + MAX_LAT) / 2))
ESCALA = 1000.0 / ((MAX_LON - MIN_LON) * K)
MARGEN = 30
VB = f"0 0 {1000 + 2 * MARGEN} {round((MAX_LAT - MIN_LAT) * ESCALA + 2 * MARGEN)}"


def xy(lon, lat):
    return round((lon - MIN_LON) * K * ESCALA + MARGEN, 1), round((MAX_LAT - lat) * ESCALA + MARGEN, 1)


def pts(coords):
    return " ".join("%s,%s" % xy(*c) for c in coords)


# ------------------------------------------------------------------ datos para el navegador

zona_de = {i["id"]: i["id_zona"] for i in inmuebles}
hog_zona = defaultdict(lambda: [0, 0])
for h in hogares:
    zid = zona_de.get(h["id_inmueble"])
    if zid:
        hog_zona[zid][0] += 1
        hog_zona[zid][1] += h["acepta_notificaciones"] == "True"
ev_zona = defaultdict(int)
for e in eventos:
    ev_zona[e["id_zona"]] += 1
est_de_zona = {z.strip(): e["id_estacion"] for e in estaciones for z in e["zonas_cubiertas"].split(",")}
ind_zona = {z["id_zona"]: z for z in indicadores["por_zona"]}

pct_ca = {zid: (ind_zona[zid]["por_nivel"]["critico"]["inmuebles"] + ind_zona[zid]["por_nivel"]["alto"]["inmuebles"]) / ind_zona[zid]["total"]["inmuebles"] for zid in zonas}
lo, hi = min(pct_ca.values()), max(pct_ca.values())
Z = {}
for zid, z in zonas.items():
    xs_, ys_ = zip(*(xy(*c) for c in z["media"]))
    t = (pct_ca[zid] - lo) / (hi - lo) if hi > lo else 0
    Z[zid] = {"nom": z["nombre"], "tipo": z["tipo"], "loc": z["localidad"], "bar": z["barrios"], "umbral": z["umbral"],
              "est": est_de_zona.get(zid), "hog": hog_zona[zid][0], "acep": hog_zona[zid][1], "ev": ev_zona[zid],
              "alta": pts(z["alta"]), "media": pts(z["media"]), "cauce": pts(z["cauce"]) if z["cauce"] else "",
              "cx": round(sum(xs_) / len(xs_), 1), "cy": round(sum(ys_) / len(ys_), 1),
              "pca": round(pct_ca[zid] * 100), "coro": f"rgba(153,27,27,{0.12 + 0.5 * t:.2f})",
              "inm": ind_zona[zid]["total"]["inmuebles"], "crit": ind_zona[zid]["por_nivel"]["critico"]["inmuebles"]}

MARCAS_PUBLICAS = {"coordenadas_invertidas_corregidas", "barrio_normalizado", "dato_imputado", "construccion_nueva",
                   "construccion_nueva_sin_visita", "amenaza_inconsistente_con_poligono", "multiamenaza",
                   "sin_poblacion", "visita_anterior_a_construccion", "evento_anterior_a_construccion",
                   "direccion_repetida", "zona_inexistente", "fuera_del_territorio", "en_poligono_de_otra_zona"}
INM = []
for i in inmuebles:
    x, y = xy(i["lon"], i["lat"])
    INM.append({"id": i["id"], "x": x, "y": y, "n": i["nivel"], "p": i["puntaje"], "pr": i["prioridad"], "z": i["id_zona"],
                "t": i["tipo_amenaza"], "b": i["barrio"], "l": i["localidad"], "pe": i["personas"], "m5": i["menores_5"],
                "ma": i["adultos_mayores"], "di": i["discapacidad"],
                "ap": [[a["texto"], a["puntos"], a["componente"]] for a in i["aportes"][:6]],
                "c": [round(i["componentes"][k], 2) for k in ("amenaza", "vulnerabilidad_fisica", "vulnerabilidad_social", "exposicion")],
                "v": i["requiere_visita"], "q": [m for m in i["calidad"] if m in MARCAS_PUBLICAS],
                "me": i["medida"], "mo": {"inundacion": "Canalización de cauce", "deslizamiento": "Muro de contención y drenaje",
                                           "incendio_forestal": "Franja cortafuego"}[i["tipo_amenaza"]] if i["medida"] == "obra" else "",
                "pp": i["puntaje_con_plan"], "np": i["nivel_con_plan"], "dir": RAW[i["id"]]["direccion_aprox"]})
orden_dibujo = sorted(range(len(INM)), key=lambda k: -NIVELES.index(INM[k]["n"]))
orden_prioridad = sorted(range(len(INM)), key=lambda k: INM[k]["pr"])

TITULOS = {
    "filas_duplicadas": "Filas duplicadas", "coordenadas_invertidas": "Latitud y longitud invertidas",
    "barrios_inconsistentes": "Barrios mal escritos", "material_vacio": "Material sin dato",
    "estado_estructural_vacio": "Estado estructural sin dato", "imputacion_con_empate": "Relleno con empate",
    "vacio_sin_imputar": "Vacío sin rellenar", "construccion_nueva": "Construcciones de 2026",
    "construccion_nueva_sin_visita": "Construcciones de 2026 sin visita",
    "amenaza_inconsistente_con_poligono": "Amenaza distinta a su polígono",
    "multiamenaza": "Dentro del polígono de otra amenaza",
    "fecha_invalida": "Fecha ilegible",
    "evento_posterior_al_corte": "Evento con fecha posterior al corte",
    "sin_poblacion": "Inmuebles sin población", "hogares_huerfanos": "Hogares sin inmueble",
    "descuadre_inmueble_hogares": "Conteos que no cuadran con hogares",
    "visita_anterior_a_construccion": "Visita antes de la construcción",
    "evento_anterior_a_construccion": "Evento antes de la construcción",
    "jefe_mayor_sin_adultos_mayores": "Jefe de 60 años o más sin adultos mayores",
    "direccion_repetida": "Dirección repetida en dos barrios",
    "zona_inexistente": "Zona que no está en el mapa", "fuera_del_territorio": "Fuera del territorio",
    "en_poligono_de_otra_zona": "Dentro del polígono de otra zona",
    "geometria_invalida": "Geometría de zona inválida"}
# Reglas que encontramos en los datos y que el organizador no anunció.
REGLAS_NO_ANUNCIADAS = {"amenaza_inconsistente_con_poligono", "multiamenaza", "evento_posterior_al_corte",
                        "visita_anterior_a_construccion", "evento_anterior_a_construccion",
                        "jefe_mayor_sin_adultos_mayores", "direccion_repetida"}
CAL = {"leidas": calidad["filas_leidas"], "tot": calidad["totales"],
       "reglas": [{**r, "titulo": TITULOS.get(r["regla"], r["regla"]), "nueva": r["regla"] in REGLAS_NO_ANUNCIADAS}
                  for r in calidad["reglas"]]}

barrios = defaultdict(lambda: {"n": 0, "ca": 0, "crit": 0, "zonas": set()})
for i in inmuebles:
    b = barrios[i["barrio"]]
    b["n"] += 1
    b["ca"] += i["nivel"] in ("critico", "alto")
    b["crit"] += i["nivel"] == "critico"
    b["zonas"].add(i["id_zona"])
BARRIOS = sorted(({"b": k, "n": v["n"], "pca": round(v["ca"] / v["n"] * 100), "z": sorted(v["zonas"]), "loc": None}
                  for k, v in barrios.items()), key=lambda r: -r["pca"])

serie = defaultdict(list)
horas = []
for r in lluvia:
    serie[r["id_estacion"]].append(float(r["lluvia_mm"]))
    if r["id_estacion"] == "EST-01":
        horas.append(r["fecha_hora"])
EST = [{"id": e["id_estacion"], "nom": e["nombre"].replace("Estación ", ""),
        **dict(zip(("x", "y"), xy(float(e["longitud"]), float(e["latitud"]))))} for e in estaciones]

FICHAS = {
    "inundacion": {"antes": ["Ten listo un morral con documentos, medicamentos, linterna y agua.",
                             "Sube enseres y papeles importantes a un lugar alto.",
                             "No arrojes basuras al cauce ni a los canales."],
                   "durante": ["Si el agua empieza a subir, sal hacia el punto alto más cercano.",
                               "No cruces calles ni arroyos con corriente, ni a pie ni en vehículo.",
                               "Corta la energía si el agua entra a la vivienda."]},
    "deslizamiento": {"antes": ["Revisa grietas nuevas en muros, pisos y en el terreno.",
                                "Conduce las aguas lluvias y servidas lejos de la ladera.",
                                "No hagas cortes ni rellenos en el terreno sin asesoría."],
                      "durante": ["Si oyes crujidos o ves árboles y postes inclinarse, sal de inmediato.",
                                  "Aléjate de la ladera hacia una zona plana y firme.",
                                  "No regreses hasta que un técnico revise la vivienda."]},
    "incendio_forestal": {"antes": ["Mantén limpia de maleza y basuras una franja alrededor de la vivienda.",
                                    "No hagas quemas ni dejes fogatas encendidas.",
                                    "Ten a mano baldes con agua y una manguera."],
                          "durante": ["Sal en dirección contraria al viento y al humo.",
                                      "Cubre nariz y boca con un paño húmedo.",
                                      "Avisa a la línea 123 apenas veas humo cerca."]},
}

DATA = {"vb": VB, "inm": INM, "od": orden_dibujo, "op": orden_prioridad, "zonas": Z, "plan": plan, "meta": meta,
        "cal": CAL, "barrios": BARRIOS, "est": EST, "ll": {"S": serie, "H": horas}, "fichas": FICHAS,
        "fil": {"l": sorted({i["localidad"] for i in inmuebles}), "b": sorted({i["barrio"] for i in inmuebles}),
                "z": sorted(zonas)}, "umbrales": {"critico": P["umbral_critico"], "alto": P["umbral_alto"], "medio": P["umbral_medio"]},
        "h0": horas.index("2026-09-20 13:00"), "pca": [lo * 100, hi * 100]}

# Condición de hoy y serie por hora de Open-Meteo (entradas «Historial guardado» y «Pronóstico 72 h»): salida real del CLI `clima` (crates/clima) con las
# 4 combinaciones de fuentes encendidas/apagadas (11, 01, 10, 00), guardada en design/panel-funcionario/datos.
COND = {k: json.loads((DESTINO / "datos" / f"condicion-{k}.json").read_text(encoding="utf-8")) for k in ("11", "01", "10", "00")}
for zid in Z:
    Z[zid]["per"] = ind_zona[zid]["total"]["personas"]
# Mapa base: calles, agua y costa reales de OpenStreetMap (ODbL), proyectadas igual que las zonas.
OSM = json.loads((DESTINO / "datos" / "osm.json").read_text(encoding="utf-8"))


def trazo(lineas, cerrar=False):
    return " ".join("M" + " L".join("%s %s" % xy(*c) for c in ln) + (" Z" if cerrar else "") for ln in lineas if len(ln) > 1)


_ancho, _alto = (float(v) for v in VB.split()[2:])
DATA["base"] = ('<g class="base" aria-hidden="true">'
                f'<path class="b-agua" d="{trazo(OSM["agua_areas"], True)}"/>'
                f'<path class="b-rio" d="{trazo(OSM["agua_lineas"])}"/>'
                f'<path class="b-costa" d="{trazo(OSM["costa"])}"/>'
                + "".join(f'<path class="b-{k}" d="{trazo(OSM["vias"].get(k, []))}"/>' for k in ("terciaria", "secundaria", "principal"))
                + f'</g><text class="atr" x="{_ancho - 8:.0f}" y="{_alto - 8:.0f}">© OpenStreetMap</text>')
DATA["cond"] = {"var": {k: v["zonas"] for k, v in COND.items()}, "fuentes": COND["11"]["fuentes"],
                "gen": COND["11"]["generado_en"], "P": COND["11"]["parametros"],
                "temp": COND["11"]["temporada"], "serie": COND["11"]["serie_api"]}

# ------------------------------------------------------------------ CSS y JS compartidos

CSS_BASE = r"""
:root{
  --color-riesgo-critico:#991B1B;--color-riesgo-alto:#EA580C;--color-riesgo-medio:#F59E0B;--color-riesgo-bajo:#0D9488;
  --color-cauce:#0284C7;--color-foco:#2563EB;
  --color-medida-reubicar:#7C3AED;--color-medida-mitigar:#2563EB;--color-medida-vigilar:#64748B;--color-medida-comunicar:#059669;
  --fondo:#F8FAFC;--superficie:#FFFFFF;--borde:#E2E8F0;--texto:#0F172A;--texto-suave:#64748B;--hover:#F1F5F9;--mapa-fondo:#EEF2F6;
  --z-alta-f:#DC26262E;--z-alta-b:#DC262699;--z-media-f:#FB923C24;--z-media-b:#FB923C99;
  --t-critico:#7F1D1D;--t-alto:#9A3412;--t-medio:#92400E;--t-bajo:#115E59;
  --t-reubicar:#6D28D9;--t-obra:#1D4ED8;--t-mejoramiento:#1D4ED8;--t-vigilar:#475569;--t-comunicar:#047857;
  --serie-EST-01:#38BDF8;--serie-EST-02:#A78BFA;--serie-EST-03:#34D399;--serie-EST-04:#FBBF24;
  --radio:8px;--sombra-sm:0 1px 2px 0 rgb(0 0 0 / 0.05);--sombra-panel:0 4px 16px -4px rgb(15 23 42 / 0.12);
  --duracion-rapida:150ms;--duracion-media:250ms;--curva:cubic-bezier(0.2,0,0,1);
  --font-sans:ui-sans-serif,system-ui,-apple-system,"Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif;
}
*{box-sizing:border-box}html,body{margin:0;height:100%}
body{font-family:var(--font-sans);color:var(--texto);background:var(--fondo);font-size:14px;line-height:1.45}
h1{font-size:24px;margin:0 0 4px}h2{font-size:16px;margin:0 0 6px}p{margin:0}
button,select,input{font:inherit;color:inherit}button{cursor:pointer}
:focus-visible{outline:2px solid var(--color-foco);outline-offset:2px}
.num{font-variant-numeric:tabular-nums}.et{color:var(--texto-suave);font-size:13px}.nw{white-space:nowrap}
.card{background:var(--superficie);border:1px solid var(--borde);border-radius:var(--radio);box-shadow:var(--sombra-sm);padding:14px 16px;min-width:0}
.h{font-size:13px;font-weight:600;margin:0 0 10px}
.sub{font-size:12px;text-transform:uppercase;letter-spacing:.05em;color:var(--texto-suave);margin:18px 0 8px;font-weight:600}
.g{font-size:28px;font-weight:700;line-height:1.15}
.pastilla{display:inline-flex;align-items:center;gap:6px;padding:2px 10px;border-radius:999px;font-size:12px;font-weight:600;white-space:nowrap;vertical-align:middle}
.pastilla::before{content:"";width:8px;height:8px;border-radius:50%;background:currentColor;flex:none}
.niv-critico{background:#991B1B1F;color:var(--t-critico)}.niv-critico::before{background:var(--color-riesgo-critico)}
.niv-alto{background:#EA580C1F;color:var(--t-alto)}.niv-alto::before{background:var(--color-riesgo-alto)}
.niv-medio{background:#F59E0B26;color:var(--t-medio)}.niv-medio::before{background:var(--color-riesgo-medio)}
.niv-bajo{background:#0D94881F;color:var(--t-bajo)}.niv-bajo::before{background:var(--color-riesgo-bajo)}
.med-reubicar{background:#7C3AED1F;color:var(--t-reubicar)}.med-reubicar::before{background:var(--color-medida-reubicar)}
.med-obra,.med-mejoramiento{background:#2563EB1F;color:var(--t-obra)}.med-obra::before,.med-mejoramiento::before{background:var(--color-medida-mitigar)}
.med-vigilar{background:#64748B26;color:var(--t-vigilar)}.med-vigilar::before{background:var(--color-medida-vigilar)}
.med-comunicar{background:#0596691F;color:var(--t-comunicar)}.med-comunicar::before{background:var(--color-medida-comunicar)}
.marca-q{background:var(--hover);color:var(--texto-suave)}.marca-q::before{display:none}
.nueva{background:#2563EB1F;color:var(--t-obra)}
/* indicadores */
.kpis{display:grid;grid-template-columns:1fr 1fr;gap:10px}
.kpi{background:var(--superficie);border:1px solid var(--borde);border-radius:var(--radio);padding:10px 14px}
.kpi.ancho{grid-column:1/-1}.vuln{margin-top:4px;font-size:13px}.vuln b{font-size:18px;color:var(--color-riesgo-critico)}
.metas{display:grid;grid-template-columns:repeat(5,1fr);gap:10px}
.meta .g{font-size:24px}.flecha{color:var(--texto-suave);font-weight:400}.desp{color:var(--color-medida-comunicar)}
.costo-total{grid-column:1/-1}
/* filtros y listas */
.filtros{display:grid;grid-template-columns:1fr 1fr;gap:8px}
.filtros.fila{grid-template-columns:repeat(4,minmax(0,220px)) auto;align-items:end}
.filtros label{display:grid;gap:2px;font-size:12px;color:var(--texto-suave)}
.filtros select{padding:6px 8px;border:1px solid var(--borde);border-radius:6px;background:var(--superficie);color:var(--texto);min-width:0}
.btn{border:1px solid var(--borde);background:var(--superficie);border-radius:6px;padding:7px 12px;font-weight:600}
.btn.prim{background:var(--texto);border-color:var(--texto);color:var(--superficie)}
.limpiar{border:0;background:none;color:var(--color-foco);text-decoration:underline;padding:6px 0;text-align:left}
.cuenta{padding:0 0 6px}
.filas{list-style:none;margin:0;padding:0}
.fila{width:100%;display:grid;grid-template-columns:40px 1fr auto auto;gap:8px;align-items:center;text-align:left;padding:8px 6px;background:none;border:0;border-top:1px solid var(--borde)}
.fila:hover,.fila[aria-current=true]{background:var(--hover)}
.tb{width:100%;border-collapse:collapse}
.tb th{position:sticky;top:0;background:var(--superficie);text-align:left;font-size:12px;font-weight:600;color:var(--texto-suave);padding:8px 10px;border-bottom:1px solid var(--borde);z-index:1}
.tb td{padding:8px 10px;border-bottom:1px solid var(--borde);vertical-align:middle}
.tb tbody tr{cursor:pointer}.tb tbody tr:hover,.tb tbody tr[aria-selected=true]{background:var(--hover)}
.regla{font-size:12.5px;color:var(--texto-suave);min-width:300px;max-width:52ch}
.tb td b{white-space:nowrap}
.vacio{color:var(--texto-suave);padding:16px 0}
/* detalle */
.punt{font-size:30px;font-weight:700;margin:2px 0}
.aportes{list-style:none;margin:0;padding:0;display:grid;gap:9px}
.aportes li{display:grid;grid-template-columns:1fr auto;gap:3px 8px}.aportes .barra{grid-column:1/-1}
.barra{height:8px;border-radius:4px;background:var(--borde);overflow:hidden}.barra>span{display:block;height:100%;border-radius:4px}
.barra.g{height:12px}
.c-amenaza{background:#B91C1C}.c-vulnerabilidad_fisica{background:#EA580C}.c-vulnerabilidad_social{background:#7C3AED}.c-exposicion{background:#475569}
.c-plan{background:var(--color-medida-mitigar)}.c-reub{background:var(--color-medida-reubicar)}
.comps{list-style:none;margin:0;padding:0;display:grid;grid-template-columns:1fr 1fr;gap:6px 16px}
.comps li{display:flex;justify-content:space-between;border-bottom:1px solid var(--borde);padding-bottom:4px}
.conplan{display:flex;gap:8px;align-items:center;flex-wrap:wrap;margin-bottom:4px}
.mez{list-style:none;margin:0;padding:0;display:grid;gap:6px}.mez li{display:flex;justify-content:space-between;gap:8px}
.cmp{display:grid;grid-template-columns:auto 1fr auto;gap:8px 10px;align-items:center;font-size:13px}
/* mapa */
.mapa{position:relative;overflow:hidden;background:var(--mapa-fondo);padding:0}
.mapa-svg{width:100%;height:100%;display:block}
.z-alta{fill:var(--z-alta-f);stroke:var(--z-alta-b);stroke-width:1}.z-media{fill:var(--z-media-f);stroke:var(--z-media-b);stroke-width:1}
.z-alta,.z-media{cursor:pointer}
.z-coro{stroke:#7F1D1D66;stroke-width:1;cursor:pointer}.z-coro.sel{stroke:var(--texto);stroke-width:3}
.z-al{fill:var(--z-al-f,#E2E8F0);stroke:var(--z-al-b,#CBD5E1);stroke-width:1;transition:fill var(--duracion-media)}
.z-al.on{fill:#DC262640;stroke:#F87171;stroke-width:2.5;animation:pulso 1.6s var(--curva) infinite}
@keyframes pulso{50%{fill:#DC262670}}
.cauce{fill:none;stroke:var(--color-cauce);stroke-width:2.5;stroke-linecap:round}
.p{stroke:var(--superficie);stroke-width:1;cursor:pointer}
.n-critico{fill:var(--color-riesgo-critico)}.n-alto{fill:var(--color-riesgo-alto)}.n-medio{fill:var(--color-riesgo-medio)}.n-bajo{fill:var(--color-riesgo-bajo)}
.p.oculto{opacity:.07;pointer-events:none}.p.sel{stroke:var(--texto);stroke-width:3}
.tenue .p{opacity:.35;pointer-events:none}
.etq{font-size:26px;font-weight:700;fill:var(--texto);text-anchor:middle;paint-order:stroke;stroke:var(--superficie);stroke-width:6px;pointer-events:none}
.est circle{fill:#0EA5E9;stroke:#E0F2FE;stroke-width:2}.est text{fill:var(--texto);font-size:15px;text-anchor:middle;font-weight:700;paint-order:stroke;stroke:var(--superficie);stroke-width:4px}
.leyenda{position:absolute;left:10px;bottom:10px;display:flex;flex-wrap:wrap;gap:6px;align-items:center;background:var(--superficie);padding:7px 9px;border-radius:var(--radio);box-shadow:var(--sombra-panel);font-size:12px;max-width:calc(100% - 20px)}
.ley-z::before,.ley-c::before{content:"";display:inline-block;width:14px;height:10px;margin-right:5px;vertical-align:-1px;border-radius:2px}
.ley-z.alta::before{background:var(--z-alta-f);border:1px solid var(--z-alta-b)}.ley-z.media::before{background:var(--z-media-f);border:1px solid var(--z-media-b)}
.ley-c::before{height:3px;background:var(--color-cauce);vertical-align:3px}
.grad{height:8px;border-radius:4px;background:linear-gradient(90deg,rgba(153,27,27,.12),rgba(153,27,27,.62));width:120px}
/* cortina */
.cort{position:relative;height:100%;min-height:320px;background:var(--mapa-fondo);border-radius:var(--radio);overflow:hidden}
.cort .capa{position:absolute;inset:0}.cort .capa svg{width:100%;height:100%}
.linea-c{position:absolute;top:0;bottom:0;width:28px;margin-left:-14px;display:grid;place-items:center;cursor:ew-resize;touch-action:none;z-index:2}
.linea-c::before{content:"";position:absolute;top:0;bottom:0;left:50%;width:3px;margin-left:-1.5px;background:var(--texto)}
.asa{position:relative;width:40px;height:40px;border-radius:999px;background:var(--texto);color:var(--superficie);display:grid;place-items:center;font-size:17px;box-shadow:var(--sombra-panel);cursor:grab;user-select:none}
.linea-c.arrastrando .asa{cursor:grabbing;transform:scale(1.08)}
.lab{position:absolute;top:10px;background:var(--superficie);padding:4px 10px;border-radius:999px;font-weight:600;box-shadow:var(--sombra-panel);font-size:13px}
.lab.izq{left:10px}.lab.der{right:10px}
/* alertas */
.tl{display:grid;grid-template-columns:auto 1fr;gap:6px 14px;align-items:center}
.play{width:44px;height:44px;border-radius:50%;border:0;background:var(--color-foco);color:#fff;font-size:15px}
.tl-g{position:relative}.tl-g svg{width:100%;height:76px;display:block}
.tl-g polyline{fill:none;stroke-width:1.3}.um{stroke:#F87171;stroke-dasharray:4 3;stroke-width:1}.cur{stroke:var(--texto);stroke-width:2}
.tl-g input{width:100%;margin:0}
.tl-ley{grid-column:2;display:flex;flex-wrap:wrap;gap:4px 14px;font-size:12px;color:var(--texto-suave)}
.tl-ley i{display:inline-block;width:12px;height:3px;margin-right:5px;vertical-align:3px}.um-i{border-top:2px dashed #F87171;height:0!important}
.hora{font-size:22px;font-weight:700;margin:2px 0 10px}
.res-g{display:grid;grid-template-columns:repeat(3,1fr);gap:10px;margin-bottom:10px}
.feed{list-style:none;margin:0;padding:0;display:grid;gap:8px}
.feed li{border:1px solid var(--borde);border-radius:var(--radio);padding:10px 12px}
.feed .zt{font-weight:700;color:var(--color-riesgo-critico)}
.canal{display:inline-block;font-size:11px;font-weight:600;padding:1px 8px;border-radius:999px;background:#2563EB1F;color:var(--t-obra);margin-right:4px}
/* calidad */
.cal-tot{display:flex;gap:24px;align-items:center;margin:14px 0}
.cal-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(250px,1fr));gap:12px}
.cal{background:var(--superficie);border:1px solid var(--borde);border-radius:var(--radio);padding:14px;display:grid;gap:6px;align-content:start}
.cal h3{margin:0;font-size:15px}.cal.cero .g{color:var(--color-medida-comunicar)}
.ids{display:flex;flex-wrap:wrap;gap:4px;align-items:center}
.chip-id{border:1px solid var(--borde);background:var(--hover);border-radius:6px;padding:1px 7px;font-size:12px}
/* público */
.aviso-pub{display:inline-flex;gap:6px;align-items:center;background:#0596691F;color:var(--t-comunicar);border-radius:999px;padding:4px 12px;font-weight:600;font-size:13px}
/* campo */
.vis-res{display:grid;grid-template-columns:repeat(3,1fr);gap:8px;margin-bottom:10px}.vis-res>div{background:var(--hover);border-radius:var(--radio);padding:8px 10px}
.vis-z{display:grid;gap:2px}.vis-z select{padding:6px 8px;border:1px solid var(--borde);border-radius:6px;background:var(--superficie);color:var(--texto)}
.fila.vis{grid-template-columns:44px 1fr auto}
.tel{width:390px;margin:0 auto;border:10px solid #0F172A;border-radius:34px;background:#fff;color:#0F172A;overflow:hidden;box-shadow:var(--sombra-panel)}
.tel-cab{padding:16px 18px;background:#F1F5F9;border-bottom:1px solid #E2E8F0}.tel .et{color:#64748B}
.tel .niv-critico{color:#7F1D1D}.tel .niv-alto{color:#9A3412}.tel .niv-medio{color:#92400E}.tel .niv-bajo{color:#115E59}.tel .med-comunicar{color:#047857}
.tel-form{padding:14px 18px;display:grid;gap:12px}.tel-form label{display:grid;gap:4px;font-size:13px;font-weight:600}
.tel-form select,.tel-form input[type=number],.tel-form textarea{padding:10px;border:1px solid #CBD5E1;border-radius:8px;font-weight:400;background:#fff;color:#0F172A;min-height:44px}
.tel-form fieldset{border:0;padding:0;margin:0;display:grid;gap:6px}.tel-form legend{font-size:13px;font-weight:600;margin-bottom:4px}
.tel-form .op{display:inline-flex;gap:6px;font-weight:400;margin-right:16px}.tel-form .chk{display:flex;gap:8px;font-weight:400;align-items:center;min-height:32px}
.tel-form .btn{min-height:44px;background:#fff;color:#0F172A;border-color:#CBD5E1}.tel-form .btn.prim{background:#0F172A;color:#fff;border-color:#0F172A}
/* Mi vivienda */
.fam{max-width:680px;margin:0 auto;display:grid;gap:16px}
.fam .hoja{width:auto;max-height:none;box-shadow:var(--sombra-panel)}
.fam-f{display:grid;gap:16px;padding:18px 20px}
.fam-campo{display:grid;gap:6px}
.fam-campo>label,.dir legend{font-size:13px;font-weight:600}
.fam-ayuda{margin:0;font-size:12.5px;color:var(--texto-suave)}
.fam-in{width:100%;min-width:0;min-height:44px;padding:10px 12px;border:1px solid var(--borde);border-radius:8px;background:var(--superficie);color:var(--texto);font:inherit;font-size:16px}
.fam-in::placeholder{color:var(--texto-suave);opacity:0.8}
.fam-in:focus{border-color:var(--color-foco)}
.fam-clave{max-width:280px}
.fam-campo>.fam-paso{font-size:16px;font-weight:700}
.fam-campo>.fam-paso-2{font-size:14px}
.fam-bloque{display:grid;gap:12px;padding-top:16px;border-top:1px solid var(--borde)}
.fam-aviso{color:var(--texto)}
.fam [hidden]{display:none}
.fam-acc{display:flex;gap:12px;align-items:center;flex-wrap:wrap}
.fam-acc .btn{min-height:44px;padding:10px 20px}
.cbx{position:relative}
.cbx-lista{position:absolute;z-index:5;top:calc(100% + 4px);left:0;right:0;max-height:296px;overflow:auto;margin:0;padding:4px;list-style:none;background:var(--superficie);border:1px solid var(--borde);border-radius:var(--radio);box-shadow:var(--sombra-panel)}
.cbx-op{display:flex;justify-content:space-between;gap:12px;align-items:center;min-height:40px;padding:8px 10px;border-radius:6px;cursor:pointer}
.cbx-op[aria-selected="true"]{background:var(--hover);box-shadow:inset 3px 0 0 var(--color-foco)}
.cbx-op mark{background:none;color:inherit;font-weight:700}
.cbx-op small{color:var(--texto-suave);font-size:12px;white-space:nowrap}
.dir{display:grid;gap:10px;margin:0;padding:12px 14px 14px;border:1px solid var(--borde);border-radius:var(--radio)}
.dir legend{padding:0 4px}
.dir-g{display:grid;grid-template-columns:minmax(0,1.6fr) minmax(0,1fr) minmax(0,1fr) auto minmax(0,1fr) minmax(0,0.8fr) auto minmax(0,1fr);gap:6px;align-items:end}
.dir-g label{display:grid;gap:3px;font-size:12px;color:var(--texto-suave)}
.dir-s{padding-bottom:11px;font-size:18px;font-weight:700;color:var(--texto-suave)}
.dir-prev{display:flex;flex-wrap:wrap;gap:8px;align-items:baseline;margin:0;padding:8px 12px;border-radius:6px;background:var(--hover)}
.dir-prev b{font-size:15px}
.zc-g{display:grid;gap:18px}
.zc-g h2{margin:0 0 2px}
.zc-grupo h3{display:flex;gap:8px;align-items:center;margin:0 0 10px;font-size:14px}
.zc-lista{display:grid;grid-template-columns:repeat(auto-fill,minmax(200px,1fr));gap:10px;margin:0;padding:0;list-style:none}
.zc{width:100%;height:100%;display:grid;gap:6px;align-content:start;padding:12px 14px;text-align:left;background:var(--superficie);border:1px solid var(--borde);border-radius:var(--radio);box-shadow:var(--sombra-sm);cursor:pointer;transition:border-color var(--duracion-rapida),box-shadow var(--duracion-rapida)}
.zc:hover{border-color:var(--texto-suave);box-shadow:var(--sombra-panel)}
.zc-id{font-size:12px;font-weight:600;color:var(--texto-suave)}
.zc b{line-height:1.3}
.zc-pca{font-size:12.5px;color:var(--texto-suave)}
.zc-pca .num{font-weight:700;color:var(--texto)}
.zc .barra>span{background:var(--color-riesgo-alto)}
.zc-ir{margin-top:2px;font-size:13px;font-weight:600;color:var(--color-foco)}
.ico-am{width:28px;height:28px;flex:none;display:grid;place-items:center;border-radius:8px}
.ico-am svg{width:16px;height:16px;fill:none;stroke:currentColor;stroke-width:2;stroke-linecap:round;stroke-linejoin:round}
.am-inundacion{background:#0284c71f;color:var(--color-cauce)}
.am-deslizamiento{background:#f59e0b26;color:var(--t-medio)}
.am-incendio_forestal{background:#991b1b1f;color:var(--t-critico)}
@media (max-width:640px){.fam-f{padding:14px}
.dir-g{grid-template-columns:minmax(0,1fr) minmax(0,0.8fr) auto minmax(0,1fr) minmax(0,0.8fr) auto minmax(0,1fr)}
.dir-via{grid-column:1/-1}
.fam-clave{max-width:none}
}

/* origen de los datos */
.origen{display:inline-flex;align-items:center;gap:4px;border:1px solid var(--borde);background:var(--hover);color:var(--texto-suave);border-radius:999px;padding:1px 9px;font-size:11.5px;font-weight:600;white-space:nowrap;vertical-align:middle;cursor:pointer}
.origen:hover{color:var(--texto);border-color:var(--texto-suave)}
.estado-f{font-weight:600;font-size:13px;margin:4px 0 8px}.estado-f.ok{color:var(--t-comunicar)}.estado-f.off{color:var(--texto-suave)}
.dl{display:grid;grid-template-columns:auto 1fr;gap:6px 14px;margin:8px 0 0;font-size:13px}.dl dt{color:var(--texto-suave)}.dl dd{margin:0}
.hoja .dl dt{color:#64748B}.hoja .estado-f.ok{color:#047857}
/* fuentes */
.fu-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(340px,1fr));gap:14px}
.fu{background:var(--superficie);border:1px solid var(--borde);border-radius:var(--radio);padding:16px;display:grid;gap:4px;align-content:start}
.fu header{display:flex;justify-content:space-between;align-items:center;gap:12px}.fu h2{margin:0}.fu.apagada{opacity:.75}
.switch{width:52px;height:30px;border-radius:999px;border:0;background:var(--borde);position:relative;flex:none;transition:background var(--duracion-rapida)}
.switch span{position:absolute;top:3px;left:3px;width:24px;height:24px;border-radius:50%;background:#fff;box-shadow:var(--sombra-sm);transition:left var(--duracion-rapida) var(--curva)}
.switch[aria-checked=true]{background:var(--color-medida-comunicar)}.switch[aria-checked=true] span{left:25px}
/* condición de hoy */
.cc-f{display:flex;flex-wrap:wrap;gap:6px 8px;align-items:center;margin-top:8px}
.cz-lista{display:grid;gap:12px;align-content:start}
.cz{background:var(--superficie);border:1px solid var(--borde);border-radius:var(--radio);padding:14px 16px;cursor:pointer}
.cz.sel{border-color:var(--texto-suave)}.cz header{display:flex;justify-content:space-between;gap:10px;align-items:start;margin-bottom:6px}.cz h2{margin:0}
.aviso{background:#F59E0B26;color:var(--t-medio);border-radius:6px;padding:6px 10px;margin-top:8px;font-size:13px}
.mot{list-style:none;margin:10px 0 0;padding:0;display:grid;gap:6px;font-size:13px}
.mot li{display:grid;grid-template-columns:16px 1fr;gap:6px;color:var(--texto-suave)}.mot li.si{color:var(--texto)}.mot .mk{text-align:center}.mot li.si .mk{color:var(--color-riesgo-alto)}
.dias{list-style:none;margin:4px 0 0;padding:0;display:grid;grid-template-columns:repeat(7,minmax(0,1fr));gap:4px}
.dias li{border-radius:6px;padding:5px 4px;text-align:center;font-size:11px;display:grid;gap:1px}.dias b{font-size:11px}
.d-normal{background:#0D94881F;color:var(--t-bajo)}.d-atencion{background:#F59E0B26;color:var(--t-medio)}.d-alerta{background:#991B1B1F;color:var(--t-critico)}.d-sin_datos{background:var(--hover);color:var(--texto-suave)}
.z-e{stroke-width:1.5;cursor:pointer}.z-e-normal{fill:#0D948833;stroke:#0D9488}.z-e-atencion{fill:#F59E0B40;stroke:#F59E0B}.z-e-alerta{fill:#991B1B55;stroke:#991B1B;stroke-width:2.5}
.z-e-sin_datos{fill:#64748B33;stroke:#64748B;stroke-dasharray:4 3}.z-e-ninguna{fill:var(--z-al-f,#E2E8F0);stroke:var(--z-al-b,#CBD5E1)}
/* escenarios */
.seg{display:grid;gap:6px}
.seg button{text-align:left;border:1px solid var(--borde);background:var(--superficie);border-radius:8px;padding:9px 12px;display:grid;gap:2px}
.seg button small{color:var(--texto-suave);font-size:12px}.seg button[aria-checked=true]{border-color:var(--color-foco);box-shadow:inset 0 0 0 1px var(--color-foco)}
.seg button:disabled{opacity:.5;cursor:not-allowed}
.pre{display:flex;flex-wrap:wrap;gap:6px;align-items:center}
.man{display:grid;gap:10px;margin-top:10px}.man fieldset{border:1px solid var(--borde);border-radius:8px;padding:8px 10px 10px;margin:0;display:grid;grid-template-columns:1fr 1fr;gap:8px}
.man legend{font-size:12px;font-weight:600;color:var(--texto-suave);padding:0 4px}
.man label{display:grid;gap:3px;font-size:12px;color:var(--texto-suave)}.man .chk{grid-column:1/-1;display:flex;gap:8px;align-items:center;color:var(--texto)}
.man select,.man input[type=number]{padding:7px 8px;border:1px solid var(--borde);border-radius:6px;background:var(--superficie);color:var(--texto);min-width:0;width:100%}
.man .in{display:flex;align-items:center;gap:4px}.man .in small{color:var(--texto-suave)}
.res-g.r4{grid-template-columns:repeat(4,minmax(0,1fr))}
/* presupuesto */
.pres{display:grid;grid-template-columns:minmax(0,1.2fr) minmax(0,1fr) auto;gap:16px;align-items:center}
.pres-c{display:grid;gap:6px}.pres-c input{width:100%}.pres-r{text-align:right;font-size:15px}
.chip{border:1px solid var(--borde);background:var(--superficie);color:var(--texto);border-radius:999px;padding:4px 12px;font-size:13px;font-weight:600}
.chip[aria-pressed=true]{background:var(--texto);border-color:var(--texto);color:var(--superficie)}
/* puntos o calor */
.capa-tog{position:absolute;top:10px;right:10px;display:inline-flex;background:var(--superficie);border:1px solid var(--borde);border-radius:999px;padding:2px;box-shadow:var(--sombra-panel)}
.capa-tog button{border:0;background:none;border-radius:999px;padding:5px 12px;font-weight:600;font-size:13px;color:var(--texto-suave)}
.capa-tog button[aria-pressed=true]{background:var(--texto);color:var(--superficie)}
.grad-c{height:8px;width:110px;border-radius:4px;background:linear-gradient(90deg,#B91C1C14,#B91C1CCC)}

/* mapa base OpenStreetMap */
.base path{fill:none;vector-effect:non-scaling-stroke;stroke-linecap:round;stroke-linejoin:round;pointer-events:none}
.b-principal{stroke:var(--osm-v1,#CBD5E1);stroke-width:2.2}.b-secundaria{stroke:var(--osm-v2,#CBD5E1);stroke-width:1.4}.b-terciaria{stroke:var(--osm-v3,#E2E8F0);stroke-width:1}
.b-rio{stroke:#0284C766;stroke-width:1.6}.b-agua{fill:#0284C71F!important}.b-costa{stroke:var(--osm-costa,#94A3B8);stroke-width:1.2}
.atr{font-size:13px;fill:var(--texto-suave);text-anchor:end;paint-order:stroke;stroke:var(--mapa-fondo);stroke-width:3px}
/* zoom */
.mapa-svg{cursor:grab}.mapa-svg.moviendo{cursor:grabbing}
.mapa-svg .p,.mapa-svg .etq,.mapa-svg .est{transform-box:fill-box;transform-origin:center;transform:scale(calc(1 / var(--z,1)))}
.zoom{position:absolute;right:10px;top:54px;display:grid;gap:4px;z-index:3}
.zoom button{width:34px;height:34px;border-radius:8px;border:1px solid var(--borde);background:var(--superficie);color:var(--texto);font-size:18px;font-weight:700;line-height:1;box-shadow:var(--sombra-sm)}
.cort .zoom{top:52px}
/* plan según presupuesto */
.pres-x{grid-column:1/-1;border-top:1px solid var(--borde);padding-top:10px;display:grid;gap:4px}
.plan .z-fin{fill:#05966933!important;stroke:#059669!important;stroke-width:2!important}
.plan .z-nofin{fill:#94A3B826!important;stroke:#94A3B8!important;stroke-dasharray:4 3}
.plan .p.mejora{stroke:#059669;stroke-width:2.5}
.ley-plan{position:absolute;right:10px;bottom:10px;max-width:calc(100% - 20px);display:flex;gap:10px;flex-wrap:wrap;justify-content:center;background:var(--superficie);padding:6px 10px;border-radius:var(--radio);box-shadow:var(--sombra-panel);font-size:12px;z-index:3}
.lp::before{content:"";display:inline-block;width:12px;height:10px;border-radius:2px;margin-right:5px;vertical-align:-1px}
.lp.fin::before{background:#05966933;border:2px solid #059669}.lp.nofin::before{background:#94A3B826;border:1px dashed #94A3B8}
.lp.mej::before{width:10px;border-radius:50%;background:var(--color-riesgo-medio);border:2px solid #059669}
/* calendario */
.cal-c{display:grid;grid-template-columns:minmax(0,1fr) 520px;gap:20px;align-items:end}
.meses{list-style:none;margin:0;padding:0;display:grid;grid-template-columns:repeat(12,1fr);gap:6px;align-items:end;height:110px}
.meses li{display:grid;justify-items:center;gap:4px;font-size:11px;color:var(--texto-suave);position:relative}.meses .bar{width:100%;border-radius:4px 4px 0 0;display:block}
.meses li.hoy b{color:var(--texto)}.meses li.hoy::after{content:"▲";font-size:9px;color:var(--texto);position:absolute;bottom:-12px}
.ley-m{display:flex;gap:12px;flex-wrap:wrap;font-size:12px;margin-top:14px}.ley-m i{display:inline-block;width:10px;height:10px;border-radius:2px;margin-right:5px;vertical-align:-1px}
/* ficha */
#ficha{position:fixed;inset:0;background:rgb(15 23 42 / .55);display:grid;place-items:center;z-index:20;padding:20px}
#ficha[hidden]{display:none}
.hoja{background:#fff;color:#0F172A;width:560px;max-height:calc(100vh - 40px);overflow:auto;border-radius:12px;padding:28px 32px;box-shadow:var(--sombra-panel)}
.hoja-acc{display:flex;justify-content:flex-end;gap:8px;margin:-10px -12px 8px 0}
.hoja h2{font-size:22px}.hoja h3{font-size:15px;margin:18px 0 6px}.hoja ul{margin:0;padding-left:20px;display:grid;gap:4px}
.nivel-g{border-radius:10px;padding:14px;text-align:center;font-size:26px;font-weight:800;color:#fff;margin:14px 0}
.nivel-g.niv-critico{background:#991B1B}.nivel-g.niv-alto{background:#EA580C}.nivel-g.niv-medio{background:#F59E0B;color:#0F172A}.nivel-g.niv-bajo{background:#0D9488}
.nivel-g::before{display:none}
.linea123{margin-top:18px;border:2px solid #0F172A;border-radius:10px;padding:12px;text-align:center;font-size:18px;font-weight:800}
@media print{body>*:not(#ficha){display:none!important}#ficha{position:static;background:none;padding:0}.hoja{box-shadow:none;width:auto;max-height:none}.hoja-acc{display:none}}
@media (prefers-reduced-motion:reduce){*{transition:none!important;animation:none!important}}
"""

JS_APP = r"""
const D=__DATA__;
const $=s=>document.querySelector(s),$$=s=>[...document.querySelectorAll(s)];
const NOM={critico:'Crítico',alto:'Alto',medio:'Medio',bajo:'Bajo'};
const TIPO={inundacion:'Inundación',deslizamiento:'Deslizamiento',incendio_forestal:'Incendio forestal'};
const MED={reubicar:'Reubicar',obra:'Mitigar con obra',mejoramiento:'Mitigar: mejoramiento',vigilar:'Vigilar y controlar ocupación',comunicar:'Comunicar'};
const COMP=['Amenaza','Vulnerabilidad física','Vulnerabilidad social','Exposición'];
const MARCA={coordenadas_invertidas_corregidas:'Coordenadas corregidas',barrio_normalizado:'Barrio normalizado',dato_imputado:'Dato imputado',construccion_nueva:'Construcción 2026',construccion_nueva_sin_visita:'2026 sin visita',amenaza_inconsistente_con_poligono:'Amenaza distinta al polígono',multiamenaza:'Dos amenazas',sin_poblacion:'Sin población',visita_anterior_a_construccion:'Visita antes de construir',evento_anterior_a_construccion:'Evento antes de construir',direccion_repetida:'Dirección repetida',zona_inexistente:'Zona inexistente',fuera_del_territorio:'Fuera del territorio',en_poligono_de_otra_zona:'En otra zona'};
const ROLES={planeacion:{nom:'Planeación',desc:'Equipo de prevención: decide zonas, medidas y orden',grupos:[
    {nom:'Riesgo',ico:'mapa',tabs:[['mapa','Mapa'],['plan','Plan por zona']]},
    {nom:'Clima',ico:'condicion',tabs:[['condicion','Condición de hoy'],['escenarios','Escenarios']]},
    {nom:'Datos',ico:'fuentes',tabs:[['cargar','Cargar datos'],['calidad','Calidad de datos'],['fuentes','Fuentes de datos']]}]},
  campo:{nom:'Campo',desc:'Funcionario que hace las visitas técnicas',grupos:[{nom:'Campo',ico:'plan',tabs:[['visitas','Visitas de campo']]}]},
  ciudadania:{nom:'Ciudadanía',desc:'Familias y público: solo datos agregados',grupos:[{nom:'Ciudadanía',ico:'publico',tabs:[['publico','Consulta pública'],['familia','Mi vivienda']]}]}};
const GRUPO_DE={},ULTIMA={};for(const o of Object.values(ROLES)){o.tabs=o.grupos.flatMap(g=>g.tabs);for(const g of o.grupos)for(const [t] of g.tabs)GRUPO_DE[t]=g}
const ROL_DE={};for(const [r,o] of Object.entries(ROLES))for(const [t] of o.tabs)ROL_DE[t]=r;
const VIAS=['Calle','Carrera','Avenida Calle','Avenida Carrera','Avenida','Diagonal','Transversal','Autopista','Circular','Kilómetro'];
const DIR0={via:'Calle',num:'',letra:'',cruce:'',letraCruce:'',placa:''};
const ALIAS={cl:'Calle',cll:'Calle',call:'Calle',calle:'Calle',kr:'Carrera',kra:'Carrera',cr:'Carrera',cra:'Carrera',carr:'Carrera',carrera:'Carrera',ac:'Avenida Calle',ak:'Avenida Carrera',av:'Avenida',avd:'Avenida',avda:'Avenida',avenida:'Avenida',dg:'Diagonal',diag:'Diagonal',diagonal:'Diagonal',tv:'Transversal',tr:'Transversal',trans:'Transversal',transv:'Transversal',transversal:'Transversal',aut:'Autopista',autop:'Autopista',autopista:'Autopista',cq:'Circular',cir:'Circular',circ:'Circular',circular:'Circular',km:'Kilómetro',kilometro:'Kilómetro'};
const NUMERO=new Set(['#','no','nro','num','numero']),CARD={sur:'Sur',norte:'Norte',este:'Este',oeste:'Oeste'};
const plegar=t=>t.replace(/[\s\S]/g,c=>c.normalize('NFD')[0].toLowerCase());
function leerDir(texto){const tk=plegar(texto).replace(/n\s*[°º]/g,' # ').replace(/[°º]/g,' # ').replace(/[#]/g,' # ').replace(/[-–]/g,' - ').replace(/(\d)([a-z])/g,'$1 $2').replace(/([a-z])(\d)/g,'$1 $2').replace(/[.,;:]/g,' ').split(/\s+/).filter(Boolean);
  const d={...DIR0};let k=0;const pal=[];while(k<tk.length&&/^[a-z]+$/.test(tk[k])&&!NUMERO.has(tk[k]))pal.push(tk[k++]);
  const [a,b]=pal.map(p=>ALIAS[p]);if(a==='Avenida'&&(b==='Calle'||b==='Carrera'))d.via='Avenida '+b;else if(a)d.via=a;
  let e=0;const letra=(c,t)=>d[c]=[d[c],t==='bis'?'Bis':(CARD[t]||t.toUpperCase())].filter(Boolean).join(' ');
  for(;k<tk.length;k++){const t=tk[k],s=tk[k+1],marca=NUMERO.has(t)||(t==='n'&&s!=='#'&&s!=='no');
    if(/^\d+$/.test(t)){if(e===0){d.num=t;e=1}else if(e<=2){d.cruce=t;e=3}else if(e<=4){d.placa=t;e=5}}
    else if(marca){if(e===1)e=2}else if(t==='-'){if(e===3)e=4}else if(t==='n'){if(e===1)letra('letra','norte')}
    else if(CARD[t]&&e===5)letra('letra',t);else if(/^[a-z]$/.test(t)||t==='bis'||CARD[t]){if(e===1)letra('letra',t);else if(e===3)letra('letraCruce',t)}}
  return d}
function conLetra(n,l){const [p,...r]=l.split(' ').filter(Boolean);if(!p)return n;return [p.length===1?n+p:n+' '+p,...r].join(' ')}
const fmtDir=d=>d.num?`${d.via} ${conLetra(d.num,d.letra)}${d.cruce?' # '+conLetra(d.cruce,d.letraCruce):''}${d.placa?'-'+d.placa:''}`:'';
function filtrarB(texto){const q=plegar(texto).trim(),o=b=>{const n=plegar(b.b);if(!q)return 0;if(n.startsWith(q))return 1;const w=n.split(/\s+/);if(q.split(/\s+/).every(t=>w.some(p=>p.startsWith(t))))return 2;return n.includes(q)?3:9};
  return D.barrios.map(b=>[o(b),b]).filter(([x])=>x<9).sort((x,y)=>x[0]-y[0]||x[1].b.localeCompare(y[1].b,'es')).map(([,b])=>b)}
const mismoB=(a,b)=>plegar(a).trim()===plegar(b).trim();
const AM_ICO={inundacion:'M12 3s-5 5.6-5 9a5 5 0 0 0 10 0c0-3.4-5-9-5-9zM3 20c1.5 0 1.5-1 3-1s1.5 1 3 1 1.5-1 3-1 1.5 1 3 1 1.5-1 3-1 1.5 1 3 1',deslizamiento:'M3 20h18L13 6l-3 5-2-2zM15 14l2 2M7 17l1.5-1.5',incendio_forestal:'M12 21a6 6 0 0 0 6-6c0-4-3-6-4-10-1.5 2-2 3.5-2 5-1-1-2-2-2-4-2 2-4 5-4 9a6 6 0 0 0 6 6zM12 21a2.5 2.5 0 0 1-2.5-2.5c0-1.5 1-2.5 2.5-4 1.5 1.5 2.5 2.5 2.5 4A2.5 2.5 0 0 1 12 21z'};
const icoAm=t=>`<span class="ico-am am-${t}" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="${AM_ICO[t]}"/></svg></span>`;
const MEDF={reubicar:'Reubicar',obra:'Mitigar con obra',mejoramiento:'Mitigar: mejoramiento',vigilar:'Vigilar y controlar ocupación',comunicar:'Comunicar'};
// Simula POST /api/vivienda con los datos del lienzo (en la app responde el servidor; sin clave no mira la dirección)
function consultaFam(zona){const f=ST.fam,b=D.barrios.find(x=>mismoB(x.b,f.barrio)),clave=f.clave.trim(),dir=clave?fmtDir(f.dir):'';
  if(f.barrio.trim()&&!b)return{estado:'error',message:'Elige tu barrio de la lista.'};
  if(clave&&!dir)return{estado:'error',message:'Escribe la dirección de tu vivienda.'};
  if(clave.length===8){const i=D.inm.find(i=>fmtDir(leerDir(i.dir))===dir);if(i)return{estado:'vivienda',z:i.z,i}}
  const zs=b&&b.z.some(z=>D.zonas[z])?b.z.filter(z=>D.zonas[z]):null,z=zona||(zs&&zs.length===1?zs[0]:null);
  if(z&&D.zonas[z])return{estado:'zona',z,message:clave?'La clave no coincide.':''};
  return{estado:'elige_zona',zonas:Object.keys(D.zonas).filter(id=>!zs||zs.includes(id)),message:clave?'La clave no coincide con esa dirección. Revisa la clave o elige tu zona.':zs?'Tu barrio está en varias zonas. Elige la tuya.':b?'Elige la zona donde está tu vivienda.':'Para ver tu zona, elige tu barrio o tu zona abajo. Para ver tu casa, usa la clave de la visita.'}}
function famAyuda(){const b=D.barrios.find(x=>mismoB(x.b,ST.fam.barrio));
  return b?(b.z.length===1?`Tu zona: <b>${b.z[0]}</b> · ${esc(D.zonas[b.z[0]]?D.zonas[b.z[0]].nom:'')}`:`Este barrio está en ${b.z.length} zonas: te pediremos elegir la tuya.`):'Sin barrio te mostramos todas las zonas para que elijas la tuya.'}
function famForm(){const f=ST.fam,con=f.clave.trim()!=='',sin=!con&&fmtDir(f.dir)!=='';
  $('#dir-campos').hidden=!con;$('#dir-sin').hidden=con;$('#dir-aviso').hidden=!sin;$('#fam-btn').textContent=con?'Ver mi vivienda':'Ver mi zona'}
function famLista(){const f=ST.fam,op=filtrarB(f.barrio),vis=f.abierto&&op.length>0,i=$('#barrio'),q=plegar(f.barrio).trim();
  i.setAttribute('aria-expanded',vis);if(vis&&f.activo>=0)i.setAttribute('aria-activedescendant','barrio-op-'+f.activo);else i.removeAttribute('aria-activedescendant');
  const res=t=>{const k=q?plegar(t).indexOf(q):-1;return k<0?esc(t):esc(t.slice(0,k))+'<mark>'+esc(t.slice(k,k+q.length))+'</mark>'+esc(t.slice(k+q.length))};
  const l=$('#barrio-lista');if(l)l.remove();if(!vis)return;
  i.insertAdjacentHTML('afterend',`<ul class="cbx-lista" id="barrio-lista" role="listbox" aria-label="Barrios">${op.map((b,k)=>`<li id="barrio-op-${k}" role="option" aria-selected="${k===f.activo}" class="cbx-op" data-barrio="${esc(b.b)}"><span>${res(b.b)}</span><small>${b.z.length>1?b.z.length+' zonas':b.z[0]}</small></li>`).join('')}</ul>`);
  const a=$('#barrio-op-'+f.activo);if(a)a.scrollIntoView({block:'nearest'})}
function famBarrio(v){ST.fam.barrio=v;ST.fam.abierto=false;ST.fam.activo=-1;$('#barrio').value=v;famLista();$('#barrio-ayuda').innerHTML=famAyuda()}
function famDir(d,foco){ST.fam.dir=d;for(const [c,v] of Object.entries(d)){const e=$(`[data-dir="${c}"]`);if(e&&e.value!==v)e.value=v}
  const t=fmtDir(d);$('#dir-prev').innerHTML=`<span class="et">Así la buscamos:</span>${t?`<b>${esc(t)}</b>`:'<span class="et">escribe el número de la vía</span>'}`;if(foco)$(`[data-dir="${foco}"]`).focus()}
function famRepartir(crudo){const d=leerDir(crudo);if(!d.num)return false;famDir(d,d.placa?'placa':d.cruce?'cruce':'num');return true}
function famCampo(c,et,extra){return `<label>${et}<input data-dir="${c}" class="fam-in" value="${esc(ST.fam.dir[c])}" autocomplete="off" spellcheck="false" ${extra}></label>`}
function fichaFam(r){const z=D.zonas[r.z],q=D.fichas[z.tipo],i=r.i;
  return `${r.estado==='zona'&&r.message?`<p class="vacio" role="status">${r.message} Te mostramos el riesgo de tu zona.</p>`:''}<div class="hoja"><div class="hoja-acc"><button class="btn" data-acc="imprimir">Imprimir</button></div>
  <p class="et">Territorio Previene · Gestión del Riesgo</p><h2>Ficha de prevención para tu familia</h2>${i?`<div class="nivel-g niv-${i.n}">Riesgo ${NOM[i.n].toUpperCase()}</div>
  <p>Vivienda <b>${i.id}</b> · ${esc(i.b)} · ${esc(z.nom)}. Amenaza principal: <b>${TIPO[i.t].toLowerCase()}</b>.</p><p style="margin-top:6px">Tu vivienda está priorizada para: <b>${MEDF[i.me]}</b>${i.mo?` (${esc(i.mo.toLowerCase())})`:''}. Un funcionario te visitará para explicarte los pasos.</p>`
  :`<p>Zona <b>${r.z}</b> · ${esc(z.nom)} · ${esc(z.loc.replace('Localidad ',''))}. Amenaza principal: <b>${TIPO[z.tipo].toLowerCase()}</b>. En la zona, <b class="num">${z.pca} %</b> de las viviendas está en riesgo alto o crítico.</p><p style="margin-top:6px">Si tu vivienda está priorizada, un funcionario te visitará para explicarte la medida y los pasos.</p>`}
  <h3>Qué hacer antes</h3><ul>${q.antes.map(x=>`<li>${esc(x)}</li>`).join('')}</ul><h3>Durante la emergencia</h3><ul>${q.durante.map(x=>`<li>${esc(x)}</li>`).join('')}</ul>
  <h3>Para recibir alertas</h3><p>Autoriza en la visita que te enviemos avisos por WhatsApp, SMS o correo cuando la lluvia supere el umbral de tu zona${z.umbral?` (${z.umbral} mm en una hora)`:''}.</p><div class="linea123">Línea de emergencias 123</div></div>`}
function zonasFam(r){return `<section class="zc-g" aria-labelledby="zc-titulo"><div><h2 id="zc-titulo">Elige tu zona</h2><p class="et" role="status">${r.message}</p></div>${['inundacion','deslizamiento','incendio_forestal'].map(t=>{const g=r.zonas.filter(id=>D.zonas[id].tipo===t);
  return g.length?`<section class="zc-grupo" aria-labelledby="zc-${t}"><h3 id="zc-${t}">${icoAm(t)}${TIPO[t]} <span class="et">· ${g.length}</span></h3><ul class="zc-lista">${g.map(id=>{const z=D.zonas[id];return `<li><button type="button" class="zc" data-zc="${id}"><span class="zc-id num">${id}</span><b>${esc(z.nom)}</b><span class="zc-pca"><span class="num">${z.pca} %</span> en riesgo alto o crítico</span><span class="barra"><span style="width:${z.pca}%"></span></span><span class="zc-ir">Ver mi zona →</span></button></li>`}).join('')}</ul></section>`:''}).join('')}</section>`}
function fFamilia(el){const f=ST.fam,r=f.r;
  el.innerHTML=`<div class="fam"><div><h1>Mi vivienda</h1><p class="et">Elige tu barrio para ver el riesgo de tu zona y qué hacer. Si te dejaron una clave en la visita, escríbela con tu dirección para ver la ficha de tu casa.</p></div>
  <form class="card fam-f" data-fam><div class="fam-campo"><label for="barrio" class="fam-paso">1. Tu barrio</label><p class="fam-ayuda">Con tu barrio te mostramos el riesgo de tu zona y qué hacer.</p><div class="cbx"><input id="barrio" class="fam-in" role="combobox" aria-autocomplete="list" aria-expanded="false" aria-controls="barrio-lista" aria-describedby="barrio-ayuda" autocomplete="off" spellcheck="false" placeholder="Escribe las primeras letras, p. ej. porv" value="${esc(f.barrio)}"></div><p id="barrio-ayuda" class="fam-ayuda">${famAyuda()}</p></div>
  <div class="fam-bloque"><div class="fam-campo fam-clave"><label for="cod" class="fam-paso fam-paso-2">2. ¿Te dejaron una clave en la visita?</label><input id="cod" class="fam-in" value="${esc(f.clave)}" placeholder="8 letras y números" maxlength="20" autocomplete="off" autocapitalize="characters" spellcheck="false"></div>
  <fieldset class="dir" id="dir-campos"><legend>Dirección de tu vivienda <span class="et">· con la clave</span></legend><div class="dir-g"><label class="dir-via">Vía<select class="fam-in" data-dir="via">${VIAS.map(v=>`<option${v===f.dir.via?' selected':''}>${v}</option>`).join('')}</select></label>
  ${famCampo('num','Número','inputmode="numeric" placeholder="60" aria-label="Número de la vía"')}${famCampo('letra','Letra','placeholder="A" aria-label="Letra, Bis o sentido de la vía" autocapitalize="characters"')}<span class="dir-s" aria-hidden="true">#</span>
  ${famCampo('cruce','Cruce','inputmode="numeric" placeholder="28" aria-label="Número del cruce"')}${famCampo('letraCruce','Letra','placeholder="B" aria-label="Letra del cruce" autocapitalize="characters"')}<span class="dir-s" aria-hidden="true">-</span>${famCampo('placa','Placa','inputmode="numeric" placeholder="12" aria-label="Placa"')}</div>
  <p class="dir-prev" id="dir-prev" aria-live="polite"></p><p class="fam-ayuda">Puedes pegarla completa en cualquier casilla: «Cra 28 No. 60-12» o «cl 60 28 12».</p></fieldset>
  <p class="fam-ayuda" id="dir-sin">Con la clave y tu dirección verás la ficha de tu casa.</p><p class="fam-ayuda fam-aviso" id="dir-aviso" role="status">Tu dirección solo se usa con la clave. Sin ella te mostramos tu zona.</p></div>
  <div class="fam-acc"><button class="btn prim" id="fam-btn">Ver mi zona</button></div></form>
  ${!r?'':r.estado==='elige_zona'?zonasFam(r):r.estado==='error'?`<p class="vacio" role="status">${esc(r.message)}</p>`:fichaFam(r)}</div>`;
  famDir(f.dir);famForm()}
const IDX={};D.inm.forEach((i,k)=>IDX[i.id]=k);
const PEND=D.op.filter(k=>D.inm[k].v);
const ST={tab:'mapa',sel:D.op[0],zona:D.plan[0].z,f:{t:'',l:'',b:'',z:''},cort:50,timer:null,vsel:null,vz:'',vq:'',vpaso:'lista',hechas:new Set(),fam:{barrio:'',dir:{...DIR0},clave:'',r:null,abierto:false,activo:-1}};
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
const fmt=n=>Math.round(n).toLocaleString('es-CO');
const cop=m=>m>=1000?'$'+(m/1000).toLocaleString('es-CO',{maximumFractionDigits:1})+' mil M':'$'+fmt(m)+' M';
const pN=n=>`<span class="pastilla niv-${n}">${NOM[n]}</span>`;
const pM=m=>`<span class="pastilla med-${m}">${MED[m]}</span>`;
const pasa=i=>{const f=ST.f;return(!f.t||i.t===f.t)&&(!f.l||i.l===f.l)&&(!f.b||i.b===f.b)&&(!f.z||i.z===f.z)};
const fh=h=>{const d=new Date(h.replace(' ','T'));return d.toLocaleDateString('es-CO',{day:'numeric',month:'short'})+' · '+h.slice(11)};

function svgMapa(o){
  let s=`<svg viewBox="${ST.vb.join(' ')}" style="--z:${VB0[2]/ST.vb[2]}" class="mapa-svg${o.tenue?' tenue':''}" preserveAspectRatio="xMidYMid meet" role="img" aria-label="${o.label||'Mapa'}">`+D.base;
  for(const [id,z] of Object.entries(D.zonas)){
    if(o.zonas==='coro')s+=`<polygon class="z-coro${ST.zona===id&&o.selz?' sel':''}" data-zona="${id}" style="fill:${z.coro}" points="${z.media}"><title>${id} · ${esc(z.nom)}</title></polygon>`;
    else if(o.zonas==='estado'){const n=o.niv&&o.niv[id];s+=`<polygon class="z-e z-e-${n||'ninguna'}" data-zona="${id}" points="${z.media}"><title>${id} · ${esc(z.nom)}${n?' · '+NIVC[n]:''}</title></polygon>`}
    else if(o.zonas==='alerta')s+=`<polygon class="z-al${o.on&&o.on.has(id)?' on':''}" data-zona="${id}" points="${z.media}"/>`;
    else s+=`<polygon class="z-media" data-zona="${id}" points="${z.media}"/><polygon class="z-alta" data-zona="${id}" points="${z.alta}"/>`;
    if(z.cauce)s+=`<polyline class="cauce" points="${z.cauce}"/>`;
  }
  if(o.calor){s+=`<defs><filter id="difuso" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="16"/></filter></defs><g filter="url(#difuso)">`;for(const i of D.inm)if(pasa(i))s+=`<circle cx="${i.x}" cy="${i.y}" r="20" fill="#B91C1C" fill-opacity="${(0.03+0.45*(i.p/100)**1.5).toFixed(3)}"/>`;s+='</g>'}
  if(o.puntos){const c=o.campo||'n',lv=typeof c==='function'?c:(i=>i[c]),r=o.r||4;
    for(const k of D.od){const i=D.inm[k];if(o.solo&&!o.solo(i,k))continue;s+=`<circle class="p n-${lv(i)}${pasa(i)?'':' oculto'}" data-i="${k}" cx="${i.x}" cy="${i.y}" r="${r}"/>`}
    if(ST.sel!=null&&!o.tenue){const i=D.inm[ST.sel];s+=`<circle class="p sel n-${lv(i)}" data-i="${ST.sel}" cx="${i.x}" cy="${i.y}" r="${r*1.7}"/>`}}
  if(o.etq)for(const [id,z] of Object.entries(D.zonas))s+=`<text class="etq" x="${z.cx}" y="${z.cy}">${id}</text>`;
  if(o.est)for(const e of D.est)s+=`<g class="est"><circle cx="${e.x}" cy="${e.y}" r="9"/><text x="${e.x}" y="${e.y+28}">${e.id}</text></g>`;
  return s+'</svg>';
}
function leyenda(){const c={critico:0,alto:0,medio:0,bajo:0};D.inm.forEach(i=>{if(pasa(i))c[i.n]++});
  return `<div class="leyenda">${Object.keys(NOM).map(n=>`<span class="pastilla niv-${n}">${NOM[n]} <span class="num">${c[n]}</span></span>`).join('')}<span class="ley-z alta">Amenaza alta</span><span class="ley-z media">Amenaza media</span><span class="ley-c">Cauce</span></div>`}

function fKpis(el){const a=D.meta.antes;el.innerHTML=`<div class="kpi"><p class="et">Inmuebles críticos</p><p class="g num">${a.crit}</p><p class="et num">de 910 · ${fmt(a.pcrit)} personas</p></div><div class="kpi"><p class="et">Inmuebles altos</p><p class="g num">${a.alto}</p><p class="et num">${fmt(a.palto)} personas</p></div><div class="kpi ancho"><p class="et">Población vulnerable en riesgo crítico</p><p class="vuln num"><b>${a.m5}</b> menores de 5 · <b>${a.ma}</b> adultos mayores · <b>${a.di}</b> con discapacidad</p><p style="margin-top:6px">${chip('sample','modelo de riesgo')}</p></div>`}
function fMetas(el){const a=D.meta.antes,d=metaPres();const c=(t,x,y)=>`<div class="kpi meta"><p class="et">${t}</p><p class="g num">${x} <span class="flecha">→</span> <span class="desp">${y}</span></p><p class="et num">${x?Math.round((x-y)/x*100):0} % menos con el plan</p></div>`;
  el.innerHTML=c('Inmuebles críticos',a.crit,d.crit)+c('Personas en riesgo crítico',a.pcrit,d.pcrit)+c('Menores de 5 en crítico',a.m5,d.m5)+c('Adultos mayores en crítico',a.ma,d.ma)+c('Discapacidad en crítico',a.di,d.di)}
const opt=(v,t,cur)=>`<option value="${esc(v)}"${v===cur?' selected':''}>${esc(t)}</option>`;
function fFiltros(el){const f=ST.f,act=f.t||f.l||f.b||f.z;el.innerHTML=`<label>Tipo de amenaza<select data-f="t">${opt('','Todas',f.t)}${Object.keys(TIPO).map(k=>opt(k,TIPO[k],f.t)).join('')}</select></label><label>Localidad<select data-f="l">${opt('','Todas',f.l)}${D.fil.l.map(x=>opt(x,x.replace('Localidad ',''),f.l)).join('')}</select></label><label>Barrio<select data-f="b">${opt('','Todos',f.b)}${D.fil.b.map(x=>opt(x,x,f.b)).join('')}</select></label><label>Zona<select data-f="z">${opt('','Todas',f.z)}${D.fil.z.map(x=>opt(x,x+' · '+D.zonas[x].nom,f.z)).join('')}</select></label>${act?'<button class="limpiar" data-acc="limpiar">Quitar filtros</button>':''}`}
function fLista(el){const xs=D.op.filter(k=>pasa(D.inm[k])),n=xs.length,top=xs.slice(0,100);
  if(!n){el.innerHTML='<p class="vacio">Ningún inmueble cumple los filtros. <button class="limpiar" data-acc="limpiar">Quitar filtros</button></p>';return}
  const cab=`<p class="cuenta et num">${fmt(n)} inmuebles${n>100?' · se muestran los 100 primeros':''}</p>`;
  if(el.dataset.forma==='tabla')el.innerHTML=cab+`<table class="tb"><thead><tr><th>#</th><th>Inmueble</th><th>Barrio · zona</th><th>Amenaza</th><th>Puntaje</th><th>Nivel</th><th>Personas</th><th>Medida del plan</th></tr></thead><tbody>${top.map(k=>{const i=D.inm[k];return `<tr data-i="${k}" tabindex="0"${ST.sel==k?' aria-selected="true"':''}><td class="num et">${i.pr}</td><td><b>${i.id}</b></td><td class="nw">${esc(i.b)} · ${i.z}</td><td>${TIPO[i.t]}</td><td class="num"><b>${i.p.toFixed(1)}</b></td><td>${pN(i.n)}</td><td class="num">${i.pe}</td><td>${pM(i.me)}</td></tr>`}).join('')}</tbody></table>`;
  else el.innerHTML=cab+`<ol class="filas">${top.map(k=>{const i=D.inm[k];return `<li><button class="fila" data-i="${k}"${ST.sel==k?' aria-current="true"':''}><span class="num et">#${i.pr}</span><span><b>${i.id}</b><br><span class="et nw">${esc(i.b)} · ${i.z}</span></span><span class="num"><b>${i.p.toFixed(1)}</b></span>${pN(i.n)}</button></li>`}).join('')}</ol>`}
function fMapa(el){const ten='tenue' in el.dataset,calor=ST.capa==='calor'&&!ten;
  el.innerHTML=svgMapa({puntos:!calor,calor,r:+(el.dataset.r||4),tenue:ten,label:calor?'Mapa de calor del riesgo':'Zonas de amenaza, cauces e inmuebles por nivel de riesgo'})
  +(ten||'sinley' in el.dataset?'':calor?'<div class="leyenda"><span>Concentración de riesgo</span><span class="et">menor</span><span class="grad-c"></span><span class="et">mayor</span><span class="et">· cada vivienda pesa según su puntaje</span></div>':leyenda())
  +(ten?'':`<div class="capa-tog" role="group" aria-label="Forma del mapa"><button data-capa="puntos" aria-pressed="${!calor}">Puntos</button><button data-capa="calor" aria-pressed="${calor}">Calor</button></div>`)}
function fDetalle(el){if(ST.sel==null){el.innerHTML='<p class="vacio">Elige un inmueble en el mapa o en la lista para ver por qué tiene ese puntaje.</p>';return}
  const i=D.inm[ST.sel],mx=Math.max(...i.ap.map(a=>a[1]),1);
  el.innerHTML=`<p class="et">${i.id} · ${esc(i.b)} · ${i.z}</p><p class="punt num">${i.p.toFixed(1)} ${pN(i.n)}</p><p class="et">Prioridad <b class="num">#${i.pr}</b> de 910 · ${TIPO[i.t]}</p>
  <h3 class="sub">¿Qué subió su puntaje?</h3><ul class="aportes">${i.ap.map(a=>`<li><span>${esc(a[0])}</span><span class="num">+${a[1].toFixed(1)}</span><div class="barra"><span class="c-${a[2]}" style="width:${(a[1]/mx*100).toFixed(0)}%"></span></div></li>`).join('')}</ul>
  <h3 class="sub">Con el plan</h3><p class="conplan">${pM(i.me)}${i.mo?`<span class="et">${i.mo}</span>`:''}</p><p class="num">${i.p.toFixed(1)} ${pN(i.n)} <span class="flecha">→</span> <b>${i.pp.toFixed(1)}</b> ${pN(i.np)}</p>
  <h3 class="sub">Componentes del modelo</h3><ul class="comps">${i.c.map((v,k)=>`<li><span>${COMP[k]}</span><span class="num">${v.toFixed(2)}</span></li>`).join('')}</ul>
  <h3 class="sub">Personas</h3><p class="num">${i.pe} personas · ${i.m5} menores de 5 · ${i.ma} adultos mayores · ${i.di} con discapacidad</p>
  ${i.v||i.q.length?`<h3 class="sub">Calidad del dato</h3><p style="display:flex;flex-wrap:wrap;gap:4px">${i.v?'<span class="pastilla nueva">Requiere visita técnica</span>':''}${i.q.map(m=>`<span class="pastilla marca-q">${MARCA[m]}</span>`).join('')}</p>`:''}
  <p style="margin-top:16px"><button class="btn prim" data-acc="ficha">Ficha para la familia</button></p>`}
const RN={critico:0,alto:1,medio:2,bajo:3};
function marcarPlan(){const c=$('.cort .plan');if(!c)return;
  c.querySelectorAll('circle.p').forEach(e=>{const i=D.inm[e.dataset.i],n=nivelPlan(i);e.setAttribute('class',`p n-${n}${RN[n]>RN[i.n]?' mejora':''}${e.classList.contains('sel')?' sel':''}${e.classList.contains('oculto')?' oculto':''}`)});
  c.querySelectorAll('polygon[data-zona]').forEach(z=>{z.classList.toggle('z-fin',FIN.has(z.dataset.zona));z.classList.toggle('z-nofin',!FIN.has(z.dataset.zona))});
  const l=$('#lab-plan');if(l)l.textContent=`Con el plan · ${metaPres().crit} críticos`}
function fCortina(el){el.innerHTML=`<div class="cort"><div class="capa">${svgMapa({puntos:1,campo:'n',r:3.6,etq:1,label:'Hoy'})}</div><div class="capa plan" style="clip-path:inset(0 0 0 ${ST.cort}%)">${svgMapa({puntos:1,campo:nivelPlan,r:3.6,etq:1,label:'Con el plan'})}</div><div class="linea-c" style="left:${ST.cort}%"><span class="asa" role="slider" tabindex="0" aria-label="Comparar hoy y con el plan: arrastra o usa las flechas" aria-valuemin="0" aria-valuemax="100" aria-valuenow="${Math.round(ST.cort)}" aria-valuetext="${Math.round(ST.cort)} % con el plan" title="Arrastra para comparar">⇆</span></div><span class="lab izq">Hoy · ${D.meta.antes.crit} críticos</span><span class="lab der" id="lab-plan">Con el plan · ${metaPres().crit} críticos</span><div class="ley-plan"><span class="lp fin">Zona que se interviene</span><span class="lp nofin">No alcanza el dinero</span><span class="lp mej">Vivienda que baja de nivel</span><span class="et">Arrastra ⇆ para comparar con hoy</span></div></div>`}
function fTablaPlan(el){setTimeout(marcarPlan);const c=el.dataset.forma==='compacta';
  el.innerHTML=`<table class="tb"><thead><tr><th>Orden</th><th>Zona</th>${c?'':'<th>Amenaza</th>'}<th>Medida principal</th><th>Presupuesto</th><th>Críticos</th>${c?'':'<th>Personas en crítico</th><th>Costo</th><th>Regla</th>'}</tr></thead><tbody>${D.plan.map(r=>`<tr data-zona="${r.z}" tabindex="0"${ST.zona===r.z?' aria-selected="true"':''}><td class="num"><b>${r.orden}</b></td><td class="nw"><b>${r.z}</b>${c?'':`<br><span class="et">${esc(D.zonas[r.z].nom)}</span>`}</td>${c?'':`<td>${TIPO[r.tipo]}</td>`}<td>${pM(r.med)}</td><td>${FIN.has(r.z)?'<span class="pastilla med-comunicar">Alcanza</span>':'<span class="pastilla marca-q">No alcanza</span>'}</td><td class="num nw">${r.ca} → <b>${FIN.has(r.z)?r.cd:r.ca}</b></td>${c?'':`<td class="num nw">${r.pa} → <b>${FIN.has(r.z)?r.pd:r.pa}</b></td><td class="num nw">${cop(r.costo)}</td><td class="regla">${esc(r.regla)}</td>`}</tr>`).join('')}</tbody></table>`}
function fZonaDet(el){const r=D.plan.find(x=>x.z===ST.zona)||D.plan[0],z=D.zonas[r.z],mx=Math.max(r.costo,r.creub,1);
  const mez=Object.entries(r.mez).filter(([,v])=>v).map(([k,v])=>`<li>${pM(k)}<span class="num">${v} inmuebles</span></li>`).join('');
  el.innerHTML=`<p class="et">Orden ${r.orden} de ${D.plan.length} · ${TIPO[r.tipo]} · ${esc(z.loc)}</p><h2>${r.z} · ${esc(z.nom)}</h2><p style="margin:4px 0 8px">${FIN.has(r.z)?'<span class="pastilla med-comunicar">Alcanza con el presupuesto</span>':'<span class="pastilla marca-q">No alcanza con el presupuesto</span>'}</p><p>${esc(r.regla)}</p>
  <h3 class="sub">Medidas</h3><ul class="mez">${mez}</ul>${r.obra?`<p class="et" style="margin-top:6px">Obra: ${esc(r.obra.nombre)} · ${r.obra.cant.toLocaleString('es-CO')} ${r.obra.unidad} · ${cop(r.obra.costo)}${ST.fon.nasa_power?` · hacerla en temporada seca (${ventana()[0]}–${ventana().slice(-1)[0]})`:''}</p>`:''}
  <h3 class="sub">Meta en la zona</h3><p class="num">Críticos ${r.ca} → <b>${r.cd}</b> · personas en crítico ${r.pa} → <b>${r.pd}</b><br>Menores, mayores y discapacidad en crítico ${r.va} → <b>${r.vd}</b></p>
  <h3 class="sub">Mitigar vs. reubicar</h3><div class="cmp"><span>Plan propuesto</span><div class="barra g"><span class="c-plan" style="width:${(r.costo/mx*100).toFixed(1)}%"></span></div><span class="num">${cop(r.costo)}</span><span>Reubicar ${r.ncrub} críticos y altos</span><div class="barra g"><span class="c-reub" style="width:${(r.creub/mx*100).toFixed(1)}%"></span></div><span class="num">${cop(r.creub)}</span></div>
  <p class="et num" style="margin-top:8px">${r.pprot?`${r.pprot} personas bajan de nivel · ${cop(r.costo/r.pprot)} por persona`:'Ninguna persona baja de nivel con estas medidas'}</p>`}
/* Serie que se reproduce en Escenarios: estaciones propias, historial guardado o pronóstico de 72 h. */
function tlDatos(){const S=D.cond.serie;
  if(ST.ent==='est')return {i0:0,n:D.ll.H.length,H:D.ll.H,lin:Object.entries(D.ll.S).map(([e,v])=>[`var(--serie-${e})`,v]),
    ley:D.est.map(e=>`<span><i style="background:var(--serie-${e.id})"></i>${e.id} ${esc(e.nom)}</span>`).join('')};
  const i0=ST.ent==='hist'?0:S.ahora,n=ST.ent==='hist'?S.ahora+1:Math.min(73,S.horas.length-S.ahora),zs=Object.values(S.zonas),
    mx=Array.from({length:n},(_,k)=>Math.max(0,...zs.map(z=>z.lluvia[i0+k]||0)));
  return {i0,n,H:S.horas.slice(i0,i0+n),lin:[['var(--serie-EST-01)',mx]],ley:'<span><i style="background:var(--serie-EST-01)"></i>Lluvia por hora en la zona que más llueve</span>'}}
function fTimeline(el){const T=tlDatos(),MX=50,y=v=>(78-v/MX*76).toFixed(1),k=ST.pos[ST.ent];let g='';
  for(const [c,v] of T.lin)g+=`<polyline style="stroke:${c}" points="${v.map((x,i)=>i+','+y(x||0)).join(' ')}"/>`;
  el.innerHTML=`<div class="tl"><button class="play" data-acc="play" aria-label="Reproducir">▶</button><div class="tl-g"><svg viewBox="0 0 ${T.n} 80" preserveAspectRatio="none" aria-hidden="true">${g}<line class="um" x1="0" x2="${T.n}" y1="${y(20)}" y2="${y(20)}"/><line id="cur" class="cur" x1="${k}" x2="${k}" y1="0" y2="80"/></svg><input id="t" type="range" min="0" max="${T.n-1}" value="${k}" aria-label="Hora de la repetición"></div><div class="tl-ley">${T.ley}<span><i class="um-i"></i>Umbral más bajo: 20 mm/h</span></div></div>`}
function fCalidad(el){const c=D.cal,t=c.tot;el.innerHTML=`<div class="cal-tot"><div><p class="et">Filas leídas</p><p class="g num">${c.leidas}</p></div><span class="flecha" style="font-size:24px">→</span><div><p class="et">Inmuebles limpios</p><p class="g num">${t.inmuebles}</p></div><p class="et num">${fmt(t.hogares)} hogares · ${fmt(t.personas)} personas · ${t.menores_5} menores de 5 · ${t.adultos_mayores} adultos mayores · ${t.personas_discapacidad} con discapacidad</p></div>
  <div class="cal-grid">${c.reglas.map(r=>`<article class="cal${r.conteo?'':' cero'}"><p class="g num">${r.conteo}</p><h3>${esc(r.titulo)} ${r.nueva?'<span class="pastilla nueva">No anunciado</span>':''}</h3><p>${esc(r.descripcion)}</p><p class="et">${esc(r.accion)}</p>${r.ids.length?`<p class="ids">${r.ids.slice(0,8).map(id=>IDX[id]!=null?`<button class="chip-id num" data-ir="${IDX[id]}" title="Ver en el mapa">${id}</button>`:`<span class="chip-id num">${id}</span>`).join('')}${r.ids.length>8?`<span class="et">y ${r.ids.length-8} más</span>`:''}</p>`:''}</article>`).join('')}</div>`}
function fPubMapa(el){el.innerHTML=svgMapa({zonas:'coro',etq:1,selz:1,label:'Porcentaje de viviendas en riesgo alto o crítico por zona'})+`<div class="leyenda"><span>Viviendas en riesgo alto o crítico</span><span class="num">${Math.round(D.pca[0])} %</span><span class="grad"></span><span class="num">${Math.round(D.pca[1])} %</span></div>`}
function fPubTabla(el){const z=D.zonas[ST.zona];el.innerHTML=`<p class="aviso-pub">● Solo datos agregados</p><h2 style="margin-top:12px">${ST.zona} · ${esc(z.nom)}</h2><p class="et">${TIPO[z.tipo]} · ${esc(z.loc)} · ${z.inm} viviendas · <b class="num">${z.pca} %</b> en riesgo alto o crítico</p>
  <h3 class="sub">Qué hacer en esta zona</h3><ul style="margin:0;padding-left:18px;display:grid;gap:4px">${D.fichas[z.tipo].antes.map(x=>`<li>${esc(x)}</li>`).join('')}</ul>
  <h3 class="sub">Riesgo por barrio</h3><table class="tb"><thead><tr><th>Barrio</th><th>Zonas</th><th>Viviendas</th><th>En riesgo alto o crítico</th></tr></thead><tbody>${D.barrios.map(b=>`<tr data-zona="${b.z[0]}"><td><b>${esc(b.b)}</b></td><td class="nw">${b.z.join(', ')}</td><td class="num">${b.n<5?'—':b.n}</td><td class="num">${b.n<5?'<span class="et">Dato protegido (menos de 5)</span>':b.pca+' %'}</td></tr>`).join('')}</tbody></table>
  <p class="et" style="margin-top:10px">No se muestran viviendas, hogares ni personas individuales. Grupos de menos de 5 viviendas se ocultan.</p>`}
function fichaHTML(k,modal){const i=D.inm[k],f=D.fichas[i.t],z=D.zonas[i.z];return `<div class="hoja"${modal?' role="dialog" aria-modal="true" aria-label="Ficha de prevención"':''}><div class="hoja-acc"><button class="btn" data-acc="imprimir">Imprimir</button>${modal?'<button class="btn" data-acc="cerrar">Cerrar</button>':''}</div>
  <p class="et">Territorio Previene · Gestión del Riesgo</p><h2>Ficha de prevención para tu familia</h2><div class="nivel-g niv-${i.n}">Riesgo ${NOM[i.n].toUpperCase()}</div>
  <p>Vivienda <b>${i.id}</b> · ${esc(i.b)} · ${esc(z.nom)}. Amenaza principal: <b>${TIPO[i.t].toLowerCase()}</b>.</p><p style="margin-top:6px">Tu vivienda está priorizada para: <b>${MED[i.me]}</b>${i.mo?` (${i.mo.toLowerCase()})`:''}. Un funcionario te visitará para explicarte los pasos.</p>
  <h3>Qué hacer antes</h3><ul>${f.antes.map(x=>`<li>${esc(x)}</li>`).join('')}</ul><h3>Durante la emergencia</h3><ul>${f.durante.map(x=>`<li>${esc(x)}</li>`).join('')}</ul>
  <h3>Para recibir alertas</h3><p>Autoriza en la visita que te enviemos avisos por WhatsApp, SMS o correo cuando la lluvia supere el umbral de tu zona${z.umbral?` (${z.umbral} mm en una hora)`:''}.</p><div class="linea123">Línea de emergencias 123</div></div>`}
function ficha(k){$('#ficha').innerHTML=fichaHTML(k,1);$('#ficha').hidden=false;$('#ficha .btn').focus()}

function motivo(i){if(i.q.includes('construccion_nueva_sin_visita'))return 'Construcción 2026 sin visita';if(i.q.includes('dato_imputado'))return 'Dato imputado: confirmar material o estado';if(i.q.includes('amenaza_inconsistente_con_poligono'))return 'Verificar nivel de amenaza';return 'Nunca visitado'}
function pendientes(){return PEND.filter(k=>!ST.vz||D.inm[k].z===ST.vz)}
const sinTilde=t=>String(t).normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase();
function buscadas(){const q=sinTilde(ST.vq.trim());return pendientes().filter(k=>{const i=D.inm[k];return !q||sinTilde(i.dir+' '+i.id+' '+i.b).includes(q)})}
function fVis(el){el.dataset.paso=ST.vpaso;if(ST.vpaso==='form'){fVisForm(el);return}
  const xs=pendientes(),crit=xs.filter(k=>['critico','alto'].includes(D.inm[k].n)).length;
  el.innerHTML=`<div class="vis-col"><section class="card scroll"><label class="vis-z et">Buscar vivienda<input type="search" data-vq value="${esc(ST.vq)}" placeholder="Buscar por dirección, código o barrio" autocomplete="off"></label>
  <div class="vis-res"><div><p class="et">Pendientes</p><p class="g num">${xs.length-[...ST.hechas].filter(k=>xs.includes(k)).length}</p></div><div><p class="et">Críticos o altos</p><p class="g num">${crit}</p></div><div><p class="et">Hechas hoy</p><p class="g num">${ST.hechas.size}</p></div></div>
  <label class="vis-z et">Zona <select data-vz>${opt('','Todas',ST.vz)}${D.fil.z.map(x=>opt(x,x+' · '+D.zonas[x].nom,ST.vz)).join('')}</select></label>
  <p class="et" style="margin:8px 0 4px">Ruta sugerida: primero las de mayor prioridad del plan</p>
  <div id="vis-filas"></div></section>${fVisSel()}</div><section class="card mapa" id="vis-mapa"></section>`;fVisFilas($('#vis-filas'));fVisMapa($('#vis-mapa'))}
function fVisFilas(el){const xs=buscadas();el.innerHTML=xs.length?`<ol class="filas">${xs.slice(0,80).map(k=>{const i=D.inm[k],ok=ST.hechas.has(k);return `<li><button class="fila vis" data-vk="${k}"${ST.vsel==k?' aria-current="true"':''}><span class="num et">#${i.pr}</span><span><b>${i.id}</b> ${ok?'<span class="pastilla med-comunicar">Visitada</span>':''}<br><span class="et">${esc(i.dir)} · ${esc(i.b)}</span><br><span class="et">${motivo(i)}</span></span>${pN(i.n)}</button></li>`}).join('')}</ol>`:'<p class="vacio">No hay visitas pendientes con esa búsqueda.</p>'}
function fVisSel(){const k=ST.vsel;if(k==null)return '<section class="card vis-sel"><p class="vacio">Elige una vivienda de la lista o del mapa para ver su resumen.</p></section>';const i=D.inm[k];
  return `<section class="card vis-sel" aria-label="Vivienda elegida"><p class="et">Vivienda elegida · ${esc(i.z)} · ${esc(D.zonas[i.z].nom)}</p><p class="vis-sel-id"><b>${i.id}</b> ${ST.hechas.has(k)?'<span class="pastilla med-comunicar">Visitada</span>':''}</p><p class="et">${esc(i.dir)} · ${esc(i.b)}</p>
  <p>${pN(i.n)} <span class="num et">${i.p.toFixed(1)} puntos · ${motivo(i)}</span></p>${i.cl?`<p class="et">Clave para la familia: <b class="num">${esc(i.cl)}</b></p>`:''}
  <button type="button" class="btn prim" data-acc="visitar">Realizar visita</button></section>`}
function fVisForm(el){const k=ST.vsel,i=D.inm[k],z=D.zonas[i.z];const ch=(t)=>`<label class="op"><input type="checkbox"> ${t}</label>`;
  el.innerHTML=`<div class="vp"><header class="vp-cab"><div class="vp-cab-in"><button type="button" class="btn" data-acc="vis-volver">← Volver a visitas</button>
  <div class="vp-tit"><h1 id="vp-tit" tabindex="-1">Visita a ${i.id}</h1><p class="et">${esc(i.dir)} · ${esc(i.b)}</p></div>${pN(i.n)}</div></header>
  <div class="vp-cuerpo"><aside class="card vp-ficha" aria-label="Resumen de la vivienda"><details${matchMedia('(min-width: 1200px)').matches?' open':''}><summary>Resumen de la vivienda</summary><div class="vp-ficha-in">
  <p class="et">${esc(i.z)} · ${esc(z.nom)}</p><p>${pN(i.n)} <span class="num et">${i.p.toFixed(1)} puntos</span></p>
  <div><h2 class="h">Por qué se visita</h2><p>${motivo(i)}</p></div>
  <div><h2 class="h">Personas</h2><dl class="vp-per"><div><dt class="et">Personas</dt><dd class="num">${i.pe}</dd></div><div><dt class="et">Menores de 5</dt><dd class="num">${i.m5}</dd></div><div><dt class="et">Adultos mayores</dt><dd class="num">${i.ma}</dd></div><div><dt class="et">Con discapacidad</dt><dd class="num">${i.di}</dd></div></dl></div>
  ${i.cl?`<p class="vp-clave">Clave para la familia: <b class="num">${esc(i.cl)}</b></p>`:''}
  <div class="card mapa vp-loc">${svgMapa({puntos:1,r:5,solo:(_,j)=>j===k,label:'Ubicación de la vivienda'})}</div></div></details></aside>
  <form class="vp-form" data-visita onsubmit="return false">
  <section class="card vp-sec"><h2>Ocupación</h2><fieldset><legend>¿Hay personas en la vivienda?</legend><div class="vp-ops"><label class="op"><input type="radio" name="hay" checked> Sí</label><label class="op"><input type="radio" name="hay"> No</label></div></fieldset></section>
  <section class="card vp-sec"><h2>Estructura: material y estado</h2><div class="vp-2"><label class="campo">Material observado<select><option>Bloque/concreto</option><option>Mixto</option><option>Bahareque</option><option>Madera</option><option>Materiales recuperados</option></select></label>
  <label class="campo">Estado estructural<select><option>Bueno</option><option selected>Regular</option><option>Malo</option></select></label></div></section>
  <section class="card vp-sec"><h2 id="vp-h-sen">Señales observadas</h2><fieldset aria-labelledby="vp-h-sen"><div class="vp-2">${ch('Grietas nuevas en muros o piso')}${ch('Humedad o agua estancada')}${ch('Muro o árbol inclinado')}${ch('Construcción o ampliación en curso')}</div></fieldset></section>
  <section class="card vp-sec"><h2>Hogares que autorizan notificaciones</h2><label class="campo vp-num">Número de hogares<input type="number" min="0" value="1" inputmode="numeric"></label></section>
  <section class="card vp-sec"><h2>Observaciones y fotos</h2><label class="campo">Observaciones<textarea rows="4" placeholder="Lo que viste en la visita"></textarea></label><p><button type="button" class="btn vp-foto">Agregar foto</button></p></section>
  </form></div>
  <div class="vp-acc"><div class="vp-acc-in"><p class="et">Funciona sin conexión: se sincroniza al volver la señal y el puntaje se recalcula con lo observado.</p><button type="button" class="btn" data-acc="vis-volver">Cancelar</button><button type="button" class="btn prim" data-acc="guardar">Guardar visita</button></div></div></div>`}
function salirVisita(){ST.vpaso='lista';ST.vb=ST.vbAntes||VB0.slice();fill();const b=$('[data-acc=visitar]');if(b)b.focus()}
function fVisMapa(el){const vis=new Set(buscadas());el.innerHTML=svgMapa({puntos:1,r:5,solo:(i,k)=>vis.has(k),label:'Inmuebles pendientes de visita'})}

/* ---------- fuentes, origen de los datos y condición de hoy ---------- */
const NIVC={normal:'Normal',atencion:'Atención',alerta:'Alerta',sin_datos:'Sin datos'};
const CLS={normal:'niv-bajo',atencion:'niv-medio',alerta:'niv-critico',sin_datos:'marca-q'};
const RANK={alerta:3,atencion:2,normal:1,sin_datos:0};
const pC=(n,t)=>`<span class="pastilla ${CLS[n]}">${esc(t||NIVC[n])}</span>`;
const FU={};D.cond.fuentes.forEach(f=>FU[f.id]=f);
const NOMF={sample:'Datos del reto',open_meteo:'Open-Meteo',nasa_power:'NASA POWER'};
Object.assign(ST,{fon:{open_meteo:true,nasa_power:true},capa:'puntos',ent:'est',
  pos:{est:D.h0,hist:D.cond.serie.ahora,pron:0},pres:D.meta.costo,
  man:{zona:'ZD-01',l1:0,l24:60,l72:0,suelo:'',tmax:'',hr:'',viento:'',secos:0,mes:false}});
const clave=()=>(ST.fon.open_meteo?'1':'0')+(ST.fon.nasa_power?'1':'0');
const fecha=iso=>new Date(iso).toLocaleString('es-CO',{day:'numeric',month:'short',hour:'2-digit',minute:'2-digit'});
const chip=(f,extra)=>`<button class="origen" data-fuente="${f}" title="¿De dónde sale este dato?"><span aria-hidden="true">ⓘ</span> ${NOMF[f]}${extra?' · '+esc(extra):''}</button>`;
const estadoF=f=>f==='sample'?'ok':ST.fon[f]?FU[f].estado:'apagada';
const txtEstado=e=>e==='ok'?'● Funcionando':e==='apagada'?'○ Apagada':'● '+e;
const SIAPAGAS={sample:'No se puede apagar: es la base del puntaje y del plan.',
  open_meteo:'Sin pronóstico: la ladera usa solo el satélite (con días de retraso), el incendio usa promedios del satélite y en Escenarios se desactiva «Pronóstico 72 h».',
  nasa_power:'La ladera pierde la confirmación por satélite y el incendio deja de comparar con la lluvia normal del mes.'};
function dlFuente(x){return `<dl class="dl"><dt>Qué aporta</dt><dd>${esc(x.aporta)}</dd><dt>Dónde se usa</dt><dd>${esc(x.usado_en)}</dd><dt>Cada cuánto</dt><dd>${esc(x.frecuencia)}</dd><dt>Ojo</dt><dd>${esc(x.detalle)}</dd><dt>Si la apagas</dt><dd>${esc(SIAPAGAS[x.id])}</dd><dt>Licencia</dt><dd>${esc(x.licencia)}</dd><dt>Cómo citarla</dt><dd class="et">${esc(x.cita)}</dd></dl>`}
function origen(f){const x=FU[f],e=estadoF(f);$('#ficha').innerHTML=`<div class="hoja" role="dialog" aria-modal="true" aria-label="De dónde sale este dato"><div class="hoja-acc"><button class="btn" data-acc="cerrar">Cerrar</button></div>
  <p class="et">¿De dónde sale este dato?</p><h2>${esc(x.nombre)}</h2><p class="estado-f ${e==='ok'?'ok':'off'}">${txtEstado(e)}${x.ultima_consulta&&e==='ok'?' · consultada '+fecha(x.ultima_consulta):''}</p>${dlFuente(x)}
  <p style="margin-top:14px"><a class="btn" href="#fuentes" data-acc="cerrar">Ver todas las fuentes</a></p></div>`;$('#ficha').hidden=false;$('#ficha .btn').focus()}
function fFuentes(el){el.innerHTML=`<p class="et" style="max-width:72ch;margin-bottom:14px">Cada número de la app viene de una de estas fuentes. Si apagas una, la app sigue funcionando y avisa qué deja de calcular. Junto a cada dato verás <span class="origen" style="pointer-events:none"><span aria-hidden="true">ⓘ</span> su fuente</span>: tócalo para saber de dónde sale.</p>
  <div class="fu-grid">${D.cond.fuentes.map(x=>{const on=x.id==='sample'||ST.fon[x.id],e=estadoF(x.id);return `<article class="fu${on?'':' apagada'}"><header><h2>${esc(x.nombre)}</h2>${x.se_puede_apagar?`<button class="switch" role="switch" aria-checked="${on}" data-sw="${x.id}" aria-label="Encender o apagar ${esc(x.nombre)}"><span></span></button>`:'<span class="et">Siempre encendida</span>'}</header>
  <p class="estado-f ${e==='ok'?'ok':'off'}">${txtEstado(e)}${x.ultima_consulta&&on?' · consultada '+fecha(x.ultima_consulta):''}</p>${dlFuente(x)}</article>`}).join('')}</div>`}
const AMZ={inundacion:'Cauce (inundación)',ladera:'Ladera (deslizamiento)',incendio:'Cobertura vegetal (incendio)'};
const condZonas=()=>D.cond.var[clave()].slice().sort((a,b)=>RANK[b.nivel]-RANK[a.nivel]||a.id_zona.localeCompare(b.id_zona));
function fCondCab(el){const on=['open_meteo','nasa_power'].filter(f=>ST.fon[f]);el.innerHTML=`<h1>Condición de hoy</h1><p class="et" style="max-width:72ch">Cómo están hoy los cauces, las laderas y las coberturas vegetales, y qué se espera los próximos días. Primero las zonas en alerta. <b>No cambia el puntaje ni el plan</b>: sirve para avisar y programar visitas.</p>
  <p class="cc-f">${on.length?'<span class="et">Datos de</span> '+on.map(f=>chip(f,'consultado '+fecha(FU[f].ultima_consulta))).join(' '):'<span class="pastilla marca-q">Fuentes externas apagadas</span>'} <a href="#fuentes" class="limpiar">Encender o apagar fuentes</a></p>`}
const fDia=f=>new Date(f+'T12:00').toLocaleDateString('es-CO',{weekday:'short',day:'numeric'});
function fCondLista(el){el.innerHTML=condZonas().map(z=>`<article class="cz${ST.zona===z.id_zona?' sel':''}" data-zona="${z.id_zona}"><header><div><p class="et">${z.id_zona} · ${AMZ[z.amenaza]}</p><h2>${esc(z.nombre_zona)}</h2></div>${pC(z.nivel,z.etiqueta)}</header>
  <p>${esc(z.resumen)}</p>${z.aviso?`<p class="aviso">${esc(z.aviso)}</p>`:''}
  ${z.motivos.length?`<ul class="mot">${z.motivos.map(m=>`<li class="${m.cumple?'si':''}"><span class="mk" aria-label="${m.cumple?'se cumple':'no se cumple'}">${m.cumple?'▲':'·'}</span><span>${esc(m.texto)} ${chip(m.fuente,m.fecha_dato?'dato del '+m.fecha_dato.slice(8)+'/'+m.fecha_dato.slice(5,7):'')}</span></li>`).join('')}</ul>`:''}
  ${z.dias.length?`<p class="et" style="margin-top:10px">Próximos días</p><ol class="dias">${z.dias.map(d=>`<li class="d-${d.nivel}" title="${esc(d.texto)}"><span>${fDia(d.fecha)}</span><b>${NIVC[d.nivel]}</b></li>`).join('')}</ol>`:''}</article>`).join('')}
const leyC=()=>`<div class="leyenda">${['normal','atencion','alerta','sin_datos'].map(n=>pC(n)).join('')}</div>`;
function fCondMapa(el){const niv={};condZonas().forEach(z=>niv[z.id_zona]=z.nivel);el.innerHTML=svgMapa({zonas:'estado',niv,etq:1,label:'Condición de hoy por zona'})+leyC()}

/* ---------- escenarios: la misma regla con distinta entrada ---------- */
function climaArchivo(t){const r={};for(const [id,z] of Object.entries(D.zonas)){if(!z.est)continue;const s=D.ll.S[z.est],sum=(a,b)=>{let x=0;for(let k=Math.max(0,a);k<=b;k++)x+=s[k];return x};
  r[id]={lluvia_1h:s[t],lluvia_24h:sum(t-23,t),lluvia_72h_pasada:t>=24?sum(t-95,t-24):0,suelo:null,tmax:null,hr_min:null,viento:null,dias_secos:0,mes_seco:null}}return r}
/* Mismas ventanas que SerieApi::clima del motor (crates/clima/src/escenario.rs). */
function climaSerie(t){const S=D.cond.serie,P=D.cond.P,h=S.horas[t],d=S.dias.findIndex(x=>h.startsWith(x)),r={};
  for(const [id,z] of Object.entries(S.zonas)){const sum=(a,b)=>{let x=0;for(let k=Math.max(0,a);k<=Math.min(b,z.lluvia.length-1);k++)x+=z.lluvia[k]||0;return x},dia=v=>d>=0&&v[d]!=null?v[d]:null;
    let sec=0;if(d>=0)for(let k=d;k>=0&&z.lluvia_dia[k]!=null&&z.lluvia_dia[k]<P.incendio_lluvia_dia_seco;k--)sec++;
    r[id]={lluvia_1h:z.lluvia[t]||0,lluvia_24h:sum(t-23,t),lluvia_72h_pasada:t>=24?sum(t-95,t-24):0,suelo:z.suelo[t]??null,tmax:dia(z.tmax),hr_min:dia(z.hr_min),viento:dia(z.viento),dias_secos:sec,mes_seco:ST.fon.nasa_power?S.mes_seco:null}}return r}
const horaSerie=()=>tlDatos().i0+ST.pos[ST.ent];
function climaManual(){const m=ST.man,n=v=>v===''||v==null?null:+v,c={lluvia_1h:+m.l1||0,lluvia_24h:+m.l24||0,lluvia_72h_pasada:+m.l72||0,suelo:m.suelo===''?null:m.suelo/100,tmax:n(m.tmax),hr_min:n(m.hr),viento:n(m.viento),dias_secos:+m.secos||0,mes_seco:m.mes?true:null};
  const r={};for(const id of Object.keys(D.zonas))if(!m.zona||m.zona===id)r[id]=c;return r}
const climaActual=()=>ST.ent==='est'?climaArchivo(ST.pos.est):ST.ent==='manual'?climaManual():ST.ent==='pron'&&!ST.fon.open_meteo?{}:climaSerie(horaSerie());
function regLadera(p24,pas,su){const P=D.cond.P,sat=su!=null&&su>=P.ladera_suelo_saturado,alS=sat&&pas>=P.ladera_lluvia_72h_con_suelo_saturado,porS=sat&&Math.max(pas,p24)>=P.ladera_lluvia_con_suelo_saturado_atencion;
  if(p24>=P.ladera_lluvia_24h_alerta||alS)return 'alerta';if(p24>=P.ladera_lluvia_24h_atencion||pas>=P.ladera_lluvia_72h_pasada_atencion||porS)return 'atencion';return 'normal'}
function simular(clima){const P=D.cond.P,f0=x=>x==null?'sin dato':Math.round(x);
  return Object.entries(clima).map(([id,c])=>{const z=D.zonas[id];let nivel,etq,motivo;
    if(z.tipo==='inundacion'){nivel=c.lluvia_1h>=z.umbral?'alerta':c.lluvia_1h>=P.inundacion_atencion_fraccion*z.umbral?'atencion':'normal';motivo=`Lluvia de ${f0(c.lluvia_1h)} mm en una hora; esta zona se desborda desde ${z.umbral} mm/h`}
    else if(z.tipo==='deslizamiento'){nivel=regLadera(c.lluvia_24h,c.lluvia_72h_pasada,c.suelo);motivo=`${f0(c.lluvia_24h)} mm en 24 h y ${f0(c.lluvia_72h_pasada)} mm en los 3 días anteriores${c.suelo!=null?`, suelo al ${Math.round(c.suelo*100)} %`:''}; la ladera se alerta desde ${P.ladera_lluvia_24h_alerta} mm en 24 h`}
    else if(c.tmax==null&&c.hr_min==null&&c.viento==null){nivel='sin_datos';motivo='La entrada no trae temperatura, humedad ni viento.'}
    else{const cs=[[c.tmax!=null&&c.tmax>=P.incendio_tmax,`temperatura ${f0(c.tmax)} °C`],[c.hr_min!=null&&c.hr_min<=P.incendio_hr_min,`humedad del aire ${f0(c.hr_min)} %`],[c.viento!=null&&c.viento>=P.incendio_viento,`viento ${f0(c.viento)} km/h`],[c.dias_secos>=P.incendio_dias_secos,`${c.dias_secos} días sin lluvia`],[c.mes_seco===true,'mes más seco de lo normal']],ok=cs.filter(x=>x[0]),pts=ok.length;
      [nivel,etq]=pts<=1?['normal','Bajo']:pts===2?['atencion','Moderado']:pts===3?['alerta','Alto']:['alerta','Muy alto'];motivo=`Se cumplen ${pts} de 5 condiciones de incendio${pts?': '+ok.map(x=>x[1]).join(', '):''}`}
    return {id,z,nivel,etq:etq||NIVC[nivel],motivo,msj:nivel==='alerta'?z.acep:0,gen:nivel==='alerta'||nivel==='atencion'}}).sort((a,b)=>RANK[b.nivel]-RANK[a.nivel]||b.z.per-a.z.per)}
const PRESETS={aguacero:['Aguacero fuerte',{zona:'',l1:40,l24:60,l72:0,suelo:'',tmax:'',hr:'',viento:'',secos:0,mes:false}],
  temporal:['Temporal de 3 días',{zona:'',l1:15,l24:60,l72:50,suelo:42,tmax:'',hr:'',viento:'',secos:0,mes:false}],
  calor:['Ola de calor seca',{zona:'',l1:0,l24:0,l72:0,suelo:'',tmax:35,hr:40,viento:25,secos:15,mes:true}]};
function fEscEntrada(el){const e=ST.ent,api=ST.fon.open_meteo,S=D.cond.serie,fs=x=>fh(S.horas[x]);
  el.innerHTML=`<h2 class="h">1. ¿De dónde sale el clima?</h2><div class="seg" role="radiogroup" aria-label="Entrada del escenario">${[['est','Estaciones propias',`Lluvia de septiembre 2026 · ${D.est.length} estaciones cargadas en Cargar datos`],['hist','Historial guardado',`Open-Meteo guardado por hora · ${fs(0)} a ${fs(S.ahora)}`],['pron','Pronóstico 72 h',api?'Open-Meteo hora a hora desde ahora'+(ST.fon.nasa_power?' · NASA POWER para el mes seco':''):'Open-Meteo está apagada'],['manual','Lo escribo yo','«¿Y si caen 60 mm?»']].map(([k,t,d])=>`<button role="radio" aria-checked="${e===k}" data-ent="${k}"${k==='pron'&&!api?' disabled':''}><b>${t}</b><small>${d}</small></button>`).join('')}</div>
  <h2 class="h" style="margin-top:14px">2. ${e==='manual'?'Escribe el escenario':'Elige la hora (o pulsa reproducir)'}</h2><div id="esc-ctrl"></div>`;
  const c=$('#esc-ctrl');
  const nasa=ST.fon.nasa_power?chip('nasa_power','consultado '+fecha(FU.nasa_power.ultima_consulta)):'<span class="et">NASA POWER apagada: no se compara con la lluvia normal del mes.</span>';
  if(e==='est'){fTimeline(c);c.insertAdjacentHTML('beforeend',`<p style="margin-top:6px">${chip('sample','estaciones cargadas en Cargar datos · septiembre 2026')}</p>`)}
  else if(e==='hist'){fTimeline(c);c.insertAdjacentHTML('beforeend',`<p style="margin-top:6px">Lo que la app ya consultó y guardó, hora a hora: lluvia, humedad del suelo, temperatura, humedad del aire y viento.</p><p style="margin-top:6px">${chip('open_meteo','guardado hasta '+fs(S.ahora))} ${nasa}</p>`)}
  else if(e==='pron'){fTimeline(c);c.insertAdjacentHTML('beforeend',`<p style="margin-top:6px">Pronóstico de las próximas 72 horas: en cada hora, qué zonas pasarían a Atención o Alerta.</p><p style="margin-top:6px">${chip('open_meteo','consultado '+fecha(FU.open_meteo.ultima_consulta))} ${nasa}</p>`)}
  else{const m=ST.man,inp=(k,t,u,ph)=>`<label>${t}<span class="in"><input type="number" inputmode="decimal" min="0" data-man="${k}" value="${m[k]}" placeholder="${ph||''}"><small>${u}</small></span></label>`;
    c.innerHTML=`<p class="pre"><span class="et">Ejemplos:</span> ${Object.entries(PRESETS).map(([k,[t]])=>`<button class="chip" data-pre="${k}">${t}</button>`).join('')}</p>
    <div class="man"><label class="ancho">Zona<select data-man="zona">${opt('','Todas las zonas',m.zona)}${D.fil.z.map(x=>opt(x,x+' · '+D.zonas[x].nom,m.zona)).join('')}</select></label>
    <fieldset><legend>Lluvia</legend>${inp('l1','En la hora más fuerte','mm')}${inp('l24','En 24 horas','mm')}${inp('l72','En los 3 días anteriores','mm')}${inp('suelo','Humedad del suelo','%','opcional')}</fieldset>
    <fieldset><legend>Calor y sequía</legend>${inp('tmax','Temperatura máxima','°C','opcional')}${inp('hr','Humedad del aire mínima','%','opcional')}${inp('viento','Viento máximo','km/h','opcional')}${inp('secos','Días sin lluvia','días')}<label class="chk"><input type="checkbox" data-man="mes"${m.mes?' checked':''}> Mes más seco de lo normal</label></fieldset></div>`}}
function fEsc(){const r=simular(climaActual()),al=r.filter(x=>x.nivel==='alerta'),at=r.filter(x=>x.nivel==='atencion');
  const res=$('#esc-resumen');if(res){const S=D.cond.serie,t=ST.ent==='est'?'Estaciones propias · '+fh(D.ll.H[ST.pos.est]):ST.ent==='hist'?'Historial guardado · '+fh(S.horas[horaSerie()]):ST.ent==='pron'?'Pronóstico 72 h · '+fh(S.horas[horaSerie()])+(ST.pos.pron?` · dentro de ${ST.pos.pron} h`:' · ahora'):'Escenario escrito a mano';
    res.innerHTML=`<h2 class="h">3. ¿Qué pasaría?</h2><p class="et">${esc(t)}</p><div class="res-g r4"><div><p class="et">Zonas en alerta</p><p class="g num">${al.length}</p></div><div><p class="et">En atención</p><p class="g num">${at.length}</p></div><div><p class="et">Personas en zonas en alerta</p><p class="g num">${fmt(al.reduce((s,x)=>s+x.z.per,0))}</p></div><div><p class="et">Hogares que reciben mensaje</p><p class="g num">${fmt(al.reduce((s,x)=>s+x.msj,0))}</p></div></div><p class="et">En alerta se escribe a cada hogar que aceptó notificaciones (Ley 1581). En atención sale solo la alerta general de la zona.</p>${ST.ent==='pron'&&ST.fon.open_meteo?cuando():''}`}
  const tb=$('#esc-tabla');if(tb)tb.innerHTML=r.length?`<table class="tb"><thead><tr><th>Zona</th><th>Nivel</th><th>Por qué</th><th>Personas</th><th>Mensajes</th></tr></thead><tbody>${r.map(x=>`<tr data-zona="${x.id}"${ST.zona===x.id?' aria-selected="true"':''}><td class="nw"><b>${x.id}</b><br><span class="et">${TIPO[x.z.tipo]}</span></td><td>${pC(x.nivel,x.etq)}</td><td class="regla">${esc(x.motivo)}</td><td class="num">${x.z.per}</td><td>${x.nivel==='alerta'?`<span class="canal">Correo</span><span class="canal">SMS</span><br><span class="num et">${x.msj} hogares</span>`:x.gen?'<span class="et">Alerta general</span>':'—'}</td></tr>`).join('')}</tbody></table>`:'<p class="vacio">No hay datos para esta entrada. Revisa las fuentes encendidas.</p>';
  const m=$('#esc-mapa');if(m){setTimeout(ponerZoom);const niv={};r.forEach(x=>niv[x.id]=x.nivel);m.innerHTML=svgMapa({zonas:'estado',niv,etq:1,est:ST.ent==='est',label:'Resultado del escenario por zona'})+leyC()}
  const k=ST.pos[ST.ent],c=$('#cur');if(c){c.setAttribute('x1',k);c.setAttribute('x2',k)}const ti=$('#t');if(ti&&+ti.value!==k)ti.value=k}
/* Pronóstico: primera hora de las próximas 72 en que cada zona pasa a Atención o Alerta. */
function cuando(){const T=tlDatos(),pri={};for(let k=0;k<T.n;k++)for(const x of simular(climaSerie(T.i0+k)))if(x.gen&&!(pri[x.id]&&RANK[pri[x.id].nivel]>=RANK[x.nivel]))pri[x.id]={nivel:x.nivel,etq:x.etq,k};
  const l=Object.entries(pri).sort((a,b)=>a[1].k-b[1].k);
  return `<p class="et" style="margin-top:8px">${l.length?'Próximas 72 h: '+l.map(([id,v])=>`<b>${id}</b> ${pC(v.nivel,v.etq)} ${fh(T.H[v.k])}`).join(' · '):'Próximas 72 h: ninguna zona pasa a Atención ni a Alerta.'}</p>`}

/* ---------- presupuesto: el plan según lo que se pueda invertir ---------- */
let FIN=new Set(D.plan.map(r=>r.z)),GASTO=D.meta.costo;
function recalcular(){FIN=new Set();GASTO=0;for(const r of D.plan)if(GASTO+r.costo<=ST.pres+1e-6){FIN.add(r.z);GASTO+=r.costo}}
const nivelPlan=i=>FIN.has(i.z)?i.np:i.n;
function metaPres(){const t={crit:0,pcrit:0,m5:0,ma:0,di:0};for(const i of D.inm)if(nivelPlan(i)==='critico'){t.crit++;t.pcrit+=i.pe;t.m5+=i.m5;t.ma+=i.ma;t.di+=i.di}return t}
function fPresupuesto(el){const T=D.meta.costo,paso=500;el.innerHTML=`<div class="pres"><div><h2 class="h">¿Cuánto se puede invertir?</h2><p class="et">Mueve la barra: el mapa pasa a <b>«Con el plan»</b> y muestra en verde las zonas que se intervienen con ese dinero (en el orden de intervención) y con borde verde las viviendas que bajan de nivel. Arrastra ⇆ para compararlo con hoy. Costos de <button class="origen" data-fuente="sample"><span aria-hidden="true">ⓘ</span> Datos del reto</button></p></div>
  <div class="pres-c"><input type="range" id="pres" min="0" max="${Math.ceil(T/paso)*paso}" step="${paso}" value="${ST.pres}" aria-label="Presupuesto en millones de pesos"><p class="pre">${[[5000,'$5 mil M'],[50000,'$50 mil M'],[T,'Todo el plan']].map(([v,t])=>`<button class="chip" data-pres="${v}" aria-pressed="${Math.abs(ST.pres-v)<1}">${t}</button>`).join('')}</p></div><p class="pres-r num" id="pres-r"></p></div><div class="pres-x" id="pres-x"></div>`;fPresR()}
function efectoPres(){const e={zonas:D.plan.filter(r=>FIN.has(r.z)).map(r=>r.z),bajan:0,crit:0,per:0,m5:0,ma:0,di:0};
  for(const i of D.inm){const n=nivelPlan(i);if(RN[n]>RN[i.n])e.bajan++;if(i.n==='critico'&&n!=='critico'){e.crit++;e.per+=i.pe;e.m5+=i.m5;e.ma+=i.ma;e.di+=i.di}}return e}
function fPresR(){const r=$('#pres-r'),x=$('#pres-x');if(x){const e=efectoPres();x.innerHTML=e.zonas.length?`<p><b>Qué se logra:</b> <b class="num">${e.bajan}</b> viviendas bajan de nivel y <b class="num">${e.crit}</b> dejan de ser críticas: <b class="num">${fmt(e.per)}</b> personas salen del riesgo crítico, entre ellas <b class="num">${e.m5}</b> menores de 5, <b class="num">${e.ma}</b> adultos mayores y <b class="num">${e.di}</b> con discapacidad.</p><p class="et">Zonas que se intervienen: ${e.zonas.map(z=>`<span class="chip-id">${z}</span>`).join(' ')}${ST.pres-GASTO>1?` · sobran ${cop(ST.pres-GASTO)} (no alcanzan para la siguiente zona)`:''}</p>`:'<p><b>Con este dinero no alcanza para ninguna zona completa.</b> <span class="et">La más barata cuesta '+cop(Math.min(...D.plan.map(r=>r.costo)))+'.</span></p>'}
  if(r)r.innerHTML=`Con <b>${cop(ST.pres)}</b> se atienden <b>${FIN.size} de ${D.plan.length}</b> zonas<br><span class="et">Se gastan ${cop(GASTO)}</span>`}

/* ---------- zoom y desplazamiento en los mapas ---------- */
const VB0=D.vb.split(' ').map(Number);ST.vb=VB0.slice();
function aplicarVista(){const z=VB0[2]/ST.vb[2];$$('.mapa-svg').forEach(s=>{s.setAttribute('viewBox',ST.vb.join(' '));s.style.setProperty('--z',z)})}
function zoomEn(f,px,py){const [x,y,w,h]=ST.vb,nw=Math.min(VB0[2],Math.max(VB0[2]/10,w*f)),k=nw/w;
  ST.vb=nw>=VB0[2]?VB0.slice():[px-(px-x)*k,py-(py-y)*k,nw,h*k];aplicarVista()}
function aSvg(svg,cx,cy){const p=svg.createSVGPoint();p.x=cx;p.y=cy;return p.matrixTransform(svg.getScreenCTM().inverse())}
const zoomCtl=()=>'<div class="zoom" role="group" aria-label="Acercar o alejar el mapa"><button data-zoom="in" aria-label="Acercar" title="Acercar">+</button><button data-zoom="out" aria-label="Alejar" title="Alejar">−</button><button data-zoom="todo" aria-label="Ver todo el territorio" title="Ver todo">⟲</button></div>';
function ponerZoom(){$$('.mapa-svg').forEach(s=>{const c=s.closest('.cort,.mapa,.fondo');if(c&&!c.querySelector(':scope > .zoom'))c.insertAdjacentHTML('beforeend',zoomCtl())})}
document.addEventListener('wheel',e=>{const s=e.target.closest('.mapa-svg');if(!s)return;e.preventDefault();const p=aSvg(s,e.clientX,e.clientY);zoomEn(e.deltaY>0?1.25:0.8,p.x,p.y)},{passive:false});
let PAN=null;
document.addEventListener('pointerdown',e=>{const s=e.target.closest('.mapa-svg');if(!s||e.pointerType==='touch'||e.button!==0)return;PAN={s,x:e.clientX,y:e.clientY,vb:ST.vb.slice(),m:s.getScreenCTM().inverse(),mov:false}});
document.addEventListener('pointermove',e=>{if(!PAN)return;const dx=e.clientX-PAN.x,dy=e.clientY-PAN.y;if(!PAN.mov&&Math.hypot(dx,dy)<5)return;
  PAN.mov=true;PAN.s.classList.add('moviendo');ST.vb=[PAN.vb[0]-dx*PAN.m.a,PAN.vb[1]-dy*PAN.m.d,PAN.vb[2],PAN.vb[3]];aplicarVista()});
document.addEventListener('pointerup',()=>{if(PAN&&PAN.mov){PAN.s.classList.remove('moviendo');ST.arrastro=true;setTimeout(()=>{ST.arrastro=false},0)}PAN=null});

/* ---------- cargar datos: subir, revisar y publicar sin reiniciar ---------- */
const ESPERADOS=[['inmuebles.csv','Viviendas: ubicación, amenaza, construcción y personas',true,915,'filas'],['hogares.csv','Hogares de cada vivienda (datos protegidos)',true,1220,'filas'],
  ['zonas_amenaza.geojson','Zonas de amenaza y cauces',true,35,'elementos'],['eventos_historicos.csv','Emergencias pasadas',false,140,'filas'],
  ['costos_referencia.csv','Costos de las medidas',false,8,'filas'],['estaciones_lluvia.csv','Estaciones de lluvia',false,4,'filas'],['lluvia_horaria_sep2026.csv','Lluvia hora a hora',false,2880,'filas']];
Object.assign(ST,{carga:{paso:1,arch:{},propios:false,vers:[{v:1,fecha:'2026-12-09T15:00:00',nota:'Datos del reto (organizador)',inm:D.inm.length,crit:D.meta.antes.crit,activa:true}]}});
const tipoDe=n=>{n=n.toLowerCase();return ESPERADOS.find(([e])=>n===e)?.[0]||ESPERADOS.find(([e])=>n.includes(e.split(/[_.]/)[0]))?.[0]};
function leerArchivos(files){const C=ST.carga;let pend=files.length;for(const f of files){const t=tipoDe(f.name);if(!t){if(--pend===0)fill();continue}
  const r=new FileReader();r.onload=()=>{let n;try{n=t.endsWith('.geojson')?JSON.parse(r.result).features.length:r.result.trim().split(/\r?\n/).length-1}catch{n=null}
    C.arch[t]={nombre:f.name,n,ok:n!=null};C.propios=true;if(--pend===0)fill()};r.readAsText(f)}}
const pasos=p=>`<ol class="pasos">${['Subir archivos','Revisar la limpieza','Publicar'].map((t,k)=>`<li class="${k+1===p?'act':k+1<p?'hecho':''}"><span>${k+1<p?'✓':k+1}</span>${t}</li>`).join('')}</ol>`;
function tablaVersiones(){return `<h2 class="h" style="margin-top:18px">Versiones publicadas</h2><table class="tb"><thead><tr><th>Versión</th><th>Publicada</th><th>Origen</th><th>Viviendas</th><th>Críticos</th><th></th></tr></thead><tbody>${ST.carga.vers.slice().reverse().map(x=>`<tr><td><b>v${x.v}</b></td><td>${fecha(x.fecha)}</td><td>${esc(x.nota)}</td><td class="num">${x.inm}</td><td class="num">${x.crit}</td><td>${x.activa?'<span class="pastilla med-comunicar">En uso</span>':`<button class="btn" data-ver="${x.v}">Volver a esta versión</button>`}</td></tr>`).join('')}</tbody></table>`}
function fCargar(el){const C=ST.carga,obl=ESPERADOS.filter(e=>e[2]),listos=obl.every(e=>C.arch[e[0]]?.ok);
  let h=`<h1>Cargar datos</h1><p class="et" style="max-width:76ch">Sube archivos nuevos (por ejemplo, después de un censo o de visitas de campo). La app los limpia, te muestra qué corrigió y qué cambia, y solo cuando publicas pasan a usarse en el mapa, el plan y los indicadores. <b>No hay que reiniciar el servidor</b> y siempre puedes volver a la versión anterior.</p>${pasos(C.paso)}`;
  if(C.paso===1){h+=`<div class="drop" data-drop><p><b>Arrastra aquí los archivos</b> o <label class="btn prim">elígelos<input type="file" multiple accept=".csv,.geojson,.json" data-archivos hidden></label></p><p class="et">CSV con coma y UTF-8, y GeoJSON en WGS84, con las mismas columnas que los archivos del reto. Los opcionales que no subas se mantienen de la versión actual.</p></div>
    <table class="tb"><thead><tr><th>Archivo</th><th>Qué contiene</th><th></th><th>Estado</th></tr></thead><tbody>${ESPERADOS.map(([n,d,o])=>{const a=C.arch[n];return `<tr><td class="nw"><b>${n}</b></td><td>${d}</td><td>${o?'<span class="pastilla niv-alto">Obligatorio</span>':'<span class="pastilla marca-q">Opcional</span>'}</td><td>${a?(a.ok?`<span class="pastilla med-comunicar">Recibido</span> <span class="et num">${esc(a.nombre)} · ${fmt(a.n)}</span>`:`<span class="pastilla niv-critico">No se pudo leer</span>`):o?'<span class="et">Falta</span>':'<span class="et">Se mantiene el actual</span>'}</td></tr>`}).join('')}</tbody></table>
    <p class="acciones"><button class="btn" data-acc="sample">Probar con los archivos del reto</button><button class="btn prim" data-acc="revisar"${listos?'':' disabled'}>Revisar →</button>${listos?'':'<span class="et">Faltan archivos obligatorios</span>'}</p>`+tablaVersiones()}
  else if(C.paso===2){const c=D.cal,t=c.tot,v=C.vers.find(x=>x.activa);
    h+=`${C.propios?'<p class="aviso">Vista de diseño: el lienzo muestra la limpieza de los archivos del reto. En la app, el motor procesa los archivos que subiste.</p>':''}
    <div class="rev"><section class="card"><h2 class="h">Lo que corrigió la limpieza</h2><p class="num" style="margin-bottom:8px"><b>${c.leidas}</b> filas leídas → <b>${t.inmuebles}</b> viviendas limpias · ${fmt(t.hogares)} hogares · ${fmt(t.personas)} personas</p>
      <ul class="corr">${c.reglas.filter(r=>r.conteo).map(r=>`<li><span class="num g2">${r.conteo}</span><span><b>${esc(r.titulo)}</b><br><span class="et">${esc(r.accion)}</span></span></li>`).join('')}</ul><p style="margin-top:8px"><a href="#calidad" class="limpiar">Ver el detalle con cada vivienda</a></p></section>
    <section class="card"><h2 class="h">Qué cambia frente a la versión en uso (v${v.v})</h2><table class="tb"><thead><tr><th></th><th>En uso</th><th>Nueva</th></tr></thead><tbody>
      <tr><td>Viviendas</td><td class="num">${v.inm}</td><td class="num"><b>${t.inmuebles}</b></td></tr><tr><td>Viviendas críticas</td><td class="num">${v.crit}</td><td class="num"><b>${D.meta.antes.crit}</b></td></tr>
      <tr><td>Personas</td><td class="num">${fmt(t.personas)}</td><td class="num"><b>${fmt(t.personas)}</b></td></tr><tr><td>Zonas de amenaza</td><td class="num">${D.plan.length}</td><td class="num"><b>${D.plan.length}</b></td></tr></tbody></table>
      <p class="ok-pub">✓ Sin errores que impidan publicar</p><p class="et">Impiden publicar: un archivo obligatorio que falta, columnas que no coinciden o viviendas fuera del territorio que no se pueden corregir.</p></section></div>
    <p class="acciones"><button class="btn" data-acc="volver">← Volver</button><button class="btn prim" data-acc="publicar">Publicar como versión ${C.vers.length+1}</button></p>`}
  else{const v=C.vers.find(x=>x.activa);h+=`<div class="publicado"><p class="g2">✓</p><div><h2>Versión ${v.v} publicada</h2><p>El mapa, el plan, los indicadores y Calidad de datos ya usan estos datos. No hizo falta reiniciar el servidor.</p></div></div>
    <p class="acciones"><a class="btn prim" href="#mapa">Ver el mapa</a><button class="btn" data-acc="nueva">Cargar otros archivos</button></p>`+tablaVersiones()}
  el.innerHTML=h}

/* ---------- calendario de lluvias (NASA POWER): cuándo hacer las obras ---------- */
const COLT={seca:'var(--color-medida-comunicar)',transicion:'#CBD5E1',lluvias:'var(--color-cauce)'};
const ventana=()=>D.cond.temp.filter(m=>m.tipo==='seca').map(m=>m.nombre);
function fCalendario(el){if(!ST.fon.nasa_power){el.innerHTML='<h2 class="h">Calendario de lluvias</h2><p class="vacio">No disponible: NASA POWER está apagada. <a href="#fuentes" class="limpiar">Encender</a></p>';return}
  const T=D.cond.temp,mx=Math.max(...T.map(m=>m.mm_dia)),hoy=new Date(D.cond.gen).getMonth(),pico=T.reduce((a,b)=>b.mm_dia>a.mm_dia?b:a),v=ventana(),ini=T.find(m=>m.tipo==='lluvias');
  el.innerHTML=`<div class="cal-c"><div><h2 class="h">Calendario de lluvias: ¿cuándo hacer las obras?</h2><p>Ventana para obras: <b>${v[0]}–${v[v.length-1]}</b> (temporada seca). Las canalizaciones y los muros deben terminar antes de <b>${ini.nombre}</b>, cuando empiezan las lluvias. El mes más lluvioso es <b>${pico.nombre}</b> (${pico.mm_dia.toLocaleString('es-CO')} mm por día).</p>
  <p style="margin-top:8px">${chip('nasa_power','lluvia normal de cada mes desde 1981')}</p></div>
  <div><ol class="meses">${T.map((m,k)=>`<li title="${m.nombre}: ${m.mm_dia} mm por día · ${m.tipo==='seca'?'seca':m.tipo==='lluvias'?'lluvias':'transición'}"${k===hoy?' class="hoy"':''}><span class="bar" style="height:${Math.max(3,m.mm_dia/mx*84).toFixed(0)}px;background:${COLT[m.tipo]}"></span><b>${m.nombre}</b></li>`).join('')}</ol>
  <p class="ley-m"><span><i style="background:${COLT.seca}"></i>Seca: ventana para obras</span><span><i style="background:${COLT.transicion}"></i>Transición</span><span><i style="background:${COLT.lluvias}"></i>Lluvias</span><span class="et">▲ mes actual</span></p></div></div>`}
const FILL=[['#kpis',fKpis],['#metas',fMetas],['#filtros',fFiltros],['#lista',fLista],['#mapa',fMapa],['#detalle',fDetalle],['#cortina',fCortina],['#tabla-plan',fTablaPlan],['#zona-det',fZonaDet],['#calidad',fCalidad],['#pub-mapa',fPubMapa],['#pub-tabla',fPubTabla],['#vis',fVis],['#familia',fFamilia],['#fuentes',fFuentes],['#cond-cab',fCondCab],['#cond-lista',fCondLista],['#cond-mapa',fCondMapa],['#esc-entrada',fEscEntrada],['#presupuesto',fPresupuesto],['#cargar',fCargar],['#calendario',fCalendario]];
function fill(){for(const [s,f] of FILL){const e=$(s);if(e)f(e)}if($('#esc-resumen')||$('#esc-mapa'))fEsc();ponerZoom()}
function fNav(){const rol=ROL_DE[ST.tab],R=ROLES[rol],g=GRUPO_DE[ST.tab],uno=R.grupos.length===1;ULTIMA[g.nom]=ST.tab;
  const enlace=([k,t],ico)=>`<a href="#${k}"${ST.tab===k?' aria-current="page"':''}>${ico?(ICO[ico]||''):''}<span>${t}</span></a>`;
  $$('[data-nav]').forEach(n=>n.innerHTML=uno?g.tabs.map(x=>enlace(x,'')).join(''):R.grupos.map(x=>`<a href="#${ULTIMA[x.nom]||x.tabs[0][0]}"${x===g?' aria-current="page"':''}>${ICO[x.ico]||''}<span>${x.nom}</span></a>`).join(''));
  $$('[data-sub]').forEach(n=>{n.hidden=uno;n.innerHTML=uno?'':g.tabs.map(x=>enlace(x,'')).join('')});
  $$('[data-rolsel]').forEach(n=>n.innerHTML=`<div class="rolsel"><button class="rol-btn" data-rolmenu aria-haspopup="menu" aria-expanded="false"><span class="et">Ver como</span> <b>${R.nom}</b> <span aria-hidden="true">▾</span></button>
    <div class="rol-menu" role="menu" hidden>${Object.entries(ROLES).map(([r,o])=>`<button role="menuitemradio" aria-checked="${r===rol}" data-rol="${r}"><b>${o.nom}</b><small>${o.desc}</small></button>`).join('')}</div></div>`)}
function render(){if(ST.timer){clearInterval(ST.timer);ST.timer=null}const v=$('#vista');v.innerHTML=L[ST.tab];v.dataset.tab=ST.tab;fNav();const tl=$('#timeline');if(tl)fTimeline(tl);fill()}
function ruta(){const h=location.hash.slice(1);ST.tab=L[h]?h:'mapa';render()}
addEventListener('hashchange',ruta);
document.addEventListener('click',e=>{const a=$('.a-mapa');if(!a)return;const b=e.target.closest('[data-cajon]');
  const poner=p=>{a.dataset.panel=p;a.querySelectorAll('[data-cajon]').forEach(x=>x.setAttribute('aria-pressed',String(x.dataset.cajon===p)))};
  if(b){poner(a.dataset.panel===b.dataset.cajon?'':b.dataset.cajon);return}
  if(matchMedia('(max-width:1199px)').matches&&e.target.closest('#lista')&&!e.target.closest('select,input'))setTimeout(()=>poner('detalle'),0)});
document.addEventListener('click',e=>{const t=e.target;
  if(ST.arrastro){ST.arrastro=false;return}
  const zb=t.closest('[data-zoom]');if(zb){const [x,y,w,h]=ST.vb,k=zb.dataset.zoom;if(k==='todo'){ST.vb=VB0.slice();aplicarVista()}else zoomEn(k==='in'?0.67:1.5,x+w/2,y+h/2);return}
  const sw=t.closest('[data-sw]');if(sw){const k=sw.dataset.sw;ST.fon[k]=!ST.fon[k];if(!ST.fon.open_meteo&&ST.ent==='pron')ST.ent='est';fill();const n=$(`[data-sw="${k}"]`);if(n)n.focus();return}
  const fu=t.closest('[data-fuente]');if(fu){origen(fu.dataset.fuente);return}
  const en=t.closest('[data-ent]');if(en){if(ST.timer){clearInterval(ST.timer);ST.timer=null}ST.ent=en.dataset.ent;fill();return}
  const pr=t.closest('[data-pre]');if(pr){ST.man={...PRESETS[pr.dataset.pre][1]};fill();return}
  const cp=t.closest('[data-capa]');if(cp){ST.capa=cp.dataset.capa;fill();return}
  const ps=t.closest('[data-pres]');if(ps){ST.pres=+ps.dataset.pres;ST.cort=0;recalcular();fill();return}
  const ir=t.closest('[data-ir]');if(ir){ST.sel=+ir.dataset.ir;ST.f={t:'',l:'',b:'',z:''};location.hash='mapa';return}
  const rm=t.closest('[data-rolmenu]');if(rm){const m=rm.nextElementSibling,ab=m.hidden;m.hidden=!ab;rm.setAttribute('aria-expanded',ab);if(ab)m.querySelector('[aria-checked=true]').focus();return}
  if(!t.closest('.rol-menu'))$$('.rol-menu').forEach(m=>{m.hidden=true;m.previousElementSibling.setAttribute('aria-expanded','false')});
  const ro=t.closest('[data-rol]');if(ro){location.hash=ROLES[ro.dataset.rol].tabs[0][0];return}
  const vr=t.closest('[data-ver]');if(vr){ST.carga.vers.forEach(x=>x.activa=x.v===+vr.dataset.ver);fill();return}
  const vk=t.closest('[data-vk]');if(vk){ST.vsel=ST.sel=+vk.dataset.vk;fill();return}
  const ac=t.closest('[data-acc]');if(ac){const a=ac.dataset.acc;
    if(a==='limpiar'){ST.f={t:'',l:'',b:'',z:''};fill()}
    else if(a==='sample'){for(const [n,,,c] of ESPERADOS)ST.carga.arch[n]={nombre:n,n:c,ok:true};ST.carga.propios=false;fill()}
    else if(a==='revisar'){ST.carga.paso=2;fill()}else if(a==='volver'){ST.carga.paso=1;fill()}
    else if(a==='publicar'){const C=ST.carga;C.vers.forEach(x=>x.activa=false);C.vers.push({v:C.vers.length+1,fecha:new Date().toISOString(),nota:C.propios?'Archivos subidos por Planeación':'Datos del reto (prueba de carga)',inm:D.cal.tot.inmuebles,crit:D.meta.antes.crit,activa:true});C.paso=3;C.arch={};fill()}
    else if(a==='nueva'){ST.carga.paso=1;fill()}
    else if(a==='ficha')ficha(ST.sel);else if(a==='guardar'){ST.hechas.add(ST.vsel);salirVisita()}
    else if(a==='visitar'){const i=D.inm[ST.vsel],w=VB0[2]/5,h=w*0.6;ST.vbAntes=ST.vb;ST.vb=[i.x-w/2,i.y-h/2,w,h];ST.vpaso='form';fill();$('#vista').scrollTop=0;$('#vp-tit').focus()}else if(a==='vis-volver')salirVisita()
    else if(a==='imprimir')print();else if(a==='cerrar')$('#ficha').hidden=true;
    else if(a==='play'){if(ST.timer){clearInterval(ST.timer);ST.timer=null;ac.textContent='▶';ac.setAttribute('aria-label','Reproducir');return}
      ac.textContent='❚❚';ac.setAttribute('aria-label','Pausar');const paso=matchMedia('(prefers-reduced-motion: reduce)').matches?6:1;
      const n=tlDatos().n;ST.timer=setInterval(()=>{ST.pos[ST.ent]=(ST.pos[ST.ent]+paso)%n;fEsc()},110)}return}
  if(t.id==='ficha'){t.hidden=true;return}
  const ii=t.closest('[data-i]');if(ii){ST.sel=+ii.dataset.i;if(ST.tab==='visitas')ST.vsel=ST.sel;fill();return}
  const zz=t.closest('[data-zona]');if(zz){ST.zona=zz.dataset.zona;if(ST.tab==='mapa'){ST.f.z=ST.zona}fill()}});
function moverCortina(c,v){ST.cort=Math.max(0,Math.min(100,v));c.querySelector('.plan').style.clipPath=`inset(0 0 0 ${ST.cort}%)`;
  const l=c.querySelector('.linea-c'),a=l.querySelector('.asa'),n=Math.round(ST.cort);l.style.left=ST.cort+'%';a.setAttribute('aria-valuenow',n);a.setAttribute('aria-valuetext',n+' % con el plan')}
document.addEventListener('pointerdown',e=>{const l=e.target.closest('.linea-c');if(!l)return;const c=l.closest('.cort');e.preventDefault();try{l.setPointerCapture(e.pointerId)}catch{}l.classList.add('arrastrando');
  const mv=ev=>{const r=c.getBoundingClientRect();moverCortina(c,(ev.clientX-r.left)/r.width*100)},fin=()=>{l.classList.remove('arrastrando');l.removeEventListener('pointermove',mv);l.removeEventListener('pointerup',fin);l.removeEventListener('pointercancel',fin)};
  l.addEventListener('pointermove',mv);l.addEventListener('pointerup',fin);l.addEventListener('pointercancel',fin)});
document.addEventListener('keydown',e=>{const a=e.target.closest&&e.target.closest('.asa');if(a){const k={ArrowLeft:-5,ArrowDown:-5,ArrowRight:5,ArrowUp:5,PageDown:-20,PageUp:20}[e.key],c=a.closest('.cort');
  if(k!=null){e.preventDefault();moverCortina(c,ST.cort+k)}else if(e.key==='Home'){e.preventDefault();moverCortina(c,0)}else if(e.key==='End'){e.preventDefault();moverCortina(c,100)}}});
document.addEventListener('dragover',e=>{const z=e.target.closest('[data-drop]');if(z){e.preventDefault();z.classList.add('encima')}});
document.addEventListener('dragleave',e=>{const z=e.target.closest('[data-drop]');if(z)z.classList.remove('encima')});
document.addEventListener('drop',e=>{const z=e.target.closest('[data-drop]');if(z){e.preventDefault();z.classList.remove('encima');leerArchivos([...e.dataTransfer.files])}});
document.addEventListener('keydown',e=>{if(e.key==='Escape')$$('.rol-menu').forEach(m=>m.hidden=true);if(e.key==='Escape'&&!$('#ficha').hidden)$('#ficha').hidden=true;else if(e.key==='Escape'&&ST.tab==='visitas'&&ST.vpaso==='form')salirVisita();if(e.key==='Enter'&&e.target.matches('tr[tabindex]'))e.target.click()});
document.addEventListener('change',e=>{if(e.target.matches('[data-archivos]'))leerArchivos([...e.target.files]);const s=e.target.closest('select[data-f]');if(s){ST.f[s.dataset.f]=s.value;fill()}const v=e.target.closest('select[data-vz]');if(v){ST.vz=v.value;if(!pendientes().includes(ST.vsel))ST.vsel=null;fill()}});
document.addEventListener('submit',e=>{if(e.target.matches('[data-fam]')){e.preventDefault();ST.fam.r=consultaFam();fill()}});
document.addEventListener('input',e=>{const t=e.target;if(t.id==='barrio'){ST.fam.barrio=t.value;ST.fam.abierto=true;ST.fam.activo=t.value.trim()?0:-1;famLista();$('#barrio-ayuda').innerHTML=famAyuda()}
  else if(t.id==='cod'){const p=t.selectionStart;t.value=t.value.toUpperCase();t.setSelectionRange(p,p);ST.fam.clave=t.value;famForm()}
  else if(t.tagName==='INPUT'&&t.dataset.dir){const c=t.dataset.dir,v=t.value,d=ST.fam.dir;
    if(c==='num'||c==='cruce'){if(/[a-z]{2,}.*\d|#/i.test(v)&&famRepartir(v))return;const m=v.match(/^(\d*)\s*(.*)$/),l=c==='num'?'letra':'letraCruce';famDir({...d,[c]:m[1],...(m[2]?{[l]:m[2].toUpperCase()}:{})},m[2]?l:null)}
    else famDir({...d,[c]:v})}});
document.addEventListener('change',e=>{if(e.target.matches('select[data-dir]'))famDir({...ST.fam.dir,via:e.target.value})});
document.addEventListener('paste',e=>{const t=e.target;if(t.tagName==='INPUT'&&t.dataset.dir){const c=e.clipboardData.getData('text');if(/[\s#-]/.test(c.trim())&&famRepartir(c))e.preventDefault()}});
document.addEventListener('focusin',e=>{if(e.target.id==='barrio'){ST.fam.abierto=true;famLista()}});
document.addEventListener('focusout',e=>{if(e.target.id==='barrio'){ST.fam.abierto=false;famLista()}});
document.addEventListener('mousedown',e=>{if(e.target.closest('.cbx-op'))e.preventDefault()});
document.addEventListener('click',e=>{const o=e.target.closest('.cbx-op');if(o)famBarrio(o.dataset.barrio);const z=e.target.closest('[data-zc]');if(z){ST.fam.r=consultaFam(z.dataset.zc);fill()}});
document.addEventListener('mouseover',e=>{const o=e.target.closest('.cbx-op');if(o){const k=+o.id.slice(10);if(k!==ST.fam.activo){ST.fam.activo=k;famLista()}}});
document.addEventListener('keydown',e=>{const t=e.target,f=ST.fam;
  if(t.id==='barrio'){const op=filtrarB(f.barrio),vis=f.abierto&&op.length>0;
    if(e.key==='ArrowDown'||e.key==='ArrowUp'){e.preventDefault();f.abierto=true;if(op.length)f.activo=(f.activo+(e.key==='ArrowDown'?1:-1)+op.length)%op.length;famLista()}
    else if(e.key==='Enter'&&vis&&f.activo>=0){e.preventDefault();famBarrio(op[f.activo].b)}else if(e.key==='Escape'&&vis){e.preventDefault();e.stopPropagation();f.abierto=false;famLista()}}
  else if(t.tagName==='INPUT'&&t.dataset.dir){const s={num:['#','cruce'],letra:['#','cruce'],cruce:['-','placa'],letraCruce:['-','placa']}[t.dataset.dir];if(s&&e.key===s[0]){e.preventDefault();$(`[data-dir="${s[1]}"]`).focus()}}},true);
document.addEventListener('input',e=>{const t=e.target;
  if(t.matches('[data-vq]')){ST.vq=t.value;fVisFilas($('#vis-filas'));fVisMapa($('#vis-mapa'));ponerZoom()}
  if(t.id==='t'){ST.pos[ST.ent]=+t.value;fEsc()}
  if(t.dataset.man!==undefined){ST.man[t.dataset.man]=t.type==='checkbox'?t.checked:t.value;fEsc()}
  if(t.id==='pres'){ST.pres=+t.value;recalcular();fPresR();marcarPlan();const co=$('.cort');if(co&&ST.cort>0)moverCortina(co,0);for(const [s,f] of [['#metas',fMetas],['#tabla-plan',fTablaPlan],['#zona-det',fZonaDet]]){const e=$(s);if(e)f(e)}$$('[data-pres]').forEach(b=>b.setAttribute('aria-pressed',Math.abs(ST.pres-b.dataset.pres)<1))}});
ruta();
"""

MARCA_SVG = '<svg width="26" height="26" viewBox="0 0 24 24" aria-hidden="true"><path class="esc" d="M12 2 4 5v6c0 5 3.4 9.4 8 11 4.6-1.6 8-6 8-11V5z"/><path class="chk" d="M8 12.5l2.6 2.6L16 9.8" stroke-width="2" fill="none"/></svg>'
ICONOS = r"""const ICO={
mapa:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 4 3 6v14l6-2 6 2 6-2V4l-6 2zM9 4v14M15 6v14"/></svg>',
plan:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6h11M9 12h11M9 18h11M4 6l1 1 2-2M4 12l1 1 2-2M4 18l1 1 2-2"/></svg>',
alertas:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M7 15a5 5 0 1 1 9.6-3H18a3 3 0 0 1 0 6H7a3 3 0 0 1 0-6M9 19l-1 2M13 19l-1 2M17 19l-1 2"/></svg>',
calidad:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2 4 5v6c0 5 3.4 9.4 8 11 4.6-1.6 8-6 8-11V5zM8.5 12l2.5 2.5L16 9.5"/></svg>',
condicion:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v2M5.6 5.6l1.4 1.4M3 12h2M16 9a4 4 0 0 0-7.5 2M8 20h9a4 4 0 0 0 0-8h-1a5 5 0 0 0-8.9 3"/></svg>',
escenarios:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0M14 4v4M8 10v4M16 16v4"/></svg>',
fuentes:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v6c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6"/></svg>',
publico:'<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M16 20v-2a4 4 0 0 0-8 0v2M12 12a3 3 0 1 0 0-6 3 3 0 0 0 0 6M21 20v-1.5a3 3 0 0 0-3-3M3 20v-1.5a3 3 0 0 1 3-3"/></svg>'};"""

CSS_ROL = """
.rol{display:inline-flex;border:1px solid var(--borde);border-radius:999px;padding:2px;background:var(--superficie)}
.rol button{border:0;background:none;border-radius:999px;padding:5px 12px;font-size:13px;font-weight:600;color:var(--texto-suave)}
.rol button[aria-pressed=true]{background:var(--texto);color:var(--superficie)}
.marca{display:flex;align-items:center;gap:10px;font-weight:700;font-size:16px;white-space:nowrap}
.marca .esc{fill:var(--texto)}.marca .chk{stroke:var(--superficie)}
"""

# ------------------------------------------------------------------ dirección 01: barra superior, densa, clara

L01 = {
    "mapa": '<div class="a-mapa" data-panel=""><div class="cajon-bar" role="toolbar" aria-label="Paneles"><button type="button" class="cajon-btn" data-cajon="lista" aria-pressed="false">☰ Lista y filtros</button><button type="button" class="cajon-btn" data-cajon="detalle" aria-pressed="false">Detalle del inmueble</button></div><aside class="col"><section id="kpis" class="kpis"></section><section class="card"><h2 class="h">Filtros</h2><div id="filtros" class="filtros"></div></section><section class="card lista"><h2 class="h">Priorización</h2><div id="lista" class="scroll"></div></section></aside><section class="card mapa" id="mapa"></section><aside class="card scroll" id="detalle" aria-live="polite"></aside></div>',
    "plan": '<div class="a-plan"><section class="card" id="presupuesto"></section><section id="metas" class="metas"></section><div class="a-plan-g"><section class="card" style="padding:0"><div id="cortina" class="h100"></div></section><aside class="card scroll" id="zona-det"></aside></div><section class="card" id="calendario"></section><section class="card"><h2 class="h">Orden de intervención · primero las zonas con más inmuebles críticos; en empate, más personas vulnerables</h2><div id="tabla-plan"></div></section></div>',
    "condicion": '<div class="a-cond"><section class="card" id="cond-cab"></section><div class="a-cond-g"><section class="card mapa" id="cond-mapa"></section><section class="scroll cz-lista" id="cond-lista"></section></div></div>',
    "escenarios": '<div class="a-esc"><aside class="card scroll" id="esc-entrada"></aside><div class="a-esc-c"><section class="card" id="esc-resumen"></section><section class="card mapa" id="esc-mapa"></section></div><section class="card scroll" id="esc-tabla"></section></div>',
    "fuentes": '<div class="pag scroll"><h1>Fuentes de datos</h1><div id="fuentes"></div></div>',
    "cargar": '<div class="pag scroll"><div id="cargar"></div></div>',
    "calidad": '<div class="pag"><h1>Calidad de datos</h1><p class="et" style="max-width:76ch">Lo que corrigió la limpieza en la versión en uso. Se genera solo con cada carga de archivos: así el equipo sabe qué datos se arreglaron, cuáles se rellenaron y qué viviendas hay que verificar en campo. Pulsa un código para verlo en el mapa.</p><div id="calidad"></div></div>',
    "publico": '<div class="a-pub"><section class="card mapa" id="pub-mapa"></section><aside class="card scroll" id="pub-tabla"></aside></div>',
    "visitas": '<div class="a-vis" id="vis"></div>',
    "familia": '<div class="pag scroll"><div id="familia"></div></div>',
}
SHELL01 = f'<header class="top"><div class="marca">{MARCA_SVG}<span>Territorio Previene</span></div><nav data-nav aria-label="Secciones"></nav><div data-rolsel></div></header><nav class="subnav" data-sub aria-label="Pestañas de la sección"></nav><main id="vista"></main><div id="ficha" hidden></div>'
CSS01 = CSS_ROL + """
.top{height:56px;display:flex;align-items:center;gap:28px;padding:0 24px;background:var(--superficie);border-bottom:1px solid var(--borde)}
.top nav{display:flex;gap:4px;flex:1}.top nav a{display:flex;align-items:center;gap:8px;color:var(--texto-suave);text-decoration:none;padding:17px 14px;border-bottom:2px solid transparent;font-weight:600;font-size:15px}
.top nav a svg{width:18px;height:18px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}.top nav a[aria-current]{color:var(--texto);border-color:var(--texto)}
.subnav{height:44px;display:flex;gap:4px;align-items:center;padding:0 24px;background:var(--fondo);border-bottom:1px solid var(--borde)}
.subnav a{padding:6px 14px;border-radius:999px;color:var(--texto-suave);text-decoration:none;font-weight:500}.subnav a:hover{background:var(--hover)}
.subnav a[aria-current]{background:var(--texto);color:var(--superficie)}
#vista{height:calc(100vh - 100px);overflow:auto}.subnav[hidden]+#vista{height:calc(100vh - 56px)}
.rolsel{position:relative}.rol-btn{border:1px solid var(--borde);background:var(--superficie);border-radius:999px;padding:6px 14px;display:flex;gap:6px;align-items:center}
.rol-menu{position:absolute;right:0;top:calc(100% + 6px);background:var(--superficie);border:1px solid var(--borde);border-radius:10px;box-shadow:var(--sombra-panel);padding:6px;width:300px;z-index:30;display:grid;gap:2px}
.rol-menu[hidden]{display:none}.rol-menu button{text-align:left;border:0;background:none;border-radius:8px;padding:8px 10px;display:grid;gap:2px}
.rol-menu button small{color:var(--texto-suave);font-size:12px}.rol-menu button:hover,.rol-menu button[aria-checked=true]{background:var(--hover)}
.pasos{list-style:none;margin:16px 0;padding:0;display:flex;gap:8px;flex-wrap:wrap}.pasos li{display:flex;gap:8px;align-items:center;color:var(--texto-suave);font-weight:600;padding:6px 14px 6px 6px;border-radius:999px;background:var(--hover)}
.pasos li span{width:26px;height:26px;border-radius:50%;display:grid;place-items:center;background:var(--borde);color:var(--texto)}
.pasos li.act{color:var(--texto);background:#2563EB1F}.pasos li.act span{background:var(--color-foco);color:#fff}.pasos li.hecho span{background:var(--color-medida-comunicar);color:#fff}
.drop{border:2px dashed var(--borde);border-radius:12px;padding:22px;text-align:center;background:var(--superficie);margin-bottom:14px;display:grid;gap:6px}.drop.encima{border-color:var(--color-foco);background:#2563EB0F}
.drop label.btn{display:inline-block;cursor:pointer}
.acciones{display:flex;gap:10px;align-items:center;margin-top:14px}.btn:disabled{opacity:.45;cursor:not-allowed}
.rev{display:grid;grid-template-columns:1.2fr 1fr;gap:14px}.corr{list-style:none;margin:0;padding:0;display:grid;gap:8px}
.corr li{display:grid;grid-template-columns:44px 1fr;gap:8px;align-items:start}.g2{font-size:22px;font-weight:700}
.ok-pub{color:var(--t-comunicar);font-weight:700;margin:12px 0 4px}
.publicado{display:flex;gap:16px;align-items:center;background:#0596691A;border:1px solid #05966955;border-radius:12px;padding:16px 20px}.publicado .g2{font-size:34px;color:var(--color-medida-comunicar)}.scroll{overflow:auto}.h100{height:100%}
.a-mapa{display:grid;grid-template-columns:380px 1fr 360px;gap:14px;padding:14px;height:100%}
.col{display:flex;flex-direction:column;gap:12px;min-height:0}.lista{display:flex;flex-direction:column;min-height:0;flex:1}
.a-plan{display:grid;gap:14px;padding:14px}.a-plan-g{display:grid;grid-template-columns:1fr 420px;gap:14px;height:440px}
.a-al{display:grid;grid-template-columns:1fr 400px;gap:14px;padding:14px;height:100%}
.a-al-izq{display:grid;grid-template-rows:1fr auto;gap:14px;min-height:0}.a-al-der{display:grid;grid-template-rows:auto 1fr;gap:14px;min-height:0}
.pag{padding:20px 24px}
.a-pub{display:grid;grid-template-columns:1fr 460px;gap:14px;padding:14px;height:100%}
.a-vis{display:grid;grid-template-columns:420px 1fr;gap:14px;padding:14px;height:100%}
.vis-col .vis-z{margin-bottom:10px}.vis-z input{padding:6px 8px;border:1px solid var(--borde);border-radius:6px;background:var(--superficie);color:var(--texto)}
.vis-col{display:flex;flex-direction:column;gap:14px;min-height:0}.vis-col>.scroll{flex:1;min-height:0}.vis-sel{display:grid;gap:4px}.vis-sel .btn.prim{margin-top:8px;min-height:44px}.vis-sel-id{font-weight:700;font-size:17px}
/* Visita (página) */
.subnav[hidden]{display:none}
.vp-loc .zoom{display:none}
.a-vis[data-paso=form]{display:block;padding:0;height:auto;min-height:100%}
.vp{min-height:100%;display:flex;flex-direction:column}
.vp-cab{background:var(--superficie);border-bottom:1px solid var(--borde);padding:16px 24px}
.vp-cab-in,.vp-cuerpo,.vp-acc-in{width:100%;max-width:1192px;margin:0 auto}
.vp-cab-in{display:grid;grid-template-columns:auto 1fr auto;gap:8px 20px;align-items:center}
.vp-tit h1{font-size:22px;margin:0}
.vp-cuerpo{flex:1;display:grid;grid-template-columns:360px minmax(0,760px);gap:24px;padding:24px;align-items:start}
.vp-ficha{position:sticky;top:24px;padding:16px}
.vp-ficha summary{display:none;list-style:none;cursor:pointer;font-weight:600;min-height:44px;align-items:center;justify-content:space-between}
.vp-ficha summary::-webkit-details-marker{display:none}.vp-ficha summary::after{content:'▾';color:var(--texto-suave)}.vp-ficha details[open] summary::after{content:'▴'}
.vp-ficha-in{display:grid;gap:14px}.vp-ficha .h{margin-bottom:4px}
.vp-per{display:grid;grid-template-columns:1fr 1fr;gap:8px;margin:0}.vp-per div{background:var(--hover);border-radius:var(--radio);padding:8px 10px}.vp-per dd{margin:0;font-size:18px;font-weight:700}
.vp-clave{background:var(--hover);border-radius:var(--radio);padding:8px 10px}
.vp-loc{height:200px;box-shadow:none}
.vp-form{display:grid;gap:16px}
.vp-sec{padding:20px 24px;display:grid;gap:14px}.vp-sec h2{margin:0}
.vp-sec fieldset{border:0;margin:0;padding:0;min-width:0}.vp-sec legend{padding:0;margin-bottom:8px;font-size:13px;font-weight:600}
.vp-sec .campo{display:grid;gap:6px;font-size:13px;font-weight:600}
.vp-sec select,.vp-sec input[type=number],.vp-sec textarea{padding:10px 12px;border:1px solid #CBD5E1;border-radius:var(--radio);font:inherit;font-weight:400;background:var(--superficie);color:var(--texto);min-height:44px;width:100%}
.vp-sec textarea{resize:vertical}
.vp-2{display:grid;grid-template-columns:1fr 1fr;gap:12px 16px}.vp-ops{display:flex;gap:12px}.vp-num{max-width:220px}
.vp-sec .op{display:flex;gap:10px;align-items:center;min-height:44px;padding:0 14px;border:1px solid var(--borde);border-radius:var(--radio);cursor:pointer}.vp-ops .op{min-width:96px}
.vp-sec .op:has(:checked){border-color:var(--color-foco);background:#2563EB0F}
.vp-foto{min-height:44px}
.vp-acc{position:sticky;bottom:0;z-index:5;background:var(--superficie);border-top:1px solid var(--borde);box-shadow:0 -4px 16px -4px rgb(15 23 42 / 0.12);padding:12px 24px}
.vp-acc-in{display:flex;gap:12px;align-items:center;justify-content:flex-end}.vp-acc-in .et{margin-right:auto;max-width:56ch}
.vp-acc .btn{min-height:44px;padding:0 20px}
@media (max-width:1199px){
.vp-cab{padding:12px 16px}.vp-cab-in{grid-template-columns:1fr auto}.vp-cab-in>.btn{grid-column:1/-1;justify-self:start}
.vp-cuerpo{grid-template-columns:minmax(0,1fr);max-width:792px;padding:16px;gap:16px}
.vp-ficha{position:static;padding:4px 16px}.vp-ficha summary{display:flex}.vp-ficha details[open]{padding-bottom:12px}
.vp-acc{padding:10px 16px}
}
@media (max-width:640px){
.vp-2{grid-template-columns:1fr}.vp-sec{padding:16px}.vp-acc-in .et{display:none}.vp-acc-in .btn{flex:1}
}
.a-cond{display:grid;grid-template-rows:auto 1fr;gap:14px;padding:14px;height:100%}.a-cond-g{display:grid;grid-template-columns:1fr 560px;gap:14px;min-height:0}
.a-esc{display:grid;grid-template-columns:400px 1fr 540px;gap:14px;padding:14px;height:100%}.a-esc-c{display:grid;grid-template-rows:auto 1fr;gap:14px;min-height:0}
.cajon-bar{display:none}
@media (max-width:1199px){
.top{gap:12px;padding:0 12px}.top nav{overflow-x:auto;scrollbar-width:none}.top nav a{padding:17px 10px;white-space:nowrap}
.subnav{padding:0 12px;overflow-x:auto}.subnav a{white-space:nowrap}
.a-mapa{display:flex;flex-direction:column;position:relative;padding:10px;gap:10px}
.a-mapa>.mapa{flex:1;min-height:0}
.cajon-bar{display:flex;gap:8px}.cajon-btn{border:1px solid var(--borde);background:var(--superficie);border-radius:999px;padding:7px 14px;font-weight:600;color:var(--texto);box-shadow:var(--sombra-sm)}
.cajon-btn[aria-pressed=true]{background:var(--texto);color:var(--superficie);border-color:var(--texto)}
.a-mapa>.col,.a-mapa>#detalle{position:absolute;top:56px;bottom:10px;width:min(380px,calc(100% - 20px));z-index:20;background:var(--fondo);box-shadow:var(--sombra-panel);border-radius:var(--radio);overflow:auto;transition:transform .25s ease;padding:10px}
.a-mapa>.col{left:10px;transform:translateX(calc(-100% - 20px))}
.a-mapa>#detalle{right:10px;transform:translateX(calc(100% + 20px));background:var(--superficie)}
.a-mapa[data-panel=lista]>.col,.a-mapa[data-panel=detalle]>#detalle{transform:none}
.a-mapa>.col .lista{flex:none}.a-mapa>.col #lista{max-height:none}
.a-plan-g,.a-cond-g,.a-pub,.a-vis,.a-esc,.a-al,.rev{grid-template-columns:1fr;height:auto}
.a-cond,.a-esc,.a-pub,.a-vis{height:auto}.vis-col>.scroll{flex:none;max-height:60vh}.a-plan-g>*:first-child,.a-cond-g>.mapa,.a-esc-c>.mapa,.a-pub>.mapa,.a-vis>.mapa{min-height:60vh}
}
@media (max-width:640px){
.top .marca span{display:none}.top nav a span{display:none}.rol-btn{padding:6px 10px}
.a-mapa>.col,.a-mapa>#detalle{width:calc(100% - 20px)}
.pag{padding:14px}
}
"""

DIRECCIONES = [
    ("01-mapa-al-centro.html", "Mapa al centro", L01, SHELL01, CSS01,
     "Elegida por el líder: barra superior y tres columnas, todo a la vista; pide pantalla de 1440 px o más"),
]


def documento(titulo, layout, shell, css):
    datos = json.dumps(DATA, ensure_ascii=False, separators=(",", ":"))
    js = ICONOS + "const L=" + json.dumps(layout, ensure_ascii=False) + ";" + JS_APP.replace("__DATA__", datos)
    return f"""<!doctype html>
<html lang="es"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{titulo} — Territorio Previene</title>
<style>{CSS_BASE}{css}</style></head>
<body>{shell}<script>{js}</script></body></html>
"""


# ------------------------------------------------------------------ system.html

def system_html():
    sw = lambda n, v: f'<figure><div class="sw" style="background:{v}"></div><figcaption><code>{n}</code><br><span class="num">{v}</span></figcaption></figure>'
    grupo = lambda xs: "".join(sw(n, v) for n, v in xs)
    riesgo = grupo([("--color-riesgo-critico", "#991B1B"), ("--color-riesgo-alto", "#EA580C"), ("--color-riesgo-medio", "#F59E0B"), ("--color-riesgo-bajo", "#0D9488")])
    mapa = grupo([("--color-amenaza-alta", "#DC2626"), ("--color-amenaza-media", "#FB923C"), ("--color-cauce", "#0284C7")])
    medida = grupo([("--color-medida-reubicar", "#7C3AED"), ("--color-medida-mitigar", "#2563EB"), ("--color-medida-vigilar", "#64748B"), ("--color-medida-comunicar", "#059669")])
    neutros = grupo([("--color-fondo", "#F8FAFC"), ("--color-superficie", "#FFFFFF"), ("--color-borde", "#E2E8F0"), ("--color-texto-suave", "#64748B"), ("--color-texto", "#0F172A"), ("--color-fondo-oscuro", "#020617")])
    pastillas = "".join(f'<span class="pastilla niv-{n}">{NOMBRE_NIVEL[n]}</span> ' for n in NIVELES)
    medidas = "".join(f'<span class="pastilla med-{m}">{t}</span> ' for m, t in [("reubicar", "Reubicar"), ("obra", "Mitigar con obra"), ("vigilar", "Vigilar y controlar ocupación"), ("comunicar", "Comunicar")])
    cuerpo = f"""<main class="sys"><header><h1>Sistema de diseño — Territorio Previene</h1>
<p class="et">Tipografía encontrada en <code>app/resources/css/app.css</code>. Colores, espaciado, sombras y movimiento: <b>propuesta</b> de <code>docs/diseno.md</code>, pendiente de aceptar.</p></header>
<section><h2>Nivel de riesgo</h2><div class="fila-sw">{riesgo}</div><p style="margin-top:10px">{pastillas}</p></section>
<section><h2>Mapa</h2><div class="fila-sw">{mapa}</div></section>
<section><h2>Medidas del plan</h2><div class="fila-sw">{medida}</div><p style="margin-top:10px">{medidas}</p></section>
<section><h2>Neutros</h2><div class="fila-sw">{neutros}</div></section>
<section><h2>Tipografía</h2><p class="num" style="font-size:30px;font-weight:700">88 inmuebles críticos</p><p style="font-size:16px;margin:4px 0">Texto de interfaz · pila de sistema (respaldo de Instrument Sans)</p><p class="et">Texto suave para etiquetas y notas · cifras tabulares 0123456789</p></section>
<section><h2>Espaciado, radio y sombras</h2><div class="esp">{''.join(f'<div><div class="caja" style="width:{v}px;height:{v}px"></div><code>{v}px</code></div>' for v in (4, 8, 12, 16, 24))}<div class="card">--sombra-sm · radio 8px</div><div class="card" style="box-shadow:var(--sombra-panel)">--sombra-panel</div></div></section>
<section><h2>Movimiento</h2><p><code>--duracion-rapida 150ms</code> · <code>--duracion-media 250ms</code> · <code>--curva cubic-bezier(0.2,0,0,1)</code>. Con movimiento reducido: sin pulsos ni transiciones.</p></section>
<section><h2>Componentes</h2><div class="esp" style="align-items:flex-start">
<div class="kpi"><p class="et">Inmuebles críticos</p><p class="g num">88</p><p class="et num">de 910 · 711 personas</p></div>
<div class="card" style="width:320px"><p style="font-weight:600;margin-bottom:8px">¿Qué subió su puntaje?</p><ul class="aportes"><li><span>A 12 m del cauce</span><span class="num">+18.4</span><div class="barra"><span class="c-amenaza" style="width:90%"></span></div></li><li><span>Materiales recuperados</span><span class="num">+9.1</span><div class="barra"><span class="c-vulnerabilidad_fisica" style="width:45%"></span></div></li></ul></div>
<button class="btn prim">Ficha para la familia</button></div></section></main>"""
    css = """.sys{max-width:1440px;padding:40px 56px}.sys section{margin-top:30px}.sys h2{font-size:14px;text-transform:uppercase;letter-spacing:.05em;color:var(--texto-suave)}
.fila-sw{display:flex;flex-wrap:wrap;gap:16px}figure{margin:0;width:150px;font-size:12px}.sw{height:64px;border-radius:var(--radio);border:1px solid var(--borde)}
.esp{display:flex;gap:24px;align-items:flex-end}.caja{background:#CBD5E1}"""
    return f'<!doctype html><html lang="es"><head><meta charset="utf-8"><title>Sistema de diseño</title><style>{CSS_BASE}{css}</style></head><body>{cuerpo}</body></html>\n'


# ------------------------------------------------------------------ escribir

DESTINO.mkdir(parents=True, exist_ok=True)
(RAIZ / "design" / "system.html").write_text(system_html(), encoding="utf-8")
for nombre, titulo, layout, shell, css, _ in DIRECCIONES:
    (DESTINO / nombre).write_text(documento(titulo, layout, shell, css), encoding="utf-8")
(DESTINO / "design.json").write_text(json.dumps({
    "title": "Territorio Previene — app completa",
    "brief": "Propuesta elegida (Mapa al centro). App completa con los tres usuarios del reto: Planeación (Mapa con Puntos/Calor, Plan por zona con presupuesto, Condición de hoy, Escenarios, Calidad de datos, Fuentes de datos), Campo (visitas desde el celular) y Ciudadanía (Consulta pública y Mi vivienda con la ficha para la familia). Datos reales del motor; el plan se simula con las reglas propuestas en docs/diseno.md.",
    "artboards": [{"file": n, "title": t, "tradeoff": tr, "width": 1440, "height": 900} for n, t, _, _, _, tr in DIRECCIONES],
}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

print("Medidas:", dict(conteo_medidas))
print("Meta:", meta["antes"], "->", meta["despues"], "costo total M:", meta["costo"])
for r in plan:
    print(f"  {r['orden']:>2} {r['z']} {r['med']:<12} críticos {r['ca']}->{r['cd']} costo {r['costo']:>9.1f} M ratio {r['ratio']:.3f}")
