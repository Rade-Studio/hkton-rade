# Guía: conectar la memoria compartida (Engram) — proyecto `hkton-rade`

La memoria del equipo vive en Engram Cloud de RADE: `https://engram.radestudio.org`.
Cada integrante tiene **su propio usuario y token**, con acceso **solo** al proyecto `hkton-rade`.

| Usuario | Para |
|---|---|
| `ahernand53` | líder |
| `hkton-dev1` | compañero 1 |
| `hkton-dev2` | compañero 2 |

> El token te llega por mensaje privado. **Nunca** lo pegues en el repo, en un issue ni en el chat del equipo.
> Si se filtra, avisa al líder: se revoca y se emite otro en segundos.

## 1. Instalar Engram (v3.7 o superior)

macOS / Linux:

```bash
brew install gentleman-programming/tap/engram
engram version
```

Windows (o sin Homebrew), con Go instalado:

```bash
go install github.com/Gentleman-Programming/engram/v3/cmd/engram@latest
```

## 2. Configurar el servidor y tu token

```bash
engram cloud config --server https://engram.radestudio.org
```

Agrega el token a tu shell (`~/.bashrc`, `~/.zshrc` o `~/.config/fish/config.fish`):

```bash
# bash / zsh
export ENGRAM_CLOUD_TOKEN="egc_live_...tu_token..."
export ENGRAM_CLOUD_SERVER="https://engram.radestudio.org"
export ENGRAM_CLOUD_AUTOSYNC=1
```

```fish
# fish
set -gx ENGRAM_CLOUD_TOKEN "egc_live_...tu_token..."
set -gx ENGRAM_CLOUD_SERVER "https://engram.radestudio.org"
set -gx ENGRAM_CLOUD_AUTOSYNC 1
```

Abre una terminal nueva y verifica:

```bash
engram cloud status        # debe decir: Auth status: ready
```

## 3. Clonar el repo e inscribir el proyecto

```bash
git clone git@github.com:Rade-Studio/hkton-rade.git
cd hkton-rade
cat .engram/config.json    # {"project_name": "hkton-rade"}  -> no lo cambies
engram cloud enroll hkton-rade
engram sync --cloud --project hkton-rade          # baja lo que ya guardó el equipo
engram sync --cloud --status --project hkton-rade # Remote chunks >= 1
```

## 4. Conectar tu agente de IA

```bash
engram setup claude-code    # o: opencode, cursor, codex, gemini-cli, vscode-copilot, pi ...
```

Abre el agente **desde la carpeta del repo**: así resuelve el proyecto `hkton-rade` por `.engram/config.json`.
Como `ENGRAM_CLOUD_AUTOSYNC=1` está en tu entorno, lo que guarde el agente se sube solo y lo del equipo baja solo.

Si tu agente no hereda las variables del shell, agrégalas en la configuración MCP del agente (`env` del servidor `engram`).

## 5. Uso diario

```bash
engram context hkton-rade                       # qué ha pasado
engram search "modelo de riesgo" --project hkton-rade
engram save "Título corto" "Qué / Por qué / Dónde" --project hkton-rade --type decision
engram sync --cloud --project hkton-rade        # forzar sincronización
```

Convenciones del equipo:

- Memorias compartidas **en español**, `scope: project`.
- Guarda: decisiones (pesos del modelo, reglas del plan), bugs resueltos, contratos de API, trucos de despliegue.
- No guardes: tokens, contraseñas, teléfonos o correos reales.

## Problemas comunes

| Mensaje | Qué hacer |
|---|---|
| `auth_required` | Token mal copiado o no exportado. Revisa `echo $ENGRAM_CLOUD_TOKEN` (no lo compartas). |
| `policy_forbidden` | Estás sincronizando otro proyecto. Usa `--project hkton-rade`. |
| `blocked_unenrolled` | Falta `engram cloud enroll hkton-rade`. |
| El agente guarda en otro proyecto | Abre el agente desde la raíz del repo; `engram` usa `.engram/config.json`. |
