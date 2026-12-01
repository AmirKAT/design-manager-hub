use axum::extract::{Multipart, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ApiError;
use crate::records::{sanitize_filename, validate_file};
use crate::state::{
    blank_to_none, current_user, project_access, record_activity, require_membership,
    require_write, AppState,
};

#[derive(Clone, Serialize)]
pub struct CommentBody {
    pub id: Uuid,
    pub body: String,
    pub author_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Serialize)]
pub struct HistoryBody {
    pub summary: String,
    pub actor_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Serialize)]
pub struct LinkedDocument {
    pub id: Uuid,
    pub filename: String,
    pub category: Option<String>,
    pub revision: Option<String>,
}

#[derive(Serialize)]
pub struct ActionBody {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub description: String,
    pub responsible_label: Option<String>,
    pub due_on: Option<NaiveDate>,
    pub priority: String,
    pub status: String,
    pub note_id: Option<Uuid>,
    pub milestone_id: Option<Uuid>,
    pub condition_id: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
    pub can_write: bool,
    pub comments: Vec<CommentBody>,
    pub history: Vec<HistoryBody>,
    pub documents: Vec<LinkedDocument>,
}

#[derive(Serialize)]
pub struct ActionsResponse {
    pub today: NaiveDate,
    pub actions: Vec<ActionBody>,
}

#[derive(Deserialize)]
pub struct ActionWrite {
    pub description: String,
    pub responsible_label: Option<String>,
    pub due_on: Option<NaiveDate>,
    pub priority: Option<String>,
    pub status: Option<String>,
    pub note_id: Option<Uuid>,
    pub milestone_id: Option<Uuid>,
    pub condition_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct CommentWrite {
    pub body: String,
}

#[derive(Deserialize)]
pub struct DocumentQuery {
    pub q: Option<String>,
}

#[derive(Serialize)]
pub struct DocumentBody {
    pub id: Uuid,
    pub filename: String,
    pub category: Option<String>,
    pub revision: Option<String>,
    pub content_type: String,
    pub byte_size: i32,
    pub created_at: DateTime<Utc>,
    pub links: Vec<DocumentLinkBody>,
}

#[derive(Serialize)]
pub struct DocumentLinkBody {
    pub target_type: String,
    pub target_id: Uuid,
}

#[derive(Deserialize)]
pub struct DocumentWrite {
    pub category: Option<String>,
    pub revision: Option<String>,
}

#[derive(Deserialize)]
pub struct LinkWrite {
    pub target_type: String,
    pub target_id: Uuid,
}

pub async fn list_actions(
    State(state): State<AppState>,
    headers: HeaderMap,
    project_id: Option<Uuid>,
) -> Result<Json<ActionsResponse>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let member = require_membership(&state, user.id).await?;
    if let Some(project_id) = project_id {
        project_access(&state, user.id, project_id).await?;
    }
    let today = crate::state::workspace_today(&state.db, &member.timezone).await?;
    let rows = sqlx::query_as::<
        _,
        (
            Uuid,
            Uuid,
            String,
            String,
            Option<String>,
            Option<NaiveDate>,
            String,
            String,
            Option<Uuid>,
            Option<Uuid>,
            Option<Uuid>,
            DateTime<Utc>,
            bool,
        ),
    >(
        "select a.id, a.project_id, p.name, a.description, a.responsible_label, a.due_on,
                a.priority, a.status, a.note_id, a.milestone_id, a.condition_id, a.updated_at,
                ($3 or exists (
                  select 1 from project_members m
                  where m.project_id = a.project_id and m.user_id = $4 and m.role = 'editor'
                ))
         from actions a
         join projects p on p.id = a.project_id
         where a.workspace_id = $1
           and ($2::uuid is null or a.project_id = $2)
           and (
             $3
             or exists (
               select 1 from project_members m
               where m.project_id = a.project_id and m.user_id = $4
             )
           )
         order by a.due_on nulls last, a.updated_at desc",
    )
    .bind(member.workspace_id)
    .bind(project_id)
    .bind(member.role == "owner")
    .bind(user.id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let ids: Vec<Uuid> = rows.iter().map(|row| row.0).collect();
    let comments = load_comments(&state, &ids).await?;
    let history = load_history(&state, &ids).await?;
    let documents = load_action_documents(&state, &ids).await?;
    Ok(Json(ActionsResponse {
        today,
        actions: rows
            .into_iter()
            .map(|row| ActionBody {
                comments: comments
                    .iter()
                    .filter(|item| item.0 == row.0)
                    .map(|(_, comment)| comment.clone())
                    .collect(),
                history: history
                    .iter()
                    .filter(|item| item.0 == row.0)
                    .map(|(_, item)| item.clone())
                    .collect(),
                documents: documents
                    .iter()
                    .filter(|item| item.0 == row.0)
                    .map(|(_, item)| item.clone())
                    .collect(),
                id: row.0,
                project_id: row.1,
                project_name: row.2,
                description: row.3,
                responsible_label: row.4,
                due_on: row.5,
                priority: row.6,
                status: row.7,
                note_id: row.8,
                milestone_id: row.9,
                condition_id: row.10,
                updated_at: row.11,
                can_write: row.12,
            })
            .collect(),
    }))
}

pub async fn list_project_actions(
    state: State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ActionsResponse>, ApiError> {
    list_actions(state, headers, Some(project_id)).await
}

pub async fn list_workspace_actions(
    state: State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ActionsResponse>, ApiError> {
    list_actions(state, headers, None).await
}

pub async fn create_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
    Json(body): Json<ActionWrite>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let (description, priority, status) = validate_action(&body)?;
    ensure_links(
        &state,
        access.workspace_id,
        project_id,
        body.note_id,
        body.milestone_id,
        body.condition_id,
    )
    .await?;
    let id = Uuid::now_v7();
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into actions (
            id, workspace_id, project_id, description, responsible_label, due_on, priority,
            status, note_id, milestone_id, condition_id, created_by
         ) values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)",
    )
    .bind(id)
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(&description)
    .bind(blank_to_none(body.responsible_label))
    .bind(body.due_on)
    .bind(&priority)
    .bind(&status)
    .bind(body.note_id)
    .bind(body.milestone_id)
    .bind(body.condition_id)
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        &format!("Added action {description}."),
        "action",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn update_action(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, id)): Path<(Uuid, Uuid)>,
    Json(body): Json<ActionWrite>,
) -> Result<StatusCode, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let (description, priority, status) = validate_action(&body)?;
    ensure_links(
        &state,
        access.workspace_id,
        project_id,
        body.note_id,
        body.milestone_id,
        body.condition_id,
    )
    .await?;
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    let updated = sqlx::query(
        "update actions set
            description = $3, responsible_label = $4, due_on = $5, priority = $6, status = $7,
            note_id = $8, milestone_id = $9, condition_id = $10
         where id = $1 and project_id = $2",
    )
    .bind(id)
    .bind(project_id)
    .bind(&description)
    .bind(blank_to_none(body.responsible_label))
    .bind(body.due_on)
    .bind(&priority)
    .bind(&status)
    .bind(body.note_id)
    .bind(body.milestone_id)
    .bind(body.condition_id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        &format!("Updated action {description}."),
        "action",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_comment(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, action_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<CommentWrite>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let text = body.body.trim().to_string();
    if text.is_empty() {
        return Err(ApiError::invalid("The comment needs some text."));
    }
    let exists: bool = sqlx::query_scalar(
        "select exists(select 1 from actions where id = $1 and project_id = $2)",
    )
    .bind(action_id)
    .bind(project_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    if !exists {
        return Err(ApiError::not_found());
    }
    let id = Uuid::now_v7();
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into action_comments (id, workspace_id, project_id, action_id, body, created_by)
         values ($1,$2,$3,$4,$5,$6)",
    )
    .bind(id)
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(action_id)
    .bind(&text)
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        "Commented on an action.",
        "action",
        Some(action_id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn upload_action_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, action_id)): Path<(Uuid, Uuid)>,
    multipart: Multipart,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let exists: bool = sqlx::query_scalar(
        "select exists(select 1 from actions where id = $1 and project_id = $2)",
    )
    .bind(action_id)
    .bind(project_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    if !exists {
        return Err(ApiError::not_found());
    }
    let file = read_upload(multipart).await?;
    let document_id = store_document(
        &state,
        &access,
        project_id,
        user.id,
        &StoredFile {
            file: &file,
            category: None,
            revision: None,
            link: Some(("action", action_id)),
        },
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "document_id": document_id })),
    ))
}

pub async fn list_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
    Query(query): Query<DocumentQuery>,
) -> Result<Json<Vec<DocumentBody>>, ApiError> {
    let user = current_user(&state, &headers).await?;
    project_access(&state, user.id, project_id).await?;
    let pattern = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(like_pattern);
    let rows = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            Option<String>,
            Option<String>,
            String,
            i32,
            DateTime<Utc>,
        ),
    >(
        "select id, filename, category, revision, content_type, byte_size, created_at
         from documents
         where project_id = $1 and ($2::text is null or filename ilike $2 escape '\\')
         order by filename",
    )
    .bind(project_id)
    .bind(pattern)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let links = sqlx::query_as::<_, (Uuid, String, Uuid)>(
        "select document_id, target_type, target_id from document_links where project_id = $1",
    )
    .bind(project_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(Json(
        rows.into_iter()
            .map(|row| DocumentBody {
                links: links
                    .iter()
                    .filter(|link| link.0 == row.0)
                    .map(|link| DocumentLinkBody {
                        target_type: link.1.clone(),
                        target_id: link.2,
                    })
                    .collect(),
                id: row.0,
                filename: row.1,
                category: row.2,
                revision: row.3,
                content_type: row.4,
                byte_size: row.5,
                created_at: row.6,
            })
            .collect(),
    ))
}

pub async fn upload_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
    multipart: Multipart,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let mut file = None;
    let mut category = None;
    let mut revision = None;
    let mut target_type = None;
    let mut target_id = None;
    let mut multipart = multipart;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| ApiError::invalid("The upload could not be read."))?
    {
        match field.name() {
            Some("file") => {
                let filename = field.file_name().unwrap_or("document").to_string();
                let content_type = field
                    .content_type()
                    .unwrap_or("application/octet-stream")
                    .to_string();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|_| ApiError::invalid("The upload could not be read."))?;
                file = Some(Upload {
                    filename,
                    content_type,
                    bytes: bytes.to_vec(),
                });
            }
            Some("category") => category = field.text().await.ok(),
            Some("revision") => revision = field.text().await.ok(),
            Some("target_type") => target_type = field.text().await.ok(),
            Some("target_id") => {
                target_id = field
                    .text()
                    .await
                    .ok()
                    .and_then(|value| Uuid::parse_str(value.trim()).ok())
            }
            _ => {}
        }
    }
    let Some(file) = file else {
        return Err(ApiError::invalid("Choose a file."));
    };
    let link = match (target_type.as_deref(), target_id) {
        (Some(kind), Some(id)) if !kind.trim().is_empty() => Some((kind.trim(), id)),
        _ => None,
    };
    if let Some((kind, id)) = link {
        ensure_target(&state, project_id, kind, id).await?;
    }
    let document_id = store_document(
        &state,
        &access,
        project_id,
        user.id,
        &StoredFile {
            file: &file,
            category: blank_to_none(category),
            revision: blank_to_none(revision),
            link,
        },
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "id": document_id })),
    ))
}

pub async fn update_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, document_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<DocumentWrite>,
) -> Result<StatusCode, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let category = limited(blank_to_none(body.category), 80, "Category")?;
    let revision = limited(blank_to_none(body.revision), 40, "Revision")?;
    let updated = sqlx::query(
        "update documents set category = $3, revision = $4 where id = $1 and project_id = $2",
    )
    .bind(document_id)
    .bind(project_id)
    .bind(category)
    .bind(revision)
    .execute(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn link_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, document_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<LinkWrite>,
) -> Result<StatusCode, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let exists: bool = sqlx::query_scalar(
        "select exists(select 1 from documents where id = $1 and project_id = $2)",
    )
    .bind(document_id)
    .bind(project_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    if !exists {
        return Err(ApiError::not_found());
    }
    ensure_target(&state, project_id, &body.target_type, body.target_id).await?;
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into document_links (id, workspace_id, project_id, document_id, target_type, target_id)
         values ($1,$2,$3,$4,$5,$6)
         on conflict (document_id, target_type, target_id) do nothing",
    )
    .bind(Uuid::now_v7())
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(document_id)
    .bind(&body.target_type)
    .bind(body.target_id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        "Linked a document.",
        "document",
        Some(document_id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok(StatusCode::NO_CONTENT)
}

struct Upload {
    filename: String,
    content_type: String,
    bytes: Vec<u8>,
}

async fn read_upload(mut multipart: Multipart) -> Result<Upload, ApiError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| ApiError::invalid("The upload could not be read."))?
    {
        if field.name() == Some("file") {
            let filename = field.file_name().unwrap_or("document").to_string();
            let content_type = field
                .content_type()
                .unwrap_or("application/octet-stream")
                .to_string();
            let bytes = field
                .bytes()
                .await
                .map_err(|_| ApiError::invalid("The upload could not be read."))?;
            return Ok(Upload {
                filename,
                content_type,
                bytes: bytes.to_vec(),
            });
        }
    }
    Err(ApiError::invalid("Choose a file."))
}

struct StoredFile<'a> {
    file: &'a Upload,
    category: Option<String>,
    revision: Option<String>,
    link: Option<(&'a str, Uuid)>,
}

async fn store_document(
    state: &AppState,
    access: &crate::state::ProjectAccess,
    project_id: Uuid,
    user_id: Uuid,
    stored: &StoredFile<'_>,
) -> Result<Uuid, ApiError> {
    let file = stored.file;
    validate_file(&file.filename, &file.content_type, file.bytes.len())?;
    let category = limited(stored.category.clone(), 80, "Category")?;
    let revision = limited(stored.revision.clone(), 40, "Revision")?;
    let document_id = Uuid::now_v7();
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into documents (
            id, workspace_id, project_id, filename, content_type, byte_size, uploaded_by, category, revision
         ) values ($1,$2,$3,$4,$5,$6,$7,$8,$9)",
    )
    .bind(document_id)
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(sanitize_filename(&file.filename))
    .bind(&file.content_type)
    .bind(file.bytes.len() as i32)
    .bind(user_id)
    .bind(&category)
    .bind(&revision)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    sqlx::query("insert into document_contents (document_id, bytes) values ($1, $2)")
        .bind(document_id)
        .bind(file.bytes.as_slice())
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    if let Some((target_type, target_id)) = stored.link {
        sqlx::query(
            "insert into document_links (id, workspace_id, project_id, document_id, target_type, target_id)
             values ($1,$2,$3,$4,$5,$6)",
        )
        .bind(Uuid::now_v7())
        .bind(access.workspace_id)
        .bind(project_id)
        .bind(document_id)
        .bind(target_type)
        .bind(target_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    }
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user_id,
        "Uploaded a document.",
        "document",
        Some(document_id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok(document_id)
}

fn validate_action(body: &ActionWrite) -> Result<(String, String, String), ApiError> {
    let description = body.description.trim().to_string();
    if description.is_empty() || description.len() > 500 {
        return Err(ApiError::invalid(
            "Describe the action in 500 characters or fewer.",
        ));
    }
    let priority = body.priority.clone().unwrap_or_else(|| "normal".into());
    if !matches!(priority.as_str(), "low" | "normal" | "high" | "urgent") {
        return Err(ApiError::invalid("Choose a priority."));
    }
    let status = body.status.clone().unwrap_or_else(|| "open".into());
    if !matches!(
        status.as_str(),
        "open" | "in_progress" | "blocked" | "done" | "cancelled"
    ) {
        return Err(ApiError::invalid("Choose an action status."));
    }
    Ok((description, priority, status))
}

async fn ensure_links(
    state: &AppState,
    workspace_id: Uuid,
    project_id: Uuid,
    note_id: Option<Uuid>,
    milestone_id: Option<Uuid>,
    condition_id: Option<Uuid>,
) -> Result<(), ApiError> {
    if let Some(id) = note_id {
        let ok: bool = sqlx::query_scalar(
            "select exists(
                select 1 from project_notes
                where id = $1 and project_id = $2 and workspace_id = $3 and deleted_at is null
             )",
        )
        .bind(id)
        .bind(project_id)
        .bind(workspace_id)
        .fetch_one(&state.db)
        .await
        .map_err(|_| ApiError::database())?;
        if !ok {
            return Err(ApiError::invalid("That note is not on this project."));
        }
    }
    if let Some(id) = milestone_id {
        ensure_target(state, project_id, "milestone", id).await?;
    }
    if let Some(id) = condition_id {
        ensure_target(state, project_id, "condition", id).await?;
    }
    Ok(())
}

async fn ensure_target(
    state: &AppState,
    project_id: Uuid,
    target_type: &str,
    target_id: Uuid,
) -> Result<(), ApiError> {
    let sql = match target_type {
        "action" => "select exists(select 1 from actions where id = $1 and project_id = $2)",
        "milestone" => "select exists(select 1 from milestones where id = $1 and project_id = $2)",
        "condition" => "select exists(select 1 from conditions where id = $1 and project_id = $2)",
        _ => {
            return Err(ApiError::invalid(
                "Link a document to an action, milestone, or tracker item.",
            ))
        }
    };
    let ok: bool = sqlx::query_scalar(sql)
        .bind(target_id)
        .bind(project_id)
        .fetch_one(&state.db)
        .await
        .map_err(|_| ApiError::database())?;
    if ok {
        Ok(())
    } else {
        Err(ApiError::invalid("That record is not on this project."))
    }
}

fn limited(value: Option<String>, max: usize, label: &str) -> Result<Option<String>, ApiError> {
    match value {
        Some(text) if text.chars().count() > max => {
            Err(ApiError::invalid(format!("{label} is too long.")))
        }
        other => Ok(other),
    }
}

fn like_pattern(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

async fn load_comments(
    state: &AppState,
    ids: &[Uuid],
) -> Result<Vec<(Uuid, CommentBody)>, ApiError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, (Uuid, Uuid, String, String, DateTime<Utc>)>(
        "select c.action_id, c.id, c.body, u.name, c.created_at
         from action_comments c
         join users u on u.id = c.created_by
         where c.action_id = any($1)
         order by c.created_at",
    )
    .bind(ids)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(rows
        .into_iter()
        .map(|(action_id, id, body, author_name, created_at)| {
            (
                action_id,
                CommentBody {
                    id,
                    body,
                    author_name,
                    created_at,
                },
            )
        })
        .collect())
}

async fn load_history(
    state: &AppState,
    ids: &[Uuid],
) -> Result<Vec<(Uuid, HistoryBody)>, ApiError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, (Option<Uuid>, String, String, DateTime<Utc>)>(
        "select e.subject_id, e.summary, u.name, e.created_at
         from activity_events e
         join users u on u.id = e.actor_user_id
         where e.subject_type = 'action' and e.subject_id = any($1)
         order by e.created_at",
    )
    .bind(ids)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(rows
        .into_iter()
        .filter_map(|(subject_id, summary, actor_name, created_at)| {
            Some((
                subject_id?,
                HistoryBody {
                    summary,
                    actor_name,
                    created_at,
                },
            ))
        })
        .collect())
}

async fn load_action_documents(
    state: &AppState,
    ids: &[Uuid],
) -> Result<Vec<(Uuid, LinkedDocument)>, ApiError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, (Uuid, Uuid, String, Option<String>, Option<String>)>(
        "select l.target_id, d.id, d.filename, d.category, d.revision
         from document_links l
         join documents d on d.id = l.document_id
         where l.target_type = 'action' and l.target_id = any($1)",
    )
    .bind(ids)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(rows
        .into_iter()
        .map(|(action_id, id, filename, category, revision)| {
            (
                action_id,
                LinkedDocument {
                    id,
                    filename,
                    category,
                    revision,
                },
            )
        })
        .collect())
}
