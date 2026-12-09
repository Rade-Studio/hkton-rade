# Territorio Previene: un solo binario (Laravel Rust + motor de riesgo) para Coolify.
# Contexto de build: raíz del repo.

FROM rust:1.99-bookworm AS build
RUN curl -fsSL https://deb.nodesource.com/setup_24.x | bash - \
    && apt-get install -y --no-install-recommends nodejs \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY crates crates
COPY app app
WORKDIR /src/app
RUN npm ci && npm run build
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /src/app/target/release/app ./app
COPY --from=build /src/app/public ./public
COPY --from=build /src/app/resources/views ./resources/views
COPY docs/sample_datos_reto_prevencion ./datos
RUN mkdir -p storage/app storage/logs

ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    DB_CONNECTION=sqlite \
    DATABASE_URL="sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal" \
    RIESGO_DATOS=/app/datos

# En Coolify: montar un volumen persistente en /app/storage/app (base de datos SQLite)
# y definir APP_KEY, APP_URL (OBLIGATORIO: en producción solo se atiende el host de APP_URL,
# los demás reciben 400) y las llaves de correo/SMS como variables de entorno.
VOLUME ["/app/storage/app"]
EXPOSE 8000
HEALTHCHECK --interval=15s --timeout=3s --start-period=20s CMD curl -fsS http://127.0.0.1:8000/up || exit 1
CMD ["sh", "-c", "./app migrate --force && exec ./app"]
