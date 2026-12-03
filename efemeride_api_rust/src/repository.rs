use sqlx::MySqlPool;
use chrono::NaiveDate;
use crate::models::EfemerideDto;

pub async fn get_last(pool: &MySqlPool) -> Result<Option<EfemerideDto>, sqlx::Error> {
    sqlx::query_as::<_, EfemerideDto>(
        "SELECT `date`, `text` FROM efemeride ORDER BY id DESC LIMIT 1",
    )
    .fetch_optional(pool)
    .await
}

pub async fn insert(pool: &MySqlPool, date: NaiveDate, text: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO efemeride (`date`, `text`) VALUES (?, ?)")
        .bind(date)
        .bind(text)
        .execute(pool)
        .await?;
    Ok(())
}