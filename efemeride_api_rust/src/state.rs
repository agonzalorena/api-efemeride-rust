use sqlx::MySqlPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub http: reqwest::Client,
    pub config: Arc<crate::config::Config>,
}