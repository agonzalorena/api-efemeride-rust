use chrono::{Datelike, NaiveDate};
use serde_json::{json, Value};
use crate::{error::AppError, state::AppState};

pub async fn get_efemeride(state: &AppState, date: NaiveDate) -> Result<String, AppError> {
    let prompt = format!(
        "Dame la efeméride más reciente o la más relevante del día {} mes {}. Responde 
        únicamente con el texto de la efeméride en este formato: [día de mes]: [efeméride],
        [breve explicacion]. No agregues introducciones, saludos ni explicaciones, solo la efeméride, 
        la breve explicacion debe tener como maximo 500 caracteres.", date.day(), date.month()
    );
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
        state.config.gemini_model
    );
    let body = json!({ "contents": [{ "role": "user", "parts": [{ "text": prompt }] }] });

    let resp = state
        .http
        .post(url)
        .header("x-goog-api-key", &state.config.gemini_api_key)
        .json(&body)
        .send()
        .await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let err_body = resp.text().await.unwrap_or_default();
        tracing::error!("Gemini {status}: {err_body}");
        return Err(AppError::BadRequest(format!("Gemini devolvió {status}")));
    }

    let v: Value = resp.json().await?;
    let text = v["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or_else(|| AppError::BadRequest("Respuesta de Gemini sin texto".into()))?;

    Ok(clean_text(text))
}

fn clean_text(s: &str) -> String {
    s.replace("**", "")
        .trim_start_matches(|c: char| matches!(c, '#' | '*' | '-') || c.is_whitespace())
        .trim()
        .to_string()
}