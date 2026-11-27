use axum::body::Body;
use axum::http::{Request, StatusCode};
use dmh_api::{router, AppState};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tower::ServiceExt;

fn test_state(db: PgPool) -> AppState {
    AppState {
        db,
        app_url: "http://localhost:3000".into(),
        cors_origin: "http://localhost:3000".into(),
        bootstrap_email: None,
        bootstrap_password: None,
        resend_api_key: None,
        email_from: None,
        http: reqwest::Client::new(),
    }
}

#[tokio::test]
async fn health_is_ok_without_touching_the_database() {
    let db = PgPoolOptions::new()
        .connect_lazy("postgres://dmh:dmh@127.0.0.1:1/unused")
        .unwrap();
    let app = router(test_state(db)).unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn ready_reports_the_database() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let db = PgPoolOptions::new().connect(&url).await.unwrap();
    let app = router(test_state(db)).unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["status"], "ok");
    assert_eq!(body["database"], "ok");
}

#[tokio::test]
async fn ready_is_unavailable_when_the_database_rejects_the_pool() {
    let db = PgPoolOptions::new()
        .connect_lazy("postgres://dmh:wrong-password@127.0.0.1:5432/dmh_test")
        .unwrap();
    let app = router(test_state(db)).unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/ready")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["status"], "unavailable");
    assert_eq!(body["database"], "unavailable");
}
