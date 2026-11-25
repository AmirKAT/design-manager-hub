use std::net::SocketAddr;

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ConfigError(String);

impl ConfigError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind_addr: SocketAddr,
    pub cors_origin: String,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url = std::env::var("DATABASE_URL")
            .map_err(|_| ConfigError::new("DATABASE_URL is required"))?;
        if database_url.is_empty() {
            return Err(ConfigError::new("DATABASE_URL is required"));
        }

        let bind_addr = std::env::var("BIND_ADDR")
            .unwrap_or_else(|_| "127.0.0.1:8080".into())
            .parse()
            .map_err(|_| ConfigError::new("BIND_ADDR is not a valid socket address"))?;

        let cors_origin =
            std::env::var("CORS_ORIGIN").unwrap_or_else(|_| "http://localhost:3000".into());
        if cors_origin.is_empty() {
            return Err(ConfigError::new("CORS_ORIGIN is empty"));
        }

        Ok(Self {
            database_url,
            bind_addr,
            cors_origin,
        })
    }
}
