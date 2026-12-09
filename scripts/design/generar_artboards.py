"""Genera las artboards de gentle-design con datos reales del motor.

Uso (desde la raíz del repo, después de correr el motor):
    python3 scripts/design/generar_artboards.py

Lee salidas/ y docs/sample_datos_reto_prevencion/, y escribe design/system.html y
design/panel-funcionario/*.html + design.json. Todo autocontenido: sin CDN ni fuentes externas.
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
TIPOS = ["inundacion", "deslizamiento", "incendio_forestal"]
NOMBRE_TIPO = {"inundacion": "Inundación", "deslizamiento": "Deslizamiento", "incendio_forestal": "Incendio forestal"}

# ---------------------------------------------------------------- datos

inmuebles = json.loads((SALIDAS / "inmuebles.json").read_text(encoding="utf-8"))
indicadores = json.loads((SALIDAS / "indicadores.json").read_text(encoding="utf-8"))
zonas_geo = json.loads((SALIDAS / "zonas.geojson").read_text(encoding="utf-8"))
calidad = json.loads((SALIDAS / "calidad.json").read_text(encoding="utf-8"))

with open(DATOS / "hogares.csv", encoding="utf-8") as f:
    hogares = list(csv.DictReader(f))
with open(DATOS / "estaciones_lluvia.csv", encoding="utf-8") as f:
    estaciones = list(csv.DictReader(f))
with open(DATOS / "lluvia_horaria_sep2026.csv", encoding="utf-8") as f:
    lluvia = list(csv.DictReader(f))
with open(DATOS / "eventos_historicos.csv", encoding="utf-8") as f:
    eventos = list(csv.DictReader(f))

zona_de_inmueble = {i["id"]: i["id_zona"] for i in inmuebles}
hogares_zona = defaultdict(lambda: [0, 0])  # [hogares, aceptan]
for h in hogares:
    z = zona_de_inmueble.get(h["id_inmueble"])
    if z:
        hogares_zona[z][0] += 1
        hogares_zona[z][1] += h["acepta_notificaciones"] == "True"

eventos_zona = defaultdict(int)
for e in eventos:
    eventos_zona[e["id_zona"]] += 1

zonas = {}
for f in zonas_geo["features"]:
    p = f["properties"]
    z = zonas.setdefault(p["id_zona"], {"id": p["id_zona"], "nombre": p["nombre_zona"], "tipo": p["tipo_amenaza"],
                                         "localidad": p["localidad"], "barrios": p["barrios"],
                                         "umbral": p.get("umbral_lluvia_mm_h"), "alta": None, "media": None, "cauce": None})
    if p["elemento"] == "zona":
        z[p["nivel_amenaza"]] = f["geometry"]["coordinates"][0]
        for k in ["inmuebles", "personas", "puntaje_medio"] + [f"inmuebles_{n}" for n in NIVELES] + [f"personas_{n}" for n in NIVELES]:
            z[k] = p.get(k)
    else:
        z["cauce"] = f["geometry"]["coordinates"]

ind_zona = {z["id_zona"]: z for z in indicadores["por_zona"]}

# ---------------------------------------------------------------- proyección

lons = [c[0] for z in zonas.values() for k in ("alta", "media") for c in (z[k] or [])] + [i["lon"] for i in inmuebles]
lats = [c[1] for z in zonas.values() for k in ("alta", "media") for c in (z[k] or [])] + [i["lat"] for i in inmuebles]
MIN_LON, MAX_LON, MIN_LAT, MAX_LAT = min(lons), max(lons), min(lats), max(lats)
K = math.cos(math.radians((MIN_LAT + MAX_LAT) / 2))
ANCHO = 1000.0
ESCALA = ANCHO / ((MAX_LON - MIN_LON) * K)
ALTO = (MAX_LAT - MIN_LAT) * ESCALA
MARGEN = 30


def xy(lon, lat):
    return (round((lon - MIN_LON) * K * ESCALA + MARGEN, 1), round((MAX_LAT - lat) * ESCALA + MARGEN, 1))


VIEWBOX = f"0 0 {ANCHO + 2 * MARGEN:.0f} {ALTO + 2 * MARGEN:.0f}"


def puntos(coords):
    return " ".join(f"{x},{y}" for x, y in (xy(*c) for c in coords))


def svg_zonas(clase_extra=""):
    partes = []
    for z in zonas.values():
        for nivel in ("media", "alta"):
            if z[nivel]:
                partes.append(f'<polygon class="zona zona-{nivel} {clase_extra}" data-zona="{z["id"]}" points="{puntos(z[nivel])}"/>')
        if z["cauce"]:
            partes.append(f'<polyline class="cauce" points="{puntos(z["cauce"])}"/>')
    return "\n".join(partes)


def centro(zona):
    xs, ys = zip(*(xy(*c) for c in zona["media"]))
    return round(sum(xs) / len(xs), 1), round(sum(ys) / len(ys), 1)


def svg_puntos(r=4.2):
    orden = sorted(range(len(inmuebles)), key=lambda k: -NIVELES.index(inmuebles[k]["nivel"]))
    partes = []
    for k in orden:  # bajos primero, críticos encima
        i = inmuebles[k]
        x, y = xy(i["lon"], i["lat"])
        partes.append(f'<circle class="p n-{i["nivel"]} t-{i["tipo_amenaza"]}" data-i="{k}" cx="{x}" cy="{y}" r="{r}"/>')
    return "\n".join(partes)


def datos_js():
    filas = []
    for i in inmuebles:
        filas.append([
            i["id"], i["nivel"], i["puntaje"], i["prioridad"], i["id_zona"], i["tipo_amenaza"], i["barrio"],
            i["personas"], i["menores_5"], i["adultos_mayores"], i["discapacidad"],
            [[a["texto"], a["puntos"], a["componente"]] for a in i["aportes"][:5]],
            [round(i["componentes"][c], 2) for c in ("amenaza", "vulnerabilidad_fisica", "vulnerabilidad_social", "exposicion")],
            i["requiere_visita"], [c for c in i["calidad"] if c != "requiere_visita"],
        ])
    return json.dumps(filas, ensure_ascii=False, separators=(",", ":"))


def fmt(n):
    return f"{n:,}".replace(",", ".")


# ---------------------------------------------------------------- estilos compartidos

CSS_BASE = """
:root{
  --color-riesgo-critico:#991B1B;--color-riesgo-alto:#EA580C;--color-riesgo-medio:#F59E0B;--color-riesgo-bajo:#0D9488;
  --color-amenaza-alta:#DC2626;--color-amenaza-media:#FB923C;--color-cauce:#0284C7;
  --color-medida-reubicar:#7C3AED;--color-medida-mitigar:#2563EB;--color-medida-vigilar:#64748B;--color-medida-comunicar:#059669;
  --color-fondo:#F8FAFC;--color-superficie:#FFFFFF;--color-borde:#E2E8F0;--color-texto-suave:#64748B;--color-texto:#0F172A;
  --color-fondo-oscuro:#020617;--color-superficie-oscura:#0F172A;--color-foco:#2563EB;
  --espacio-1:4px;--espacio-2:8px;--espacio-3:12px;--espacio-4:16px;--espacio-6:24px;
  --radio:8px;--radio-pastilla:999px;
  --sombra-sm:0 1px 2px 0 rgb(0 0 0 / 0.05);--sombra-panel:0 4px 16px -4px rgb(15 23 42 / 0.12);
  --duracion-rapida:150ms;--duracion-media:250ms;--curva:cubic-bezier(0.2,0,0,1);
  --font-sans:ui-sans-serif,system-ui,-apple-system,"Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif;
}
*{box-sizing:border-box}
html,body{margin:0;height:100%}
body{font-family:var(--font-sans);color:var(--color-texto);background:var(--color-fondo);font-size:14px;line-height:1.45}
.num{font-variant-numeric:tabular-nums}
button,select{font:inherit;color:inherit}
:focus-visible{outline:2px solid var(--color-foco);outline-offset:2px}
.suave{color:var(--color-texto-suave)}
.tarjeta{background:var(--color-superficie);border:1px solid var(--color-borde);border-radius:var(--radio);box-shadow:var(--sombra-sm)}
.pastilla{display:inline-flex;align-items:center;gap:6px;padding:2px 10px;border-radius:var(--radio-pastilla);font-size:12px;font-weight:600;white-space:nowrap}
.pastilla::before{content:"";width:8px;height:8px;border-radius:50%;background:currentColor}
.niv-critico{background:#991B1B1F;color:#7F1D1D}.niv-critico::before{background:var(--color-riesgo-critico)}
.niv-alto{background:#EA580C1F;color:#9A3412}.niv-alto::before{background:var(--color-riesgo-alto)}
.niv-medio{background:#F59E0B26;color:#92400E}.niv-medio::before{background:var(--color-riesgo-medio)}
.niv-bajo{background:#0D94881F;color:#115E59}.niv-bajo::before{background:var(--color-riesgo-bajo)}
svg .zona{stroke-width:1}
svg .zona-alta{fill:#DC26262E;stroke:#DC262699}
svg .zona-media{fill:#FB923C24;stroke:#FB923C99}
svg .cauce{fill:none;stroke:var(--color-cauce);stroke-width:2.5;stroke-linecap:round}
svg .p{stroke:#fff;stroke-width:1;cursor:pointer;transition:opacity var(--duracion-rapida) var(--curva)}
svg .n-critico{fill:var(--color-riesgo-critico)}svg .n-alto{fill:var(--color-riesgo-alto)}
svg .n-medio{fill:var(--color-riesgo-medio)}svg .n-bajo{fill:var(--color-riesgo-bajo)}
svg .p.oculto{opacity:.08;pointer-events:none}
svg .p.sel{stroke:#0F172A;stroke-width:2.5}
.barra{height:8px;border-radius:4px;background:#E2E8F0;overflow:hidden}
.barra>span{display:block;height:100%;border-radius:4px}
.c-amenaza{background:#B91C1C}.c-vulnerabilidad_fisica{background:#EA580C}.c-vulnerabilidad_social{background:#7C3AED}.c-exposicion{background:#475569}
.chip{border:1px solid var(--color-borde);background:var(--color-superficie);border-radius:var(--radio-pastilla);padding:4px 12px;cursor:pointer;font-size:13px}
.chip[aria-pressed="true"]{background:var(--color-texto);border-color:var(--color-texto);color:#fff}
@media (prefers-reduced-motion:reduce){*{transition:none!important;animation:none!important}}
"""

JS_DETALLE = """
const NOM={critico:'Crítico',alto:'Alto',medio:'Medio',bajo:'Bajo'};
const TIPO={inundacion:'Inundación',deslizamiento:'Deslizamiento',incendio_forestal:'Incendio forestal'};
const COMP=['Amenaza','Vulnerabilidad física','Vulnerabilidad social','Exposición'];
const MARCA={coordenadas_invertidas_corregidas:'Coordenadas corregidas',barrio_normalizado:'Barrio normalizado',dato_imputado:'Dato imputado',construccion_nueva:'Construcción 2026',construccion_nueva_sin_visita:'Construcción 2026 sin visita',amenaza_inconsistente_con_poligono:'Amenaza distinta al polígono',sin_poblacion:'Sin población'};
function esc(s){return String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]))}
function detalle(d){
  const [id,niv,pun,pri,zona,tipo,barrio,per,m5,may,dis,aps,comp,visita,marcas]=d;
  const max=Math.max(...aps.map(a=>a[1]),1);
  return `<header class="det-cab"><div><p class="suave" style="margin:0">${esc(id)} · ${esc(barrio)} · ${esc(zona)}</p>
  <p style="margin:4px 0 0;font-size:28px;font-weight:700" class="num">${pun.toFixed(1)} <span class="pastilla niv-${niv}">${NOM[niv]}</span></p>
  <p class="suave" style="margin:4px 0 0">Prioridad <b class="num">#${pri}</b> de 910 · ${TIPO[tipo]}</p></div></header>
  <h3 class="det-t">¿Qué subió su puntaje?</h3>
  <ul class="aportes">${aps.map(a=>`<li><span>${esc(a[0])}</span><span class="num">+${a[1].toFixed(1)}</span><div class="barra"><span class="c-${a[2]}" style="width:${(a[1]/max*100).toFixed(0)}%"></span></div></li>`).join('')}</ul>
  <h3 class="det-t">Componentes del modelo</h3>
  <ul class="comps">${comp.map((v,k)=>`<li><span>${COMP[k]}</span><span class="num">${v.toFixed(2)}</span></li>`).join('')}</ul>
  <h3 class="det-t">Personas</h3>
  <p class="num" style="margin:0">${per} personas · ${m5} menores de 5 · ${may} adultos mayores · ${dis} con discapacidad</p>
  ${visita||marcas.length?`<h3 class="det-t">Calidad del dato</h3><p style="margin:0">${visita?'<span class="pastilla" style="background:#2563EB1A;color:#1E40AF">Requiere visita técnica</span> ':''}${marcas.map(m=>`<span class="pastilla" style="background:#E2E8F0;color:#334155">${MARCA[m]||m}</span>`).join(' ')}</p>`:''}`;
}
"""

CSS_DETALLE = """
.det-t{font-size:13px;text-transform:uppercase;letter-spacing:.04em;color:var(--color-texto-suave);margin:20px 0 8px;font-weight:600}
.aportes,.comps{list-style:none;margin:0;padding:0;display:grid;gap:10px}
.aportes li{display:grid;grid-template-columns:1fr auto;gap:4px 8px}
.aportes .barra{grid-column:1/-1}
.comps li{display:flex;justify-content:space-between;border-bottom:1px solid var(--color-borde);padding-bottom:6px}
"""


def html(titulo, css, cuerpo, js="", tema="light"):
    return f"""<!doctype html>
<html lang="es" data-tema="{tema}"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{titulo} — Territorio Previene</title>
<style>{CSS_BASE}{css}</style></head>
<body>{cuerpo}<script>{js}</script></body></html>
"""


def cabecera(activa, oscura=False):
    tabs = ["Mapa", "Plan por zona", "Alertas", "Calidad de datos"]
    enlaces = "".join(f'<a href="#" {"aria-current=page" if t == activa else ""}>{t}</a>' for t in tabs)
    return f"""<header class="barra-sup{' oscura' if oscura else ''}">
  <div class="marca"><svg width="26" height="26" viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2 4 5v6c0 5 3.4 9.4 8 11 4.6-1.6 8-6 8-11V5z" fill="#0F172A"/><path d="M8 12.5l2.6 2.6L16 9.8" stroke="#fff" stroke-width="2" fill="none"/></svg>
  <span>Territorio Previene</span></div>
  <nav aria-label="Secciones">{enlaces}</nav>
  <span class="rol">Funcionario · Gestión del Riesgo</span>
</header>"""


CSS_CABECERA = """
.barra-sup{height:56px;display:flex;align-items:center;gap:32px;padding:0 24px;background:var(--color-superficie);border-bottom:1px solid var(--color-borde)}
.marca{display:flex;align-items:center;gap:10px;font-weight:700;font-size:16px}
.barra-sup nav{display:flex;gap:4px;flex:1}
.barra-sup nav a{color:var(--color-texto-suave);text-decoration:none;padding:17px 12px;border-bottom:2px solid transparent;font-weight:500}
.barra-sup nav a[aria-current]{color:var(--color-texto);border-color:var(--color-texto)}
.rol{font-size:13px;padding:6px 12px;border:1px solid var(--color-borde);border-radius:var(--radio-pastilla)}
.barra-sup.oscura{background:var(--color-superficie-oscura);border-color:#1E293B;color:#E2E8F0}
.barra-sup.oscura .marca svg path:first-child{fill:#E2E8F0}.barra-sup.oscura .marca svg path:last-child{stroke:#0F172A}
.barra-sup.oscura nav a{color:#94A3B8}.barra-sup.oscura nav a[aria-current]{color:#fff;border-color:#fff}
.barra-sup.oscura .rol{border-color:#334155}
"""

tot = indicadores["por_nivel"]
CRIT = tot["critico"]


def kpis_html():
    return f"""
  <div class="kpis">
    <div class="tarjeta kpi"><p class="suave">Inmuebles críticos</p><p class="grande num">{CRIT['inmuebles']}</p><p class="suave num">de 910 · {CRIT['personas']} personas</p></div>
    <div class="tarjeta kpi"><p class="suave">Inmuebles altos</p><p class="grande num">{tot['alto']['inmuebles']}</p><p class="suave num">{fmt(tot['alto']['personas'])} personas</p></div>
    <div class="tarjeta kpi ancho"><p class="suave">Población vulnerable en riesgo crítico</p>
      <p class="vuln num"><b>{CRIT['menores_5']}</b> menores de 5 <b>{CRIT['adultos_mayores']}</b> adultos mayores <b>{CRIT['discapacidad']}</b> con discapacidad</p></div>
  </div>"""


# ---------------------------------------------------------------- 01 tres columnas

def artboard_01():
    top = sorted(inmuebles, key=lambda i: i["prioridad"])[:60]
    idx = {i["id"]: k for k, i in enumerate(inmuebles)}
    lista = "".join(
        f'<li><button class="fila" data-i="{idx[i["id"]]}" data-tipo="{i["tipo_amenaza"]}"><span class="num pri">#{i["prioridad"]}</span>'
        f'<span><b>{i["id"]}</b><br><span class="suave" style="white-space:nowrap">{i["barrio"]} · {i["id_zona"]}</span></span>'
        f'<span class="num pun">{i["puntaje"]:.1f}</span><span class="pastilla niv-{i["nivel"]}">{NOMBRE_NIVEL[i["nivel"]]}</span></button></li>'
        for i in top)
    chips = '<button class="chip" aria-pressed="true" data-f="todos">Todas</button>' + "".join(
        f'<button class="chip" aria-pressed="false" data-f="{t}">{NOMBRE_TIPO[t]}</button>' for t in TIPOS)
    leyenda = "".join(f'<span class="pastilla niv-{n}">{NOMBRE_NIVEL[n]} <span class="num">{tot[n]["inmuebles"]}</span></span>' for n in NIVELES)
    cuerpo = f"""{cabecera('Mapa')}
<main class="tres">
  <aside class="izq" aria-label="Indicadores y lista priorizada">
    {kpis_html()}
    <section class="tarjeta filtros"><h2>Filtrar por amenaza</h2><div class="chips" role="group" aria-label="Tipo de amenaza">{chips}</div></section>
    <section class="tarjeta lista"><h2>Priorización <span class="suave">· primeros 60</span></h2><ol id="lista">{lista}</ol></section>
  </aside>
  <section class="mapa tarjeta" aria-label="Mapa de riesgo">
    <svg viewBox="{VIEWBOX}" role="img" aria-label="Zonas de amenaza, cauces e inmuebles coloreados por nivel de riesgo">{svg_zonas()}{svg_puntos()}</svg>
    <div class="leyenda">{leyenda}<span class="sep"></span><span class="ley-z alta">Amenaza alta</span><span class="ley-z media">Amenaza media</span><span class="ley-c">Cauce</span></div>
  </section>
  <aside class="der tarjeta" aria-live="polite" aria-label="Detalle del inmueble" id="detalle"></aside>
</main>"""
    css = CSS_CABECERA + CSS_DETALLE + """
.tres{display:grid;grid-template-columns:380px 1fr 360px;gap:16px;padding:16px;height:calc(100vh - 56px)}
.izq{display:flex;flex-direction:column;gap:12px;min-height:0}
.kpis{display:grid;grid-template-columns:1fr 1fr;gap:12px}
.kpi{padding:12px 14px}.kpi p{margin:0}.kpi.ancho{grid-column:1/-1}
.grande{font-size:30px;font-weight:700;line-height:1.1;margin:2px 0!important}
.vuln{margin-top:6px!important;font-size:13px}.vuln b{font-size:18px;color:var(--color-riesgo-critico)}
.tarjeta h2{font-size:13px;margin:0 0 10px;font-weight:600}
.filtros{padding:12px 14px}.chips{display:flex;flex-wrap:wrap;gap:6px}
.lista{padding:12px 0 0;display:flex;flex-direction:column;min-height:0;flex:1}.lista h2{padding:0 14px}
.lista ol{list-style:none;margin:0;padding:0;overflow:auto}
.fila{width:100%;display:grid;grid-template-columns:34px 1fr auto auto;gap:8px;align-items:center;text-align:left;padding:8px 14px;background:none;border:0;border-top:1px solid var(--color-borde);cursor:pointer}
.fila:hover,.fila[aria-current=true]{background:#F1F5F9}
.pri{color:var(--color-texto-suave);font-size:12px}.pun{font-weight:700}
.mapa{position:relative;overflow:hidden;background:#EEF2F6}
.mapa svg{width:100%;height:100%;display:block}
.leyenda{position:absolute;left:12px;bottom:12px;display:flex;flex-wrap:wrap;gap:6px;align-items:center;background:#fffffff2;padding:8px 10px;border-radius:var(--radio);box-shadow:var(--sombra-panel);font-size:12px}
.leyenda .sep{width:1px;height:16px;background:var(--color-borde)}
.ley-z::before,.ley-c::before{content:"";display:inline-block;width:14px;height:10px;margin-right:6px;vertical-align:-1px;border-radius:2px}
.ley-z.alta::before{background:#DC26262E;border:1px solid #DC262699}.ley-z.media::before{background:#FB923C24;border:1px solid #FB923C99}
.ley-c::before{height:3px;background:var(--color-cauce);vertical-align:3px}
.der{padding:18px;overflow:auto}
"""
    js = f"const D={datos_js()};" + JS_DETALLE + """
const det=document.getElementById('detalle');let sel=null;
function elegir(i){document.querySelectorAll('.p.sel').forEach(e=>e.classList.remove('sel'));const c=document.querySelector(`.p[data-i="${i}"]`);if(c){c.classList.add('sel');c.parentNode.appendChild(c)}
document.querySelectorAll('.fila').forEach(f=>f.setAttribute('aria-current',f.dataset.i==i));det.innerHTML=detalle(D[i]);sel=i}
document.querySelector('svg').addEventListener('click',e=>{const i=e.target.dataset&&e.target.dataset.i;if(i)elegir(i)});
document.getElementById('lista').addEventListener('click',e=>{const b=e.target.closest('.fila');if(b)elegir(b.dataset.i)});
document.querySelectorAll('.chip').forEach(ch=>ch.addEventListener('click',()=>{document.querySelectorAll('.chip').forEach(o=>o.setAttribute('aria-pressed',o===ch));const f=ch.dataset.f;
document.querySelectorAll('.p').forEach(p=>p.classList.toggle('oculto',f!=='todos'&&!p.classList.contains('t-'+f)));
document.querySelectorAll('.fila').forEach(r=>r.parentNode.hidden=f!=='todos'&&r.dataset.tipo!==f)}));
elegir(document.querySelector('.fila').dataset.i);
"""
    return html("Mapa al centro", css, cuerpo, js)


# ---------------------------------------------------------------- 02 zonas primero

def artboard_02():
    filas_z = sorted(indicadores["por_zona"], key=lambda z: (-z["por_nivel"]["critico"]["inmuebles"], -z["por_nivel"]["critico"]["personas"]))
    filas = []
    for pos, z in enumerate(filas_z, 1):
        pn = z["por_nivel"]
        barra = "".join(
            f'<span class="seg n-{n}" style="flex:{pn[n]["inmuebles"]}" title="{NOMBRE_NIVEL[n]}: {pn[n]["inmuebles"]}"></span>' for n in NIVELES if pn[n]["inmuebles"])
        c = pn["critico"]
        filas.append(f"""<tr data-zona="{z['id_zona']}" tabindex="0">
  <td class="num suave">{pos}</td>
  <td><b>{z['id_zona']}</b> <span class="suave">{z['nombre_zona']}</span></td>
  <td>{NOMBRE_TIPO[z['tipo_amenaza']]}</td>
  <td class="num crit">{c['inmuebles']}</td>
  <td class="num">{c['personas']}</td>
  <td class="num">{c['menores_5']} · {c['adultos_mayores']} · {c['discapacidad']}</td>
  <td><div class="dist" aria-label="Inmuebles por nivel">{barra}</div></td>
  <td class="num">{z['puntaje_medio']:.1f}</td></tr>""")
    detalles = {}
    for z in zonas.values():
        iz = ind_zona[z["id"]]
        hz = hogares_zona[z["id"]]
        detalles[z["id"]] = {
            "nombre": z["nombre"], "tipo": NOMBRE_TIPO[z["tipo"]], "localidad": z["localidad"], "barrios": z["barrios"],
            "umbral": z["umbral"], "eventos": eventos_zona[z["id"]], "inmuebles": iz["total"]["inmuebles"],
            "personas": iz["total"]["personas"], "hogares": hz[0], "aceptan": hz[1],
            "niveles": {n: iz["por_nivel"][n]["inmuebles"] for n in NIVELES},
        }
    escala = []
    pm = [z["puntaje_medio"] for z in indicadores["por_zona"]]
    lo, hi = min(pm), max(pm)
    color_zona = {}
    for z in indicadores["por_zona"]:
        t = (z["puntaje_medio"] - lo) / (hi - lo)
        color_zona[z["id_zona"]] = f"rgba(153,27,27,{0.10 + 0.45 * t:.2f})"
    poli = []
    for z in zonas.values():
        poli.append(f'<polygon class="zona-coro" data-zona="{z["id"]}" style="fill:{color_zona[z["id"]]}" points="{puntos(z["media"])}"/>')
        if z["cauce"]:
            poli.append(f'<polyline class="cauce" points="{puntos(z["cauce"])}"/>')
        cx, cy = centro(z)
        poli.append(f'<text class="etq" x="{cx}" y="{cy}">{z["id"]}</text>')
    escala = f'<div class="escala"><span>Puntaje medio de la zona</span><span class="num">{lo:.0f}</span><div class="grad"></div><span class="num">{hi:.0f}</span></div>'
    cuerpo = f"""{cabecera('Plan por zona')}
<main class="z">
  <section class="cab-z">
    <div><h1>¿Qué zonas atiendo primero?</h1><p class="suave">14 zonas ordenadas por inmuebles en riesgo crítico; en empate, por personas en riesgo crítico. Las medidas y la meta de reducción se agregan cuando se aprueben las reglas del plan.</p></div>
    {kpis_html()}
  </section>
  <section class="tarjeta tabla" aria-label="Zonas priorizadas">
    <table><thead><tr><th>#</th><th>Zona</th><th>Amenaza</th><th>Críticos</th><th>Personas en crítico</th><th>&lt;5 · mayores · discap.</th><th>Distribución por nivel</th><th>Puntaje medio</th></tr></thead>
    <tbody id="filas">{''.join(filas)}</tbody></table>
  </section>
  <section class="tarjeta mapa-z" aria-label="Mapa por zona">
    <svg viewBox="{VIEWBOX}" role="img" aria-label="Zonas coloreadas por puntaje medio">{''.join(poli)}</svg>
    {escala}
    <div id="ficha" class="ficha" aria-live="polite"></div>
  </section>
</main>"""
    css = CSS_CABECERA + """
.z{display:grid;grid-template-columns:1fr 520px;grid-template-rows:auto 1fr;gap:16px;padding:16px 24px;height:calc(100vh - 56px)}
.cab-z{grid-column:1/-1;display:grid;grid-template-columns:1fr 640px;gap:24px;align-items:end}
.cab-z h1{font-size:24px;margin:0 0 4px}.cab-z p{margin:0;max-width:60ch}
.kpis{display:grid;grid-template-columns:1fr 1fr 2fr;gap:12px}
.kpi{padding:10px 14px}.kpi p{margin:0}.grande{font-size:26px;font-weight:700;line-height:1.1;margin:2px 0!important}
.vuln{margin-top:6px!important;font-size:13px}.vuln b{font-size:18px;color:var(--color-riesgo-critico)}
.tabla{overflow:auto}
table{width:100%;border-collapse:collapse}
th{position:sticky;top:0;background:var(--color-superficie);text-align:left;font-size:12px;font-weight:600;color:var(--color-texto-suave);padding:10px 12px;border-bottom:1px solid var(--color-borde)}
td{padding:10px 12px;border-bottom:1px solid var(--color-borde);vertical-align:middle}
tbody tr{cursor:pointer}tbody tr:hover,tbody tr[aria-selected=true]{background:#F1F5F9}
.crit{font-weight:700;color:var(--color-riesgo-critico);font-size:16px}
.dist{display:flex;height:10px;width:160px;border-radius:5px;overflow:hidden;gap:1px}
.seg.n-critico{background:var(--color-riesgo-critico)}.seg.n-alto{background:var(--color-riesgo-alto)}.seg.n-medio{background:var(--color-riesgo-medio)}.seg.n-bajo{background:var(--color-riesgo-bajo)}
.mapa-z{position:relative;overflow:hidden;background:#EEF2F6;display:flex;flex-direction:column}
.mapa-z svg{flex:1;min-height:0;width:100%}
.zona-coro{stroke:#7F1D1D66;stroke-width:1;cursor:pointer;transition:fill var(--duracion-rapida)}
.zona-coro.sel{stroke:#0F172A;stroke-width:3}
.etq{font-size:30px;font-weight:700;fill:#0F172A;text-anchor:middle;paint-order:stroke;stroke:#fff;stroke-width:6px;pointer-events:none}
.escala{display:flex;flex-wrap:wrap;gap:4px 8px;align-items:center;padding:8px 16px;background:var(--color-superficie);border-top:1px solid var(--color-borde);font-size:12px}
.escala span:first-child{margin-right:8px}.grad{flex:1;height:8px;border-radius:4px;background:linear-gradient(90deg,rgba(153,27,27,.10),rgba(153,27,27,.55))}
.ficha{border-top:1px solid var(--color-borde);padding:14px 16px;background:var(--color-superficie)}
.ficha h2{margin:0;font-size:16px}.ficha dl{display:grid;grid-template-columns:auto 1fr;gap:4px 12px;margin:10px 0 0;font-size:13px}.ficha dt{color:var(--color-texto-suave)}.ficha dd{margin:0}
"""
    js = f"const Z={json.dumps(detalles, ensure_ascii=False)};" + """
const NOM={critico:'Crítico',alto:'Alto',medio:'Medio',bajo:'Bajo'};
function zona(id){const z=Z[id];document.querySelectorAll('#filas tr').forEach(r=>r.setAttribute('aria-selected',r.dataset.zona===id));
document.querySelectorAll('.zona-coro').forEach(p=>p.classList.toggle('sel',p.dataset.zona===id));
document.getElementById('ficha').innerHTML=`<h2>${id} · ${z.nombre}</h2><dl>
<dt>Amenaza</dt><dd>${z.tipo} · ${z.localidad}</dd><dt>Barrios</dt><dd>${z.barrios}</dd>
<dt>Inmuebles</dt><dd class="num">${z.inmuebles} (${Object.entries(z.niveles).map(([k,v])=>NOM[k]+' '+v).join(' · ')})</dd>
<dt>Personas</dt><dd class="num">${z.personas} en ${z.hogares} hogares · ${z.aceptan} aceptan notificaciones</dd>
<dt>Umbral de lluvia</dt><dd class="num">${z.umbral?z.umbral+' mm/h':'No aplica (incendio)'}</dd>
<dt>Emergencias 2015–2026</dt><dd class="num">${z.eventos}</dd></dl>`}
document.getElementById('filas').addEventListener('click',e=>{const r=e.target.closest('tr');if(r)zona(r.dataset.zona)});
document.getElementById('filas').addEventListener('keydown',e=>{if(e.key==='Enter'){const r=e.target.closest('tr');if(r)zona(r.dataset.zona)}});
document.querySelector('svg').addEventListener('click',e=>{const z=e.target.dataset&&e.target.dataset.zona;if(z)zona(z)});
zona(document.querySelector('#filas tr').dataset.zona);
"""
    return html("Zonas primero", css, cuerpo, js)


# ---------------------------------------------------------------- 03 sala de monitoreo

def artboard_03():
    serie = defaultdict(list)
    horas = []
    for r in lluvia:
        serie[r["id_estacion"]].append(float(r["lluvia_mm"]))
        if r["id_estacion"] == "EST-01":
            horas.append(r["fecha_hora"])
    est_zonas = {e["id_estacion"]: [z.strip() for z in e["zonas_cubiertas"].split(",")] for e in estaciones}
    est_xy = {e["id_estacion"]: xy(float(e["longitud"]), float(e["latitud"])) for e in estaciones}
    zona_est = {z: e for e, zs in est_zonas.items() for z in zs}
    zinfo = {z["id"]: {"nombre": z["nombre"], "umbral": z["umbral"], "est": zona_est.get(z["id"]),
                       "aceptan": hogares_zona[z["id"]][1], "hogares": hogares_zona[z["id"]][0],
                       "criticos": ind_zona[z["id"]]["por_nivel"]["critico"]["inmuebles"]} for z in zonas.values()}
    estaciones_svg = "".join(
        f'<g class="est"><circle cx="{x}" cy="{y}" r="9"/><text x="{x}" y="{y + 26}">{e}</text></g>' for e, (x, y) in est_xy.items())
    poli = []
    for z in zonas.values():
        poli.append(f'<polygon class="zo" data-zona="{z["id"]}" points="{puntos(z["media"])}"/>')
        if z["cauce"]:
            poli.append(f'<polyline class="cauce" points="{puntos(z["cauce"])}"/>')
    puntos_svg = svg_puntos(r=2.6)
    cuerpo = f"""{cabecera('Alertas', oscura=True)}
<main class="sala">
  <svg class="fondo" viewBox="{VIEWBOX}" preserveAspectRatio="xMidYMid meet" role="img" aria-label="Zonas en alerta por lluvia">{''.join(poli)}{puntos_svg}{estaciones_svg}</svg>
  <section class="flot izq" aria-label="Resumen">
    <p class="et">Repetición · septiembre 2026</p>
    <p class="hora num" id="hora"></p>
    <p class="et" style="margin-top:14px">Zonas sobre el umbral</p>
    <p class="cifra num" id="nz">0</p>
    <p class="et">Hogares que recibirían mensaje</p>
    <p class="cifra num" id="nh">0</p>
    <p class="nota">Solo hogares con <b>acepta_notificaciones</b>. Las alertas generales por zona salen para todos.</p>
  </section>
  <section class="flot der" aria-label="Notificaciones" aria-live="polite">
    <h2>Notificaciones</h2><ol id="feed"></ol>
  </section>
  <section class="linea" aria-label="Línea de tiempo de lluvia">
    <button id="play" class="play" aria-label="Reproducir">▶</button>
    <div class="graf"><svg id="spark" viewBox="0 0 720 80" preserveAspectRatio="none" aria-hidden="true"></svg>
    <input id="t" type="range" min="0" max="{len(horas) - 1}" value="{horas.index('2026-09-20 13:00')}" aria-label="Hora"></div>
  </section>
</main>"""
    css = CSS_CABECERA + """
body{background:var(--color-fondo-oscuro);color:#E2E8F0}
.sala{position:relative;height:calc(100vh - 56px);overflow:hidden}
.fondo{position:absolute;inset:0 0 110px 0;width:100%;height:calc(100% - 110px)}
.zo{fill:#1E293B;stroke:#334155;stroke-width:1;transition:fill var(--duracion-media)}
.zo.alerta{fill:#DC262640;stroke:#F87171;stroke-width:2;animation:pulso 1.6s var(--curva) infinite}
@keyframes pulso{50%{fill:#DC262670}}
.cauce{stroke:#38BDF8}.p{stroke:none;opacity:.75}
.est circle{fill:#0EA5E9;stroke:#E0F2FE;stroke-width:2}.est text{fill:#BAE6FD;font-size:13px;text-anchor:middle;font-weight:600}
.flot{position:absolute;background:#0F172AE6;border:1px solid #1E293B;border-radius:var(--radio);box-shadow:var(--sombra-panel);padding:16px}
.flot.izq{left:20px;top:20px;width:280px}.flot.der{right:20px;top:20px;bottom:130px;width:380px;overflow:auto}
.flot p{margin:0}.et{font-size:12px;color:#94A3B8;text-transform:uppercase;letter-spacing:.05em}
.hora{font-size:22px;font-weight:700;margin-top:4px!important}.cifra{font-size:34px;font-weight:700;margin:2px 0 10px!important}
.nota{font-size:12px;color:#94A3B8}
.flot h2{font-size:14px;margin:0 0 10px}#feed{list-style:none;margin:0;padding:0;display:grid;gap:8px}
#feed li{border:1px solid #1E293B;border-radius:var(--radio);padding:10px 12px;background:#020617}
#feed .z{font-weight:700;color:#FCA5A5}#feed .m{font-size:13px;color:#CBD5E1;margin-top:4px}
.canal{display:inline-block;font-size:11px;padding:1px 8px;border-radius:999px;background:#1E3A8A;color:#BFDBFE;margin-right:4px}
.linea{position:absolute;left:0;right:0;bottom:0;height:110px;display:flex;gap:16px;align-items:center;padding:12px 20px;background:var(--color-superficie-oscura);border-top:1px solid #1E293B}
.play{width:44px;height:44px;border-radius:50%;border:0;background:#2563EB;color:#fff;font-size:16px;cursor:pointer}
.graf{flex:1;position:relative;height:86px}.graf svg{width:100%;height:80px;display:block}
.graf input{position:absolute;left:0;right:0;bottom:-6px;width:100%}
#spark polyline{fill:none;stroke-width:1.2}#spark line{stroke:#F87171;stroke-dasharray:4 3;stroke-width:1}
#spark .cursor{stroke:#fff;stroke-width:1.5;stroke-dasharray:none}
"""
    js = f"const S={json.dumps(serie)};const H={json.dumps(horas)};const ZI={json.dumps(zinfo, ensure_ascii=False)};" + """
const COL={'EST-01':'#38BDF8','EST-02':'#A78BFA','EST-03':'#34D399','EST-04':'#FBBF24'};
const MAX=50,sp=document.getElementById('spark');
let g='';for(const [e,v] of Object.entries(S)){g+=`<polyline stroke="${COL[e]}" points="${v.map((x,i)=>i+','+(80-x/MAX*78).toFixed(1)).join(' ')}"/>`}
g+=`<line x1="0" x2="720" y1="${80-25/MAX*78}" y2="${80-25/MAX*78}"/><line class="cursor" id="cur" x1="0" x2="0" y1="0" y2="80"/>`;sp.innerHTML=g;
const VENT=3;
function activas(t){const r=[];for(const [z,i] of Object.entries(ZI)){if(!i.umbral||!i.est)continue;let mx=0,cuando=-1;
for(let k=Math.max(0,t-VENT);k<=t;k++){if(S[i.est][k]>=i.umbral&&S[i.est][k]>=mx){mx=S[i.est][k];cuando=k}}if(cuando>=0)r.push([z,mx,cuando])}return r}
const fmt=h=>{const d=new Date(h.replace(' ','T'));return d.toLocaleDateString('es-CO',{day:'numeric',month:'short'})+' · '+h.slice(11)};
function pintar(t){t=+t;document.getElementById('hora').textContent=fmt(H[t]);document.getElementById('cur').setAttribute('x1',t);document.getElementById('cur').setAttribute('x2',t);
const a=activas(t),on=new Set(a.map(x=>x[0]));document.querySelectorAll('.zo').forEach(p=>p.classList.toggle('alerta',on.has(p.dataset.zona)));
document.getElementById('nz').textContent=a.length;document.getElementById('nh').textContent=a.reduce((s,x)=>s+ZI[x[0]].aceptan,0);
document.getElementById('feed').innerHTML=a.length?a.sort((x,y)=>y[1]-x[1]).map(([z,mx,k])=>`<li><div><span class="z">${z}</span> ${ZI[z].nombre}</div>
<div class="m num">${mx} mm/h en ${ZI[z].est} (umbral ${ZI[z].umbral}) · ${fmt(H[k])}</div>
<div class="m"><span class="canal">Correo</span><span class="canal">SMS</span> Alerta general de zona + ${ZI[z].aceptan} de ${ZI[z].hogares} hogares con consentimiento · ${ZI[z].criticos} inmuebles críticos</div></li>`).join(''):'<li class="m">Sin zonas sobre el umbral en las últimas 3 horas.</li>'}
const r=document.getElementById('t');r.addEventListener('input',()=>pintar(r.value));
let timer=null;document.getElementById('play').addEventListener('click',e=>{if(timer){clearInterval(timer);timer=null;e.target.textContent='▶';e.target.setAttribute('aria-label','Reproducir');return}
e.target.textContent='❚❚';e.target.setAttribute('aria-label','Pausar');const paso=matchMedia('(prefers-reduced-motion: reduce)').matches?6:1;
timer=setInterval(()=>{r.value=(+r.value+paso)%H.length;pintar(r.value)},120)});
pintar(r.value);
"""
    return html("Sala de monitoreo", css, cuerpo, js, tema="dark")


# ---------------------------------------------------------------- system.html

def system_html():
    swatch = lambda n, v, d="": f'<figure><div class="sw" style="background:{v}"></div><figcaption><code>{n}</code><br><span class="num">{v}</span>{"<br>" + d if d else ""}</figcaption></figure>'
    riesgo = "".join(swatch(f"--color-riesgo-{n}", v) for n, v in [("critico", "#991B1B"), ("alto", "#EA580C"), ("medio", "#F59E0B"), ("bajo", "#0D9488")])
    mapa = "".join(swatch(n, v) for n, v in [("--color-amenaza-alta", "#DC2626"), ("--color-amenaza-media", "#FB923C"), ("--color-cauce", "#0284C7")])
    medida = "".join(swatch(f"--color-medida-{n}", v) for n, v in [("reubicar", "#7C3AED"), ("mitigar", "#2563EB"), ("vigilar", "#64748B"), ("comunicar", "#059669")])
    neutros = "".join(swatch(n, v) for n, v in [("--color-fondo", "#F8FAFC"), ("--color-superficie", "#FFFFFF"), ("--color-borde", "#E2E8F0"),
                                                 ("--color-texto-suave", "#64748B"), ("--color-texto", "#0F172A"), ("--color-fondo-oscuro", "#020617")])
    pastillas = "".join(f'<span class="pastilla niv-{n}">{NOMBRE_NIVEL[n]}</span>' for n in NIVELES)
    medidas = "".join(f'<span class="pastilla" style="background:{c}1F;color:{c}">{t}</span>' for t, c in
                      [("Reubicar", "#6D28D9"), ("Mitigar", "#1D4ED8"), ("Vigilar y controlar ocupación", "#475569"), ("Comunicar", "#047857")])
    cuerpo = f"""<main class="sys">
<header><h1>Sistema de diseño — Territorio Previene</h1>
<p class="suave">Tipografía encontrada en <code>app/resources/css/app.css</code>. Colores, espaciado, sombras y movimiento: <b>propuesta</b> de <code>docs/diseno.md</code>, pendiente de aceptar.</p></header>
<section><h2>Nivel de riesgo</h2><div class="fila-sw">{riesgo}</div><p>{pastillas}</p></section>
<section><h2>Mapa</h2><div class="fila-sw">{mapa}</div></section>
<section><h2>Medidas del plan</h2><div class="fila-sw">{medida}</div><p>{medidas}</p></section>
<section><h2>Neutros</h2><div class="fila-sw">{neutros}</div></section>
<section><h2>Tipografía</h2><p style="font-size:30px;font-weight:700;margin:0" class="num">88 inmuebles críticos</p><p style="font-size:16px;margin:4px 0">Texto de interfaz · pila de sistema (respaldo de Instrument Sans)</p><p class="suave" style="font-size:13px;margin:0">Texto suave para etiquetas y notas · cifras tabulares 0123456789</p></section>
<section><h2>Espaciado y radio</h2><div class="esp">{''.join(f'<div><div class="caja" style="width:{v}px;height:{v}px"></div><code>{v}px</code></div>' for v in (4, 8, 12, 16, 24))}
<div><div class="caja" style="width:48px;height:32px;border-radius:8px"></div><code>--radio 8px</code></div></div></section>
<section><h2>Sombras</h2><div class="esp"><div class="tarjeta" style="padding:16px">--sombra-sm</div><div class="tarjeta" style="padding:16px;box-shadow:var(--sombra-panel)">--sombra-panel</div></div></section>
<section><h2>Movimiento</h2><p><code>--duracion-rapida 150ms</code> · <code>--duracion-media 250ms</code> · <code>--curva cubic-bezier(0.2,0,0,1)</code>. Con movimiento reducido: sin pulsos ni transiciones.</p></section>
<section><h2>Componentes</h2><div class="comp">
<div class="tarjeta" style="padding:12px 14px"><p class="suave" style="margin:0">Inmuebles críticos</p><p class="num" style="font-size:30px;font-weight:700;margin:2px 0">88</p><p class="suave num" style="margin:0">de 910 · 711 personas</p></div>
<div class="tarjeta" style="padding:14px;width:320px"><p style="margin:0 0 8px;font-weight:600">¿Qué subió su puntaje?</p>
<div style="display:flex;justify-content:space-between"><span>A 12 m del cauce</span><span class="num">+18.4</span></div><div class="barra"><span class="c-amenaza" style="width:90%"></span></div>
<div style="display:flex;justify-content:space-between;margin-top:8px"><span>Materiales recuperados</span><span class="num">+9.1</span></div><div class="barra"><span class="c-vulnerabilidad_fisica" style="width:45%"></span></div></div>
<div style="display:flex;gap:8px;align-items:center"><button class="chip" aria-pressed="true">Todas</button><button class="chip" aria-pressed="false">Inundación</button><button class="chip" aria-pressed="false">Deslizamiento</button></div>
</div></section></main>"""
    css = """
.sys{max-width:1440px;padding:40px 56px}.sys h1{margin:0 0 6px;font-size:28px}
.sys section{margin-top:32px}.sys h2{font-size:14px;text-transform:uppercase;letter-spacing:.05em;color:var(--color-texto-suave);margin:0 0 12px}
.fila-sw{display:flex;flex-wrap:wrap;gap:16px}figure{margin:0;width:150px;font-size:12px}
.sw{height:64px;border-radius:var(--radio);border:1px solid var(--color-borde)}
.esp{display:flex;gap:24px;align-items:flex-end}.caja{background:#CBD5E1}
.comp{display:flex;gap:24px;align-items:flex-start}
"""
    return html("Sistema de diseño", css, cuerpo)


# ---------------------------------------------------------------- escribir

DESTINO.mkdir(parents=True, exist_ok=True)
(RAIZ / "design" / "system.html").write_text(system_html(), encoding="utf-8")
archivos = [
    ("01-mapa-al-centro.html", artboard_01(), "Mapa al centro",
     "Todo a la vista: indicadores, lista, mapa y explicación en una pantalla; denso, pide pantalla de 1440 px o más"),
    ("02-zonas-primero.html", artboard_02(), "Zonas primero",
     "Decide a escala de zona, como pide el plan; el detalle de cada inmueble queda a un clic más"),
    ("03-sala-de-monitoreo.html", artboard_03(), "Sala de monitoreo",
     "Impacta en la demo y cuenta la alerta por lluvia en vivo; menos denso y oscuro, peor para trabajo de oficina e impresión"),
]
for nombre, contenido, _, _ in archivos:
    (DESTINO / nombre).write_text(contenido, encoding="utf-8")
manifiesto = {
    "title": "Panel del funcionario",
    "brief": "Pantalla principal de Territorio Previene para el equipo de prevención del riesgo: dónde intervenir, con qué prioridad y por qué. Datos reales del motor (910 inmuebles, 14 zonas).",
    "artboards": [{"file": n, "title": t, "tradeoff": tr, "width": 1440, "height": 900} for n, _, t, tr in archivos],
}
(DESTINO / "design.json").write_text(json.dumps(manifiesto, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
for n, c, _, _ in archivos:
    print(f"{n}: {len(c) // 1024} KB")
