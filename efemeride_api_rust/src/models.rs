use chrono::{NaiveDate, NaiveDateTime};
use serde::Serialize;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct EfemerideDto {
    pub date: NaiveDate,
    pub text: String,
}

#[derive(Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub timestamp: NaiveDateTime,
    pub status: u16,
    pub results: T,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(results: T) -> Self {
        Self {
            timestamp: chrono::Local::now().naive_local(),
            status: 200,
            results,
        }
    }
}