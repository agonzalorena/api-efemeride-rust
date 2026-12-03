use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub gemini_api_key: String,
    pub gemini_model: String,
    pub timezone: String,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: required("DATABASE_URL"),
            gemini_api_key: required("GEMINI_API_KEY"),
            gemini_model: required("GEMINI_API_MODEL"),
            timezone: env::var("TIMEZONE")
                .unwrap_or_else(|_| "America/Argentina/Buenos_Aires".to_string()),
            port: env::var("PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8083),
        }
    }
}

fn required(key: &str) -> String {
    env::var(key).unwrap_or_else(|_| panic!("Falta la variable de entorno {key}"))
}