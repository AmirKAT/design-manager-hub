use axum::body::Body;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::Response;
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::attention::MilestoneStatus;
use crate::error::ApiError;
use crate::state::{
    blank_to_none, current_user, project_access, record_activity, require_write, AppState,
};

const MAX_BYTES: usize = 15 * 1024 * 1024;

#[derive(Serialize)]
pub struct MilestoneBody {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub baseline_finish: Option<NaiveDate>,
    pub forecast_finish: Option<NaiveDate>,
    pub actual_finish: Option<NaiveDate>,
    pub status: String,
    pub owner_label: Option<String>,
    pub notes: Option<String>,
    pub source_version_id: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct VersionBody {
    pub id: Uuid,
    pub label: String,
    pub filename: String,
    pub content_type: String,
    pub byte_size: i32,
    pub is_current: bool,
    pub document_id: Uuid,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct ProgrammeResponse {
    pub programme_id: Uuid,
    pub can_write: bool,
    pub versions: Vec<VersionBody>,
    pub milestones: Vec<MilestoneBody>,
}

pub async fn programme(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProgrammeResponse>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    let programme_id = programme_id(&state, access.workspace_id, project_id).await?;
    let versions = sqlx::query_as::<_, (Uuid, String, String, String, i32, bool, Uuid, DateTime<Utc>)>(
        "select v.id, v.label, d.filename, d.content_type, d.byte_size, v.is_current, d.id, v.created_at
         from programme_versions v
         join documents d on d.id = v.document_id
         where v.programme_id = $1
         order by v.created_at desc",
    )
    .bind(programme_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let milestones = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            Option<String>,
            Option<NaiveDate>,
            Option<NaiveDate>,
            Option<NaiveDate>,
            String,
            Option<String>,
            Option<String>,
            Option<Uuid>,
            DateTime<Utc>,
        ),
    >(
        "select id, name, description, baseline_finish, forecast_finish, actual_finish, status,
                owner_label, notes, source_version_id, updated_at
         from milestones
         where project_id = $1
         order by coalesce(forecast_finish, baseline_finish) nulls last, name",
    )
    .bind(project_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(Json(ProgrammeResponse {
        programme_id,
        can_write: access.can_write,
        versions: versions
            .into_iter()
            .map(
                |(
                    id,
                    label,
                    filename,
                    content_type,
                    byte_size,
                    is_current,
                    document_id,
                    created_at,
                )| {
                    VersionBody {
                        id,
                        label,
                        filename,
                        content_type,
                        byte_size,
                        is_current,
                        document_id,
                        created_at,
                    }
                },
            )
            .collect(),
        milestones: milestones
            .into_iter()
            .map(|row| MilestoneBody {
                id: row.0,
                name: row.1,
                description: row.2,
                baseline_finish: row.3,
                forecast_finish: row.4,
                actual_finish: row.5,
                status: row.6,
                owner_label: row.7,
                notes: row.8,
                source_version_id: row.9,
                updated_at: row.10,
            })
            .collect(),
    }))
}

#[derive(Deserialize)]
pub struct MilestoneWrite {
    pub name: String,
    pub description: Option<String>,
    pub baseline_finish: Option<NaiveDate>,
    pub forecast_finish: Option<NaiveDate>,
    pub actual_finish: Option<NaiveDate>,
    pub status: Option<String>,
    pub owner_label: Option<String>,
    pub notes: Option<String>,
}

pub async fn create_milestone(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
    Json(body): Json<MilestoneWrite>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(ApiError::invalid("The milestone needs a name."));
    }
    let status = body.status.as_deref().unwrap_or("not_started");
    if MilestoneStatus::parse(status).is_none() {
        return Err(ApiError::invalid("Choose a milestone status."));
    }
    let programme_id = programme_id(&state, access.workspace_id, project_id).await?;
    let id = Uuid::now_v7();
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into milestones (
            id, workspace_id, project_id, programme_id, name, description,
            baseline_finish, forecast_finish, actual_finish, status, owner_label, notes
         ) values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)",
    )
    .bind(id)
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(programme_id)
    .bind(name)
    .bind(blank_to_none(body.description))
    .bind(body.baseline_finish)
    .bind(body.forecast_finish)
    .bind(body.actual_finish)
    .bind(status)
    .bind(blank_to_none(body.owner_label))
    .bind(blank_to_none(body.notes))
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        &format!("Added milestone {name}."),
        "milestone",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn update_milestone(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, id)): Path<(Uuid, Uuid)>,
    Json(body): Json<MilestoneWrite>,
) -> Result<StatusCode, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(ApiError::invalid("The milestone needs a name."));
    }
    let status = body.status.as_deref().unwrap_or("not_started");
    if MilestoneStatus::parse(status).is_none() {
        return Err(ApiError::invalid("Choose a milestone status."));
    }
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    let updated = sqlx::query(
        "update milestones set
            name = $3, description = $4, baseline_finish = $5, forecast_finish = $6,
            actual_finish = $7, status = $8, owner_label = $9, notes = $10
         where id = $1 and project_id = $2",
    )
    .bind(id)
    .bind(project_id)
    .bind(name)
    .bind(blank_to_none(body.description))
    .bind(body.baseline_finish)
    .bind(body.forecast_finish)
    .bind(body.actual_finish)
    .bind(status)
    .bind(blank_to_none(body.owner_label))
    .bind(blank_to_none(body.notes))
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
        &format!("Updated milestone {name}."),
        "milestone",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn upload_programme(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let mut label = None;
    let mut file: Option<(String, String, Vec<u8>)> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| ApiError::invalid("The upload could not be read."))?
    {
        match field.name().unwrap_or("") {
            "label" => {
                label = Some(field.text().await.unwrap_or_default());
            }
            "file" => {
                let filename = field.file_name().unwrap_or("programme").to_string();
                let content_type = field
                    .content_type()
                    .unwrap_or("application/octet-stream")
                    .to_string();
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|_| ApiError::invalid("The upload could not be read."))?;
                file = Some((filename, content_type, bytes.to_vec()));
            }
            _ => {}
        }
    }
    let Some((filename, content_type, bytes)) = file else {
        return Err(ApiError::invalid("Choose a programme file."));
    };
    validate_file(&filename, &content_type, bytes.len())?;
    let label = label.unwrap_or_else(|| filename.clone());
    if label.trim().is_empty() {
        return Err(ApiError::invalid("The version needs a label."));
    }
    let programme_id = programme_id(&state, access.workspace_id, project_id).await?;
    let document_id = Uuid::now_v7();
    let version_id = Uuid::now_v7();
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into documents (
            id, workspace_id, project_id, filename, content_type, byte_size, uploaded_by
         ) values ($1,$2,$3,$4,$5,$6,$7)",
    )
    .bind(document_id)
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(sanitize_filename(&filename))
    .bind(&content_type)
    .bind(bytes.len() as i32)
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    sqlx::query("insert into document_contents (document_id, bytes) values ($1, $2)")
        .bind(document_id)
        .bind(bytes.as_slice())
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    sqlx::query("update programme_versions set is_current = false where programme_id = $1")
        .bind(programme_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into programme_versions (
            id, workspace_id, project_id, programme_id, document_id, label, is_current, created_by
         ) values ($1,$2,$3,$4,$5,$6,true,$7)",
    )
    .bind(version_id)
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(programme_id)
    .bind(document_id)
    .bind(label.trim())
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        &format!("Uploaded programme version {}.", label.trim()),
        "programme_version",
        Some(version_id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "id": version_id, "document_id": document_id })),
    ))
}

pub async fn download_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(document_id): Path<Uuid>,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let user = current_user(&state, &headers).await?;
    let row = sqlx::query_as::<_, (Uuid, String, String, Vec<u8>)>(
        "select d.project_id, d.filename, d.content_type, c.bytes
         from documents d
         join document_contents c on c.document_id = d.id
         where d.id = $1",
    )
    .bind(document_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let Some((project_id, filename, content_type, bytes)) = row else {
        return Err(ApiError::not_found());
    };
    project_access(&state, user.id, project_id).await?;
    let inline = query.get("disposition").map(String::as_str) == Some("inline")
        && content_type == "application/pdf";
    let disposition = if inline { "inline" } else { "attachment" };
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(
            header::CONTENT_DISPOSITION,
            format!(
                "{disposition}; filename=\"{}\"",
                sanitize_filename(&filename)
            ),
        )
        .header(header::CACHE_CONTROL, "private, no-store")
        .body(Body::from(bytes))
        .map_err(|_| ApiError::database())
}

#[derive(Serialize)]
pub struct SubmissionBody {
    pub id: Uuid,
    pub submitted_on: NaiveDate,
    pub outcome: String,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct ConditionBody {
    pub id: Uuid,
    pub kind: String,
    pub reference: Option<String>,
    pub title: String,
    pub body: Option<String>,
    pub category: Option<String>,
    pub status: String,
    pub owner_label: Option<String>,
    pub trigger_kind: Option<String>,
    pub due_on: Option<NaiveDate>,
    pub notes: Option<String>,
    pub updated_at: DateTime<Utc>,
    pub evidence: Vec<Uuid>,
    pub submissions: Vec<SubmissionBody>,
}

#[derive(Serialize)]
pub struct ConditionsResponse {
    pub can_write: bool,
    pub conditions: Vec<ConditionBody>,
}

#[derive(Serialize)]
pub struct NotesResponse {
    pub can_write: bool,
    pub notes: Vec<NoteBody>,
}

#[derive(Deserialize)]
pub struct ConditionQuery {
    pub kind: Option<String>,
}

#[derive(Deserialize)]
pub struct ConditionWrite {
    pub kind: Option<String>,
    pub reference: Option<String>,
    pub title: String,
    pub body: Option<String>,
    pub category: Option<String>,
    pub status: Option<String>,
    pub owner_label: Option<String>,
    pub trigger_kind: Option<String>,
    pub due_on: Option<NaiveDate>,
    pub notes: Option<String>,
}

pub async fn list_conditions(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
    Query(query): Query<ConditionQuery>,
) -> Result<Json<ConditionsResponse>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    let kind = match query.kind.as_deref() {
        None | Some("") => None,
        Some(value) => Some(parse_tracker_kind(value)?),
    };
    let rows = sqlx::query_as::<_, (Uuid, String, Option<String>, String, Option<String>, Option<String>, String, Option<String>, Option<String>, Option<NaiveDate>, Option<String>, DateTime<Utc>)>(
        "select id, kind, reference, title, body, category, status, owner_label, trigger_kind, due_on, notes, updated_at
         from conditions
         where project_id = $1 and ($2::text is null or kind = $2)
         order by due_on nulls last, reference nulls last, title",
    )
    .bind(project_id)
    .bind(kind)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let evidence = sqlx::query_as::<_, (Uuid, Uuid)>(
        "select condition_id, document_id from condition_evidence where project_id = $1",
    )
    .bind(project_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let submissions =
        sqlx::query_as::<_, (Uuid, Uuid, NaiveDate, String, Option<String>, DateTime<Utc>)>(
            "select condition_id, id, submitted_on, outcome, note, created_at
         from condition_submissions
         where project_id = $1
         order by submitted_on desc, created_at desc",
        )
        .bind(project_id)
        .fetch_all(&state.db)
        .await
        .map_err(|_| ApiError::database())?;
    Ok(Json(ConditionsResponse {
        can_write: access.can_write,
        conditions: rows
            .into_iter()
            .map(|row| ConditionBody {
                evidence: evidence
                    .iter()
                    .filter(|(condition_id, _)| *condition_id == row.0)
                    .map(|(_, document_id)| *document_id)
                    .collect(),
                submissions: submissions
                    .iter()
                    .filter(|(condition_id, ..)| *condition_id == row.0)
                    .map(
                        |(_, id, submitted_on, outcome, note, created_at)| SubmissionBody {
                            id: *id,
                            submitted_on: *submitted_on,
                            outcome: outcome.clone(),
                            note: note.clone(),
                            created_at: *created_at,
                        },
                    )
                    .collect(),
                id: row.0,
                kind: row.1,
                reference: row.2,
                title: row.3,
                body: row.4,
                category: row.5,
                status: row.6,
                owner_label: row.7,
                trigger_kind: row.8,
                due_on: row.9,
                notes: row.10,
                updated_at: row.11,
            })
            .collect(),
    }))
}

pub async fn create_condition(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
    Json(body): Json<ConditionWrite>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let (title, status, trigger) = validate_condition(&body)?;
    let kind = match body.kind.as_deref() {
        None | Some("") => "planning".to_string(),
        Some(value) => parse_tracker_kind(value)?,
    };
    let id = Uuid::now_v7();
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into conditions (
            id, workspace_id, project_id, reference, title, body, category, status,
            owner_label, trigger_kind, due_on, notes, created_by, kind
         ) values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14)",
    )
    .bind(id)
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(blank_to_none(body.reference))
    .bind(&title)
    .bind(blank_to_none(body.body))
    .bind(blank_to_none(body.category))
    .bind(&status)
    .bind(blank_to_none(body.owner_label))
    .bind(&trigger)
    .bind(body.due_on)
    .bind(blank_to_none(body.notes))
    .bind(user.id)
    .bind(&kind)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        &format!("Added {} {title}.", tracker_noun(&kind)),
        "condition",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn update_condition(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, id)): Path<(Uuid, Uuid)>,
    Json(body): Json<ConditionWrite>,
) -> Result<StatusCode, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let (title, status, trigger) = validate_condition(&body)?;
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    let updated = sqlx::query(
        "update conditions set
            reference = $3, title = $4, body = $5, category = $6, status = $7,
            owner_label = $8, trigger_kind = $9, due_on = $10, notes = $11
         where id = $1 and project_id = $2",
    )
    .bind(id)
    .bind(project_id)
    .bind(blank_to_none(body.reference))
    .bind(&title)
    .bind(blank_to_none(body.body))
    .bind(blank_to_none(body.category))
    .bind(&status)
    .bind(blank_to_none(body.owner_label))
    .bind(&trigger)
    .bind(body.due_on)
    .bind(blank_to_none(body.notes))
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
        &format!("Updated condition {title}."),
        "condition",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct SubmissionWrite {
    pub submitted_on: NaiveDate,
    pub outcome: String,
    pub note: Option<String>,
}

pub async fn create_submission(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, condition_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<SubmissionWrite>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    if !matches!(body.outcome.as_str(), "submitted" | "accepted" | "refused") {
        return Err(ApiError::invalid("Choose a submission outcome."));
    }
    let exists: bool = sqlx::query_scalar(
        "select exists(select 1 from conditions where id = $1 and project_id = $2)",
    )
    .bind(condition_id)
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
        "insert into condition_submissions (
            id, workspace_id, project_id, condition_id, submitted_on, outcome, note, created_by
         ) values ($1,$2,$3,$4,$5,$6,$7,$8)",
    )
    .bind(id)
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(condition_id)
    .bind(body.submitted_on)
    .bind(&body.outcome)
    .bind(blank_to_none(body.note))
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        "Recorded a condition submission.",
        "condition",
        Some(condition_id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn upload_evidence(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, condition_id)): Path<(Uuid, Uuid)>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let exists: bool = sqlx::query_scalar(
        "select exists(select 1 from conditions where id = $1 and project_id = $2)",
    )
    .bind(condition_id)
    .bind(project_id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    if !exists {
        return Err(ApiError::not_found());
    }
    let mut file = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| ApiError::invalid("The upload could not be read."))?
    {
        if field.name() == Some("file") {
            let filename = field.file_name().unwrap_or("evidence").to_string();
            let content_type = field
                .content_type()
                .unwrap_or("application/octet-stream")
                .to_string();
            let bytes = field
                .bytes()
                .await
                .map_err(|_| ApiError::invalid("The upload could not be read."))?;
            file = Some((filename, content_type, bytes.to_vec()));
        }
    }
    let Some((filename, content_type, bytes)) = file else {
        return Err(ApiError::invalid("Choose an evidence file."));
    };
    validate_file(&filename, &content_type, bytes.len())?;
    let document_id = Uuid::now_v7();
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into documents (
            id, workspace_id, project_id, filename, content_type, byte_size, uploaded_by
         ) values ($1,$2,$3,$4,$5,$6,$7)",
    )
    .bind(document_id)
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(sanitize_filename(&filename))
    .bind(&content_type)
    .bind(bytes.len() as i32)
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    sqlx::query("insert into document_contents (document_id, bytes) values ($1, $2)")
        .bind(document_id)
        .bind(bytes.as_slice())
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into condition_evidence (workspace_id, project_id, condition_id, document_id)
         values ($1,$2,$3,$4)",
    )
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(condition_id)
    .bind(document_id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        "Attached evidence to a condition.",
        "condition",
        Some(condition_id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "document_id": document_id })),
    ))
}

#[derive(Serialize)]
pub struct NoteBody {
    pub id: Uuid,
    pub title: Option<String>,
    pub body: String,
    pub category: String,
    pub milestone_id: Option<Uuid>,
    pub condition_id: Option<Uuid>,
    pub author_name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct NoteWrite {
    pub title: Option<String>,
    pub body: String,
    pub category: String,
    pub milestone_id: Option<Uuid>,
    pub condition_id: Option<Uuid>,
}

pub async fn list_notes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
) -> Result<Json<NotesResponse>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    let rows = sqlx::query_as::<_, (Uuid, Option<String>, String, String, Option<Uuid>, Option<Uuid>, String, DateTime<Utc>, DateTime<Utc>)>(
        "select n.id, n.title, n.body, n.category, n.milestone_id, n.condition_id, u.name, n.created_at, n.updated_at
         from project_notes n
         join users u on u.id = n.author_id
         where n.project_id = $1 and n.deleted_at is null
         order by n.created_at desc",
    )
    .bind(project_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(Json(NotesResponse {
        can_write: access.can_write,
        notes: rows
            .into_iter()
            .map(|row| NoteBody {
                id: row.0,
                title: row.1,
                body: row.2,
                category: row.3,
                milestone_id: row.4,
                condition_id: row.5,
                author_name: row.6,
                created_at: row.7,
                updated_at: row.8,
            })
            .collect(),
    }))
}

#[derive(Deserialize)]
pub struct NotesImport {
    pub text: String,
}

pub async fn import_notes(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
    Json(body): Json<NotesImport>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let notes = split_notes_document(&body.text)?;
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    for (title, text) in &notes {
        let id = Uuid::now_v7();
        sqlx::query(
            "insert into project_notes (
                id, workspace_id, project_id, title, body, category, author_id
             ) values ($1,$2,$3,$4,$5,'general',$6)",
        )
        .bind(id)
        .bind(access.workspace_id)
        .bind(project_id)
        .bind(title)
        .bind(text)
        .bind(user.id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    }
    let created = notes.len();
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        &format!("Imported {created} notes from a document."),
        "note",
        None,
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "created": created })),
    ))
}

pub(crate) fn split_notes_document(text: &str) -> Result<Vec<(Option<String>, String)>, ApiError> {
    if text.trim().is_empty() {
        return Err(ApiError::invalid("The notes document is empty."));
    }
    if text.len() > 200_000 {
        return Err(ApiError::invalid("The notes document is too long."));
    }
    let mut notes = Vec::new();
    for block in text.replace("\r\n", "\n").split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        if block.chars().count() > 8_000 {
            return Err(ApiError::invalid(
                "One of the notes is longer than 8,000 characters.",
            ));
        }
        let (title, body) = match block.split_once('\n') {
            Some((first, rest))
                if first.trim().chars().count() <= 80 && !rest.trim().is_empty() =>
            {
                (Some(first.trim().to_string()), rest.trim().to_string())
            }
            _ => (None, block.to_string()),
        };
        notes.push((title, body));
        if notes.len() > 80 {
            return Err(ApiError::invalid("A document can add at most 80 notes."));
        }
    }
    if notes.is_empty() {
        return Err(ApiError::invalid("The notes document is empty."));
    }
    Ok(notes)
}

pub async fn create_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
    Json(body): Json<NoteWrite>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    validate_note(&body)?;
    let id = Uuid::now_v7();
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into project_notes (
            id, workspace_id, project_id, title, body, category, milestone_id, condition_id, author_id
         ) values ($1,$2,$3,$4,$5,$6,$7,$8,$9)",
    )
    .bind(id)
    .bind(access.workspace_id)
    .bind(project_id)
    .bind(blank_to_none(body.title))
    .bind(body.body.trim())
    .bind(&body.category)
    .bind(body.milestone_id)
    .bind(body.condition_id)
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::invalid("The related milestone or condition is not on this project."))?;
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        user.id,
        "Added a note.",
        "note",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok((StatusCode::CREATED, Json(serde_json::json!({ "id": id }))))
}

pub async fn delete_note(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((project_id, id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    let updated = sqlx::query(
        "update project_notes set deleted_at = now()
         where id = $1 and project_id = $2 and deleted_at is null",
    )
    .bind(id)
    .bind(project_id)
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
        "Removed a note.",
        "note",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct ActivityBody {
    pub id: Uuid,
    pub summary: String,
    pub subject_type: String,
    pub subject_id: Option<Uuid>,
    pub actor_name: String,
    pub created_at: DateTime<Utc>,
}

pub async fn list_activity(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
) -> Result<Json<Vec<ActivityBody>>, ApiError> {
    let user = current_user(&state, &headers).await?;
    project_access(&state, user.id, project_id).await?;
    let rows = sqlx::query_as::<_, (Uuid, String, String, Option<Uuid>, String, DateTime<Utc>)>(
        "select e.id, e.summary, e.subject_type, e.subject_id, u.name, e.created_at
         from activity_events e
         join users u on u.id = e.actor_user_id
         where e.project_id = $1
         order by e.created_at desc
         limit 200",
    )
    .bind(project_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(Json(
        rows.into_iter()
            .map(
                |(id, summary, subject_type, subject_id, actor_name, created_at)| ActivityBody {
                    id,
                    summary,
                    subject_type,
                    subject_id,
                    actor_name,
                    created_at,
                },
            )
            .collect(),
    ))
}

#[derive(Deserialize)]
pub struct ImportBody {
    pub kind: String,
    pub csv: String,
    pub commit: bool,
}

#[derive(Serialize)]
pub struct ImportResponse {
    pub committed: bool,
    pub created: usize,
    pub errors: Vec<String>,
}

pub async fn import_csv(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(project_id): Path<Uuid>,
    Json(body): Json<ImportBody>,
) -> Result<Json<ImportResponse>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, project_id).await?;
    require_write(&access)?;
    let rows = parse_csv(&body.csv);
    if rows.is_empty() {
        return Err(ApiError::invalid("The CSV has no data rows."));
    }
    match body.kind.as_str() {
        "milestones" => {
            import_milestones(&state, &user.id, &access, project_id, &rows, body.commit).await
        }
        "conditions" => {
            import_conditions(&state, &user.id, &access, project_id, &rows, body.commit).await
        }
        _ => Err(ApiError::invalid("Import milestones or conditions.")),
    }
}

async fn import_milestones(
    state: &AppState,
    user_id: &Uuid,
    access: &crate::state::ProjectAccess,
    project_id: Uuid,
    rows: &[Vec<String>],
    commit: bool,
) -> Result<Json<ImportResponse>, ApiError> {
    let header = rows[0]
        .iter()
        .map(|cell| cell.to_lowercase())
        .collect::<Vec<_>>();
    let mut errors = Vec::new();
    let mut parsed = Vec::new();
    for (index, row) in rows.iter().skip(1).enumerate() {
        let name = cell(&header, row, "name").unwrap_or_default();
        if name.is_empty() {
            errors.push(format!("Row {} is missing a name.", index + 2));
            continue;
        }
        let status = cell(&header, row, "status").unwrap_or_else(|| "not_started".into());
        if MilestoneStatus::parse(&status).is_none() {
            errors.push(format!("Row {} has an unknown status.", index + 2));
            continue;
        }
        let baseline = match parse_date(cell(&header, row, "baseline_finish")) {
            Ok(value) => value,
            Err(()) => {
                errors.push(format!(
                    "Row {} has a date that is not YYYY-MM-DD.",
                    index + 2
                ));
                continue;
            }
        };
        let forecast = match parse_date(cell(&header, row, "forecast_finish")) {
            Ok(value) => value,
            Err(()) => {
                errors.push(format!(
                    "Row {} has a date that is not YYYY-MM-DD.",
                    index + 2
                ));
                continue;
            }
        };
        let actual = match parse_date(cell(&header, row, "actual_finish")) {
            Ok(value) => value,
            Err(()) => {
                errors.push(format!(
                    "Row {} has a date that is not YYYY-MM-DD.",
                    index + 2
                ));
                continue;
            }
        };
        parsed.push((
            name,
            baseline,
            forecast,
            actual,
            status,
            cell(&header, row, "owner"),
            cell(&header, row, "notes"),
        ));
    }
    if !errors.is_empty() || !commit {
        return Ok(Json(ImportResponse {
            committed: false,
            created: 0,
            errors,
        }));
    }
    let programme_id = programme_id(state, access.workspace_id, project_id).await?;
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    for (name, baseline, forecast, actual, status, owner, notes) in &parsed {
        let id = Uuid::now_v7();
        sqlx::query(
            "insert into milestones (
                id, workspace_id, project_id, programme_id, name, baseline_finish,
                forecast_finish, actual_finish, status, owner_label, notes
             ) values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)",
        )
        .bind(id)
        .bind(access.workspace_id)
        .bind(project_id)
        .bind(programme_id)
        .bind(name)
        .bind(baseline)
        .bind(forecast)
        .bind(actual)
        .bind(status)
        .bind(owner)
        .bind(notes)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    }
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        *user_id,
        &format!("Imported {} milestones.", parsed.len()),
        "project",
        Some(project_id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok(Json(ImportResponse {
        committed: true,
        created: parsed.len(),
        errors,
    }))
}

async fn import_conditions(
    state: &AppState,
    user_id: &Uuid,
    access: &crate::state::ProjectAccess,
    project_id: Uuid,
    rows: &[Vec<String>],
    commit: bool,
) -> Result<Json<ImportResponse>, ApiError> {
    let header = rows[0]
        .iter()
        .map(|cell| cell.to_lowercase())
        .collect::<Vec<_>>();
    let mut errors = Vec::new();
    let mut parsed = Vec::new();
    for (index, row) in rows.iter().skip(1).enumerate() {
        let title = cell(&header, row, "title").unwrap_or_default();
        if title.is_empty() {
            errors.push(format!("Row {} is missing a title.", index + 2));
            continue;
        }
        let status = cell(&header, row, "status").unwrap_or_else(|| "not_started".into());
        if crate::attention::ConditionStatus::parse(&status).is_none() {
            errors.push(format!("Row {} has an unknown status.", index + 2));
            continue;
        }
        let trigger = cell(&header, row, "trigger");
        if let Some(value) = &trigger {
            if !matches!(
                value.as_str(),
                "pre_commencement" | "pre_occupation" | "other"
            ) {
                errors.push(format!("Row {} has an unknown trigger.", index + 2));
                continue;
            }
        }
        let due_on = match parse_date(cell(&header, row, "due_on")) {
            Ok(value) => value,
            Err(()) => {
                errors.push(format!(
                    "Row {} has a date that is not YYYY-MM-DD.",
                    index + 2
                ));
                continue;
            }
        };
        parsed.push((
            cell(&header, row, "reference"),
            title,
            cell(&header, row, "body"),
            cell(&header, row, "category"),
            status,
            cell(&header, row, "owner"),
            trigger,
            due_on,
            cell(&header, row, "notes"),
        ));
    }
    if !errors.is_empty() || !commit {
        return Ok(Json(ImportResponse {
            committed: false,
            created: 0,
            errors,
        }));
    }
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    for (reference, title, body, category, status, owner, trigger, due_on, notes) in &parsed {
        let id = Uuid::now_v7();
        sqlx::query(
            "insert into conditions (
                id, workspace_id, project_id, reference, title, body, category, status,
                owner_label, trigger_kind, due_on, notes, created_by
             ) values ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)",
        )
        .bind(id)
        .bind(access.workspace_id)
        .bind(project_id)
        .bind(reference)
        .bind(title)
        .bind(body)
        .bind(category)
        .bind(status)
        .bind(owner)
        .bind(trigger)
        .bind(due_on)
        .bind(notes)
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    }
    record_activity(
        &mut tx,
        access.workspace_id,
        project_id,
        *user_id,
        &format!("Imported {} conditions.", parsed.len()),
        "project",
        Some(project_id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok(Json(ImportResponse {
        committed: true,
        created: parsed.len(),
        errors,
    }))
}

fn parse_date(value: Option<String>) -> Result<Option<NaiveDate>, ()> {
    match value {
        None => Ok(None),
        Some(text) if text.is_empty() => Ok(None),
        Some(text) => NaiveDate::parse_from_str(&text, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| ()),
    }
}

fn cell(header: &[String], row: &[String], name: &str) -> Option<String> {
    let index = header.iter().position(|column| column == name)?;
    let value = row.get(index)?.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

fn parse_csv(input: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                cell.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => {
                row.push(std::mem::take(&mut cell));
            }
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                if row.iter().any(|value| !value.trim().is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            '\r' => {}
            _ => cell.push(ch),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        if row.iter().any(|value| !value.trim().is_empty()) {
            rows.push(row);
        }
    }
    rows
}

pub(crate) fn parse_tracker_kind(value: &str) -> Result<String, ApiError> {
    if matches!(value, "planning" | "building_control" | "warranty") {
        Ok(value.to_string())
    } else {
        Err(ApiError::invalid(
            "Choose planning, building control, or warranty.",
        ))
    }
}

fn tracker_noun(kind: &str) -> &'static str {
    match kind {
        "building_control" => "building control item",
        "warranty" => "warranty item",
        _ => "planning condition",
    }
}

fn validate_condition(body: &ConditionWrite) -> Result<(String, String, Option<String>), ApiError> {
    let title = body.title.trim().to_string();
    if title.is_empty() {
        return Err(ApiError::invalid("The condition needs a title."));
    }
    let status = body.status.clone().unwrap_or_else(|| "not_started".into());
    if crate::attention::ConditionStatus::parse(&status).is_none() {
        return Err(ApiError::invalid("Choose a condition status."));
    }
    let trigger = blank_to_none(body.trigger_kind.clone());
    if let Some(value) = &trigger {
        if !matches!(
            value.as_str(),
            "pre_commencement" | "pre_occupation" | "other"
        ) {
            return Err(ApiError::invalid("Choose a trigger, or leave it empty."));
        }
    }
    Ok((title, status, trigger))
}

fn validate_note(body: &NoteWrite) -> Result<(), ApiError> {
    if body.body.trim().is_empty() {
        return Err(ApiError::invalid("The note needs some text."));
    }
    if !matches!(
        body.category.as_str(),
        "update" | "issue" | "decision" | "meeting" | "general"
    ) {
        return Err(ApiError::invalid("Choose a note category."));
    }
    if body.milestone_id.is_some() && body.condition_id.is_some() {
        return Err(ApiError::invalid(
            "Relate a note to a milestone or a condition, not both.",
        ));
    }
    Ok(())
}

pub(crate) fn validate_file(
    filename: &str,
    content_type: &str,
    size: usize,
) -> Result<(), ApiError> {
    if size == 0 || size > MAX_BYTES {
        return Err(ApiError::invalid("Files must be between 1 byte and 15 MB."));
    }
    let allowed = matches!(
        content_type,
        "application/pdf"
            | "text/csv"
            | "application/vnd.ms-excel"
            | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            | "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            | "image/png"
            | "image/jpeg"
    );
    let extension = filename.rsplit('.').next().unwrap_or("").to_lowercase();
    let extension_ok = matches!(
        extension.as_str(),
        "pdf" | "csv" | "xls" | "xlsx" | "docx" | "png" | "jpg" | "jpeg"
    );
    if allowed && extension_ok {
        Ok(())
    } else {
        Err(ApiError::invalid(
            "Upload a PDF, spreadsheet, Word document, CSV, or image.",
        ))
    }
}

pub(crate) fn sanitize_filename(filename: &str) -> String {
    filename
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .take(180)
        .collect()
}

async fn programme_id(
    state: &AppState,
    workspace_id: Uuid,
    project_id: Uuid,
) -> Result<Uuid, ApiError> {
    sqlx::query_scalar(
        "select id from programmes where workspace_id = $1 and project_id = $2 order by created_at limit 1",
    )
    .bind(workspace_id)
    .bind(project_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| ApiError::database())?
    .ok_or_else(ApiError::not_found)
}

#[cfg(test)]
mod tests {
    use super::split_notes_document;

    #[test]
    fn a_notes_document_becomes_separate_notes() {
        let notes = split_notes_document(
            "Site visit\nThe brick sample is still outstanding.\n\nClient wants the gate moved.",
        )
        .expect("document");
        assert_eq!(notes.len(), 2);
        assert_eq!(notes[0].0.as_deref(), Some("Site visit"));
        assert!(notes[0].1.contains("brick sample"));
        assert_eq!(notes[1].0, None);
        assert_eq!(notes[1].1, "Client wants the gate moved.");
    }
}
