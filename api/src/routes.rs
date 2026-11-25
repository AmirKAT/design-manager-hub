use axum::extract::State;
use axum::http::{HeaderValue, Method, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use sqlx::PgPool;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::config::ConfigError;

#[derive(Clone)]
pub struct AppState {
    db: PgPool,
}

#[derive(Serialize)]
struct HealthBody<'a> {
    status: &'a str,
}

#[derive(Serialize)]
struct ReadyBody<'a> {
    status: &'a str,
    database: &'a str,
}

pub fn router(db: PgPool, cors_origin: &str) -> Result<Router, ConfigError> {
    let origin: HeaderValue = cors_origin
        .parse()
        .map_err(|_| ConfigError::new("CORS_ORIGIN is not a valid header value"))?;

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::exact(origin))
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([axum::http::header::CONTENT_TYPE])
        .allow_credentials(true);

    Ok(Router::new()
        .route("/api/v1/health", get(health))
        .route("/api/v1/ready", get(ready))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(AppState { db }))
}

async fn health() -> Json<HealthBody<'static>> {
    Json(HealthBody { status: "ok" })
}

async fn ready(State(state): State<AppState>) -> (StatusCode, Json<ReadyBody<'static>>) {
    match sqlx::query("SELECT 1").fetch_one(&state.db).await {
        Ok(_) => (
            StatusCode::OK,
            Json(ReadyBody {
                status: "ok",
                database: "ok",
            }),
        ),
        Err(_) => {
            tracing::warn!("readiness check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ReadyBody {
                    status: "unavailable",
                    database: "unavailable",
                }),
            )
        }
    }
}
