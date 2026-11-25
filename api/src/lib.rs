mod config;
mod routes;

pub use config::{Config, ConfigError};
pub use routes::router;

pub async fn migrate(db: &sqlx::PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(db).await
}
