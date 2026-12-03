mod config;
mod error;
mod gemini;
mod models;
mod repository;
mod routes;
mod scheduler;
mod service;
mod state;

use std::sync::Arc;

use sqlx::MySqlPool;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::EnvFilter;

use crate::{config::Config, state::AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Variables de entorno y logs
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // 2. Config
    let config = Config::from_env();
    let addr = format!("0.0.0.0:{}", config.port);

    // 3. Base de datos + migraciones
    let pool = MySqlPool::connect(&config.database_url).await?;
    sqlx::migrate!().run(&pool).await?;

    // 4. Estado compartido
    let state = AppState {
        pool,
        http: reqwest::Client::new(),
        config: Arc::new(config),
    };

    // 5. Job diario de medianoche
    scheduler::start(state.clone()).await?;

    // 6. Router + middlewares
    let app = routes::router()
        .layer(CorsLayer::permissive()) // ajustalo según tu CorsConfig de Java
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    // 7. Servidor
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Escuchando en {addr}");
    axum::serve(listener, app).await?;

    Ok(())
}