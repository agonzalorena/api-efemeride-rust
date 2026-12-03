# api-efemeride-rust

API REST que genera y sirve la efeméride del día usando la API de Gemini,
guardándola en MariaDB. Es la migración a Rust de mi
[versión original en Spring Boot](https://github.com/agonzalorena/api-efemeride),
corriendo en una Raspberry Pi 5.

## Stack

Rust · axum · tokio · sqlx (MariaDB) · reqwest · tokio-cron-scheduler · Docker

## Cómo funciona

- `GET /api/efemeride/last` devuelve la efeméride de hoy. Si todavía no existe
  en la base, la pide a Gemini, la guarda y la devuelve (lazy read-through).
- Un job a las 00:00 (America/Argentina/Buenos_Aires) la genera de forma
  proactiva.
- Si Gemini responde con errores transitorios (429/5xx), reintenta con backoff
  exponencial.
- Cualquier otra ruta bajo `/api/efemeride/*` responde 404.

### Ejemplo de respuesta

```json
{
  "timestamp": "2026-12-03T20:12:50",
  "status": 200,
  "results": {
    "date": "2026-12-03",
    "text": "<texto de la efeméride>"
  }
}
```

## Estructura

```
src/
├── main.rs         # arranque: config, pool, migraciones, router, scheduler
├── config.rs       # variables de entorno
├── state.rs        # estado compartido (pool, cliente HTTP, config)
├── routes.rs       # endpoints
├── service.rs      # lógica de negocio
├── repository.rs   # queries sqlx
├── gemini.rs       # cliente de Gemini + reintentos
├── scheduler.rs    # job diario
├── error.rs        # AppError -> respuestas HTTP
└── models.rs       # DTO y envoltorio ApiResponse
migrations/         # SQL versionado, embebido en el binario al compilar
```

## Configuración

Copiá `.env.example` a `.env`:

| Variable           | Descripción                      | Default                          |
| ------------------ | -------------------------------- | -------------------------------- |
| `DATABASE_URL`     | `mysql://user:pass@host:3306/db` | —                                |
| `GEMINI_API_KEY`   | API key de Google AI             | —                                |
| `GEMINI_API_MODEL` | Modelo de Gemini a usar          | —                                |
| `TIMEZONE`         | Zona horaria del job y de "hoy"  | `America/Argentina/Buenos_Aires` |
| `PORT`             | Puerto HTTP                      | `8080`                           |
| `RUST_LOG`         | Nivel de logs                    | —                                |

## Spring Boot vs Rust

Misma API, mismo hardware (Raspberry Pi 5), medido con `docker stats` en reposo:

|                         | Spring Boot (sin ajustar) | Spring Boot (JVM ajustada) | Rust     |
| ----------------------- | ------------------------- | -------------------------- | -------- |
| RAM                     | ~400 MiB                  | ~200 MiB                   | ~3.5 MiB |
| Procesos/threads (PIDs) | 47                        | 37                         | 5        |
| Tamaño de imagen        | 544MB                     | 544MB                      | 49.6MB   |

La versión ajustada usa `-XX:MaxRAMPercentage=60 -XX:+UseSerialGC -Xss512k`
con un límite de 256 MiB.

> Nota: son mediciones en reposo, no un benchmark bajo carga.
