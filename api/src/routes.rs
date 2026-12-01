use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderValue, Method};
use axum::routing::{get, post};
use axum::Router;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;

use crate::actions::{
    create_action, create_comment, link_document, list_documents, list_project_actions,
    list_workspace_actions, update_action, update_document, upload_action_document,
    upload_document,
};
use crate::auth::{
    create_invitation, create_session, get_workspace, logout, me, password_login,
    request_magic_link, update_workspace,
};
use crate::config::ConfigError;
use crate::projects::{
    archive_project, create_project, portfolio, project_overview, restore_project, update_project,
};
use crate::records::{
    create_condition, create_milestone, create_note, create_submission, delete_note,
    download_document, import_csv, import_notes, list_activity, list_conditions, list_notes,
    programme, update_condition, update_milestone, upload_evidence, upload_programme,
};
use crate::reference::{
    create_construction_update, list_building_regs, list_construction_updates,
    save_building_reg_note,
};
use crate::state::AppState;

pub fn router(state: AppState) -> Result<Router, ConfigError> {
    let origin: HeaderValue = state
        .cors_origin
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
        .route("/api/v1/auth/magic-link", post(request_magic_link))
        .route("/api/v1/auth/password", post(password_login))
        .route("/api/v1/auth/session", post(create_session).delete(logout))
        .route("/api/v1/me", get(me))
        .route(
            "/api/v1/workspace",
            get(get_workspace).patch(update_workspace),
        )
        .route("/api/v1/invitations", post(create_invitation))
        .route("/api/v1/actions", get(list_workspace_actions))
        .route(
            "/api/v1/construction-updates",
            get(list_construction_updates).post(create_construction_update),
        )
        .route("/api/v1/building-regulations", get(list_building_regs))
        .route(
            "/api/v1/building-regulations/{code}",
            axum::routing::patch(save_building_reg_note),
        )
        .route("/api/v1/portfolio", get(portfolio))
        .route("/api/v1/projects", post(create_project))
        .route(
            "/api/v1/projects/{id}",
            get(project_overview).patch(update_project),
        )
        .route("/api/v1/projects/{id}/archive", post(archive_project))
        .route("/api/v1/projects/{id}/restore", post(restore_project))
        .route(
            "/api/v1/projects/{id}/programme",
            get(programme).post(upload_programme),
        )
        .route("/api/v1/projects/{id}/milestones", post(create_milestone))
        .route(
            "/api/v1/projects/{id}/milestones/{milestone_id}",
            axum::routing::patch(update_milestone),
        )
        .route(
            "/api/v1/projects/{id}/conditions",
            get(list_conditions).post(create_condition),
        )
        .route(
            "/api/v1/projects/{id}/conditions/{condition_id}",
            axum::routing::patch(update_condition),
        )
        .route(
            "/api/v1/projects/{id}/conditions/{condition_id}/submissions",
            post(create_submission),
        )
        .route(
            "/api/v1/projects/{id}/conditions/{condition_id}/evidence",
            post(upload_evidence),
        )
        .route(
            "/api/v1/projects/{id}/notes",
            get(list_notes).post(create_note),
        )
        .route("/api/v1/projects/{id}/notes/import", post(import_notes))
        .route(
            "/api/v1/projects/{id}/notes/{note_id}",
            axum::routing::delete(delete_note),
        )
        .route("/api/v1/projects/{id}/activity", get(list_activity))
        .route(
            "/api/v1/projects/{id}/actions",
            get(list_project_actions).post(create_action),
        )
        .route(
            "/api/v1/projects/{id}/actions/{action_id}",
            axum::routing::patch(update_action),
        )
        .route(
            "/api/v1/projects/{id}/actions/{action_id}/comments",
            post(create_comment),
        )
        .route(
            "/api/v1/projects/{id}/actions/{action_id}/documents",
            post(upload_action_document),
        )
        .route(
            "/api/v1/projects/{id}/documents",
            get(list_documents).post(upload_document),
        )
        .route(
            "/api/v1/projects/{id}/documents/{document_id}",
            axum::routing::patch(update_document),
        )
        .route(
            "/api/v1/projects/{id}/documents/{document_id}/links",
            post(link_document),
        )
        .route("/api/v1/projects/{id}/imports", post(import_csv))
        .route("/api/v1/documents/{id}", get(download_document))
        .layer(DefaultBodyLimit::max(16 * 1024 * 1024))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state))
}

async fn health() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({ "status": "ok" }))
}

async fn ready(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> (axum::http::StatusCode, axum::Json<serde_json::Value>) {
    match sqlx::query("SELECT 1").fetch_one(&state.db).await {
        Ok(_) => (
            axum::http::StatusCode::OK,
            axum::Json(serde_json::json!({ "status": "ok", "database": "ok" })),
        ),
        Err(_) => {
            tracing::warn!("readiness check failed");
            (
                axum::http::StatusCode::SERVICE_UNAVAILABLE,
                axum::Json(
                    serde_json::json!({ "status": "unavailable", "database": "unavailable" }),
                ),
            )
        }
    }
}
