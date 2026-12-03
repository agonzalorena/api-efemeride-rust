use chrono::Utc;
use chrono_tz::Tz;
use crate::{error::AppError, gemini, models::EfemerideDto, repository, state::AppState};

pub async fn get_last(state: &AppState) -> Result<EfemerideDto, AppError> {
    let tz: Tz = state.config.timezone.parse().expect("TIMEZONE inválida");
    let today = Utc::now().with_timezone(&tz).date_naive();

    if let Some(last) = repository::get_last(&state.pool).await? {
        if last.date == today {
            return Ok(last);
        }
    }

    let text = gemini::get_efemeride(state, today).await?;
    repository::insert(&state.pool, today, &text).await?;
    Ok(EfemerideDto { date: today, text })
}