# Arranque para el equipo (léelo completo, 10 minutos)

## 1. Accesos

- Repo: https://github.com/Rade-Studio/hkton-rade (pide al líder que te agregue como colaborador).
- Memoria compartida: sigue `docs/guia-engram.md` con el token que te llega por mensaje privado.

## 2. Preparar tu máquina

```bash
# Rust 1.99+, Node 24.11+, Git y compilador de C (build-essential en Linux)
rustup update
curl -fsSL https://laravel.com/install.sh | sh     # CLI de Laravel (nuevo, no el de Composer)
laravel --version                                   # debe empezar con "Laravel CLI"

git clone git@github.com:Rade-Studio/hkton-rade.git
cd hkton-rade/app
cp .env.example .env
```

En `app/.env` cambia estas dos líneas (usamos SQLite, sin servidor de base de datos):

```ini
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

Después:

```bash
mkdir -p storage/app
laravel key:generate     # si APP_KEY quedó vacío
npm install
laravel migrate
laravel dev              # http://127.0.0.1:8000  (y /up debe responder 200)
```

## 3. Abrir tu agente de IA

Ábrelo desde la **raíz del repo**. Lee `AGENTS.md` (plan, reglas, privacidad) y, dentro de `app/`, `app/AGENTS.md` con las skills de Laravel Rust en `app/.agents/skills/`.
Primer mensaje sugerido para tu agente:

> Lee AGENTS.md, docs/arquitectura-y-equipo.md y app/AGENTS.md. Soy <dev1|dev2>. Resume mi parte del reparto y propón los primeros 3 PRs pequeños.

## 4. Tu parte

### hkton-dev1 — Backend y despliegue
1. Login con dos roles (`funcionario`, `publico`) — skill `auth-and-authorization`.
2. Endpoints del contrato (`docs/arquitectura-y-equipo.md`): `/api/inmuebles` (solo funcionario), `/api/zonas.geojson` (público, solo agregados), `/api/plan`, `/api/indicadores`, `/api/calidad`. Mientras el motor se conecta, sirve los archivos de `salidas/`.
3. **Hoy a mediodía**: app desplegada en Coolify con URL pública (Dockerfile en la raíz).
4. Correo (Resend) y SMS (Telnyx) con `MAIL_MAILER=log` / `SMS_SENDER=log` hasta tener llaves; respetar `acepta_notificaciones`.
5. Tarea programada: lluvia horaria vs. umbral de la zona → alerta (repetición de septiembre 2026).

### hkton-dev2 — Frontend y experiencia
1. Mapa con MapLibre GL (mapa base OpenFreeMap, sin cuenta): zonas alta/media, cauces, puntos por nivel.
2. Lista priorizada con filtros (localidad, barrio, zona, tipo de amenaza).
3. Panel del inmueble con barras de `aportes` («qué subió su puntaje»).
4. Cortina antes/después del plan y contadores de la meta de reducción.
5. Vista pública solo con agregados; ficha imprimible para la familia.
Trabaja con los JSON de `salidas/` como datos de ejemplo desde el primer minuto.

## 5. Reglas rápidas

- Rama propia + PR; el líder aprueba. Nada directo a `main`.
- Nunca subas `.env`, llaves ni tokens.
- Vista pública: solo agregados. Mensajes a hogares: solo con `acepta_notificaciones = True`.
- Decisiones importantes → memoria compartida (`engram save ... --project hkton-rade`).
