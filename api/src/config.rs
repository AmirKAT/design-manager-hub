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
    pub app_url: String,
    pub bootstrap_email: Option<String>,
    pub bootstrap_password: Option<String>,
    pub resend_api_key: Option<String>,
    pub email_from: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url = database_url_from_env(|key| std::env::var(key).ok())?;
        let bind_addr = bind_addr_from_env(
            std::env::var("BIND_ADDR").ok().as_deref(),
            std::env::var("PORT").ok().as_deref(),
        )?;

        let cors_origin =
            std::env::var("CORS_ORIGIN").unwrap_or_else(|_| "http://localhost:3000".into());
        if cors_origin.is_empty() {
            return Err(ConfigError::new("CORS_ORIGIN is empty"));
        }

        let app_url = std::env::var("APP_URL").unwrap_or_else(|_| "http://localhost:3000".into());
        if app_url.is_empty() {
            return Err(ConfigError::new("APP_URL is empty"));
        }

        Ok(Self {
            database_url,
            bind_addr,
            cors_origin,
            app_url: app_url.trim_end_matches('/').to_string(),
            bootstrap_email: optional_env("BOOTSTRAP_OWNER_EMAIL")
                .map(|email| email.to_lowercase()),
            bootstrap_password: optional_env("BOOTSTRAP_OWNER_PASSWORD"),
            resend_api_key: optional_env("RESEND_API_KEY"),
            email_from: optional_env("EMAIL_FROM"),
        })
    }
}

fn optional_env(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

const DATABASE_URL_KEYS: [&str; 3] = [
    "DATABASE_URL_UNPOOLED",
    "POSTGRES_URL_NON_POOLING",
    "DATABASE_URL",
];

fn database_url_from_env(lookup: impl Fn(&str) -> Option<String>) -> Result<String, ConfigError> {
    for key in DATABASE_URL_KEYS {
        if let Some(value) = lookup(key) {
            if !value.is_empty() {
                return Ok(without_channel_binding(&value));
            }
        }
    }
    Err(ConfigError::new(
        "DATABASE_URL is required (a direct Postgres URL, not a pooled one)",
    ))
}

fn without_channel_binding(url: &str) -> String {
    let Some((base, query)) = url.split_once('?') else {
        return url.to_string();
    };
    let kept: Vec<&str> = query
        .split('&')
        .filter(|part| !part.is_empty() && !part.starts_with("channel_binding="))
        .collect();
    if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    }
}

fn bind_addr_from_env(
    bind_addr: Option<&str>,
    port: Option<&str>,
) -> Result<SocketAddr, ConfigError> {
    if let Some(value) = bind_addr.filter(|value| !value.is_empty()) {
        return value
            .parse()
            .map_err(|_| ConfigError::new("BIND_ADDR is not a valid socket address"));
    }

    if let Some(port) = port.filter(|value| !value.is_empty()) {
        return format!("0.0.0.0:{port}")
            .parse()
            .map_err(|_| ConfigError::new("PORT is not a valid port"));
    }

    "127.0.0.1:8080"
        .parse()
        .map_err(|_| ConfigError::new("default bind address is invalid"))
}

#[cfg(test)]
mod tests {
    use super::{bind_addr_from_env, database_url_from_env, without_channel_binding};

    #[test]
    fn bind_address_prefers_bind_addr_then_port() {
        let explicit = bind_addr_from_env(Some("127.0.0.1:8080"), Some("3000")).unwrap();
        assert_eq!(explicit.to_string(), "127.0.0.1:8080");

        let from_port = bind_addr_from_env(None, Some("3000")).unwrap();
        assert_eq!(from_port.to_string(), "0.0.0.0:3000");

        let default_addr = bind_addr_from_env(None, None).unwrap();
        assert_eq!(default_addr.to_string(), "127.0.0.1:8080");
    }

    #[test]
    fn database_url_prefers_a_direct_connection_and_drops_channel_binding() {
        let url = database_url_from_env(|key| match key {
            "DATABASE_URL_UNPOOLED" => {
                Some("postgres://db.example/dmh?sslmode=require&channel_binding=require".into())
            }
            "DATABASE_URL" => Some("postgres://pooler.example/dmh".into()),
            _ => None,
        })
        .unwrap();

        assert_eq!(url, "postgres://db.example/dmh?sslmode=require");
        assert_eq!(
            without_channel_binding("postgres://db.example/dmh"),
            "postgres://db.example/dmh"
        );
    }
}
