use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ApiError;
use crate::state::{blank_to_none, current_user, require_membership, AppState};

#[derive(Serialize)]
pub struct ConstructionUpdateBody {
    pub id: Uuid,
    pub title: String,
    pub body: String,
    pub source_url: Option<String>,
    pub published_on: Option<NaiveDate>,
    pub channel: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct ConstructionUpdatesResponse {
    pub can_write: bool,
    pub updates: Vec<ConstructionUpdateBody>,
}

#[derive(Deserialize)]
pub struct ConstructionUpdateWrite {
    pub title: String,
    pub body: String,
    pub source_url: Option<String>,
    pub published_on: Option<NaiveDate>,
    pub channel: Option<String>,
}

#[derive(Serialize)]
pub struct BuildingRegPartBody {
    pub code: String,
    pub title: String,
    pub summary: String,
    pub note: Option<String>,
    pub note_updated_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct BuildingRegsResponse {
    pub can_write: bool,
    pub parts: Vec<BuildingRegPartBody>,
}

#[derive(Deserialize)]
pub struct BuildingRegNoteWrite {
    pub body: String,
}

pub async fn list_construction_updates(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ConstructionUpdatesResponse>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let member = require_membership(&state, user.id).await?;
    let rows = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            String,
            Option<String>,
            Option<NaiveDate>,
            String,
            DateTime<Utc>,
            DateTime<Utc>,
        ),
    >(
        "select id, title, body, source_url, published_on, channel, created_at, updated_at
         from construction_updates
         where workspace_id = $1
         order by published_on desc nulls last, created_at desc",
    )
    .bind(member.workspace_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(Json(ConstructionUpdatesResponse {
        can_write: member.role == "owner",
        updates: rows
            .into_iter()
            .map(|row| ConstructionUpdateBody {
                id: row.0,
                title: row.1,
                body: row.2,
                source_url: row.3,
                published_on: row.4,
                channel: row.5,
                created_at: row.6,
                updated_at: row.7,
            })
            .collect(),
    }))
}

pub async fn create_construction_update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ConstructionUpdateWrite>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let member = require_owner(&state, user.id).await?;
    let title = body.title.trim().to_string();
    let text = body.body.trim().to_string();
    if title.is_empty() || title.chars().count() > 160 {
        return Err(ApiError::invalid(
            "Give the update a title of 160 characters or fewer.",
        ));
    }
    if text.is_empty() || text.chars().count() > 8_000 {
        return Err(ApiError::invalid(
            "Write the update in 8,000 characters or fewer.",
        ));
    }
    let source = blank_to_none(body.source_url);
    if let Some(url) = &source {
        if !(url.starts_with("https://") || url.starts_with("http://")) || url.chars().count() > 400
        {
            return Err(ApiError::invalid(
                "The source link must be an http or https URL.",
            ));
        }
    }
    let channel = match body.channel.as_deref() {
        Some("design") => "design",
        Some("construction") | None => "construction",
        Some(_) => return Err(ApiError::invalid("Choose construction or design news.")),
    };
    let id = Uuid::now_v7();
    sqlx::query(
        "insert into construction_updates (
            id, workspace_id, title, body, source_url, published_on, channel, created_by
         ) values ($1,$2,$3,$4,$5,$6,$7,$8)",
    )
    .bind(id)
    .bind(member.workspace_id)
    .bind(title)
    .bind(text)
    .bind(source)
    .bind(body.published_on)
    .bind(channel)
    .bind(user.id)
    .execute(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn list_building_regs(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<BuildingRegsResponse>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let member = require_membership(&state, user.id).await?;
    let rows = sqlx::query_as::<
        _,
        (
            String,
            String,
            String,
            Option<String>,
            Option<DateTime<Utc>>,
        ),
    >(
        "select p.code, p.title, p.summary, n.body, n.updated_at
         from building_reg_parts p
         left join building_reg_notes n
           on n.part_code = p.code and n.workspace_id = $1
         order by p.sort_order",
    )
    .bind(member.workspace_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(Json(BuildingRegsResponse {
        can_write: member.role == "owner",
        parts: rows
            .into_iter()
            .map(|row| BuildingRegPartBody {
                code: row.0,
                title: row.1,
                summary: row.2,
                note: row.3,
                note_updated_at: row.4,
            })
            .collect(),
    }))
}

pub async fn save_building_reg_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(code): Path<String>,
    Json(body): Json<BuildingRegNoteWrite>,
) -> Result<StatusCode, ApiError> {
    let user = current_user(&state, &headers).await?;
    let member = require_owner(&state, user.id).await?;
    let code = code.trim().to_string();
    let exists: bool =
        sqlx::query_scalar("select exists(select 1 from building_reg_parts where code = $1)")
            .bind(&code)
            .fetch_one(&state.db)
            .await
            .map_err(|_| ApiError::database())?;
    if !exists {
        return Err(ApiError::not_found());
    }
    let text = body.body.trim().to_string();
    if text.is_empty() {
        sqlx::query("delete from building_reg_notes where workspace_id = $1 and part_code = $2")
            .bind(member.workspace_id)
            .bind(&code)
            .execute(&state.db)
            .await
            .map_err(|_| ApiError::database())?;
        return Ok(StatusCode::NO_CONTENT);
    }
    if text.chars().count() > 8_000 {
        return Err(ApiError::invalid(
            "Keep the note to 8,000 characters or fewer.",
        ));
    }
    sqlx::query(
        "insert into building_reg_notes (workspace_id, part_code, body, updated_by)
         values ($1,$2,$3,$4)
         on conflict (workspace_id, part_code)
         do update set body = excluded.body, updated_by = excluded.updated_by, updated_at = now()",
    )
    .bind(member.workspace_id)
    .bind(code)
    .bind(text)
    .bind(user.id)
    .execute(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(StatusCode::NO_CONTENT)
}

async fn require_owner(
    state: &AppState,
    user_id: Uuid,
) -> Result<crate::state::Membership, ApiError> {
    let member = require_membership(state, user_id).await?;
    if member.role == "owner" {
        Ok(member)
    } else {
        Err(ApiError::forbidden())
    }
}
