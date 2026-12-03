use axum::{extract::{Path, State}, routing::get, Json, Router};
use crate::{error::AppError, models::*, service, state::AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/efemeride/last", get(get_last))
        .route("/api/efemeride/{input}", get(not_found)) // en axum 0.7 es ":input"
}

async fn get_last(State(s): State<AppState>) -> Result<Json<ApiResponse<EfemerideDto>>, AppError> {
    Ok(Json(ApiResponse::ok(service::get_last(&s).await?)))
}

async fn not_found(Path(_input): Path<String>) -> Result<(), AppError> {
    Err(AppError::NotFound)
}