mod actions;
mod attention;
mod auth;
mod config;
mod error;
mod projects;
mod records;
mod reference;
mod routes;
mod state;

pub use config::{Config, ConfigError};
pub use routes::router;
pub use state::{hash_password, hash_token, AppState};

pub async fn migrate(db: &sqlx::PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(db).await
}
