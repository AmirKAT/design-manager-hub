use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::attention::{
    action_attention, condition_attention, effective_finish, milestone_attention, next_milestone,
    AttentionKind, ConditionStatus, ConditionView, MilestoneStatus, MilestoneView,
};
use crate::error::ApiError;
use crate::state::{
    blank_to_none, current_user, project_access, record_activity, require_membership,
    require_write, workspace_today, AppState,
};

#[derive(Debug, FromRow)]
struct ProjectRow {
    id: Uuid,
    name: String,
    reference: Option<String>,
    description: Option<String>,
    client_name: Option<String>,
    site: Option<String>,
    stage: Option<String>,
    planning_reference: Option<String>,
    design_manager_user_id: Option<Uuid>,
    design_manager_name: Option<String>,
    status: String,
    health: String,
    health_reason: Option<String>,
    health_set_at: Option<DateTime<Utc>>,
    start_on: Option<NaiveDate>,
    target_completion_on: Option<NaiveDate>,
    updated_at: DateTime<Utc>,
    archived_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct ProjectBody {
    pub id: Uuid,
    pub name: String,
    pub reference: Option<String>,
    pub description: Option<String>,
    pub client_name: Option<String>,
    pub site: Option<String>,
    pub stage: Option<String>,
    pub planning_reference: Option<String>,
    pub design_manager_user_id: Option<Uuid>,
    pub design_manager_name: Option<String>,
    pub status: String,
    pub health: String,
    pub health_reason: Option<String>,
    pub health_set_at: Option<DateTime<Utc>>,
    pub start_on: Option<NaiveDate>,
    pub target_completion_on: Option<NaiveDate>,
    pub updated_at: DateTime<Utc>,
    pub archived_at: Option<DateTime<Utc>>,
    pub next_milestone: Option<NextMilestone>,
    pub outstanding_conditions: i64,
    pub overdue_milestones: i64,
    pub requires_attention: bool,
    pub progress: i64,
}

#[derive(Serialize)]
pub struct NextMilestone {
    pub id: Uuid,
    pub name: String,
    pub finish_on: Option<NaiveDate>,
}

#[derive(Serialize)]
pub struct AttentionBody {
    pub kind: AttentionKind,
    pub rank: u8,
    pub project_id: Uuid,
    pub project_name: String,
    pub subject_type: &'static str,
    pub subject_id: Uuid,
    pub label: String,
    pub section: Option<String>,
    pub due_on: Option<NaiveDate>,
}

#[derive(Serialize)]
pub struct Counts {
    pub active_projects: i64,
    pub requiring_attention: i64,
    pub overdue_milestones: i64,
    pub outstanding_conditions: i64,
    pub at_risk_or_off_track: i64,
    pub overdue_actions: i64,
    pub deadlines_within_14_days: i64,
    pub awaiting_approval: i64,
    pub attention_required: i64,
    pub scope: &'static str,
}

#[derive(Serialize)]
pub struct PortfolioResponse {
    pub today: NaiveDate,
    pub timezone: String,
    pub counts: Counts,
    pub attention: Vec<AttentionBody>,
    pub projects: Vec<ProjectBody>,
    pub total: usize,
    pub last_opened_on: Option<NaiveDate>,
}

#[derive(Deserialize)]
pub struct PortfolioQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub health: Option<String>,
    pub attention: Option<String>,
    pub archived: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

pub async fn portfolio(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PortfolioQuery>,
) -> Result<Json<PortfolioResponse>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let member = require_membership(&state, user.id).await?;
    let today = workspace_today(&state.db, &member.timezone).await?;
    let rows = visible_projects(&state, member.workspace_id, user.id).await?;
    let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
    let milestones = load_milestones(&state, member.workspace_id, &ids).await?;
    let conditions = load_conditions(&state, member.workspace_id, &ids).await?;
    let actions = load_actions(&state, member.workspace_id, &ids).await?;

    let mut attention = Vec::new();
    let mut projects = Vec::new();
    for row in &rows {
        let project_milestones: Vec<_> = milestones
            .iter()
            .filter(|item| item.project_id == row.id)
            .cloned()
            .collect();
        let project_conditions: Vec<_> = conditions
            .iter()
            .filter(|item| item.project_id == row.id)
            .cloned()
            .collect();
        let project_actions: Vec<_> = actions
            .iter()
            .filter(|item| item.project_id == row.id)
            .cloned()
            .collect();
        let mut project_attention = Vec::new();
        for item in &project_milestones {
            if let Some(kind) = milestone_attention(item, today) {
                project_attention.push(AttentionBody {
                    kind,
                    rank: kind.rank(),
                    project_id: row.id,
                    project_name: row.name.clone(),
                    subject_type: "milestone",
                    subject_id: item.id,
                    label: item.name.clone(),
                    section: None,
                    due_on: effective_finish(item.forecast_finish, item.baseline_finish),
                });
            }
        }
        for item in &project_conditions {
            if let Some(kind) = condition_attention(item, today) {
                let label = item
                    .reference
                    .clone()
                    .map(|reference| format!("{reference} {title}", title = item.title))
                    .unwrap_or_else(|| item.title.clone());
                project_attention.push(AttentionBody {
                    kind,
                    rank: kind.rank(),
                    project_id: row.id,
                    project_name: row.name.clone(),
                    subject_type: "condition",
                    subject_id: item.id,
                    label,
                    section: Some(item.kind.clone()),
                    due_on: item.due_on,
                });
            }
        }
        for item in &project_actions {
            if let Some(kind) = action_attention(&item.status, item.due_on, today) {
                project_attention.push(AttentionBody {
                    kind,
                    rank: kind.rank(),
                    project_id: row.id,
                    project_name: row.name.clone(),
                    subject_type: "action",
                    subject_id: item.id,
                    label: item.description.clone(),
                    section: None,
                    due_on: item.due_on,
                });
            }
        }
        let next = next_milestone(&project_milestones, row.id).map(|item| NextMilestone {
            id: item.id,
            name: item.name.clone(),
            finish_on: effective_finish(item.forecast_finish, item.baseline_finish),
        });
        let body = ProjectBody {
            id: row.id,
            name: row.name.clone(),
            reference: row.reference.clone(),
            description: row.description.clone(),
            client_name: row.client_name.clone(),
            site: row.site.clone(),
            stage: row.stage.clone(),
            planning_reference: row.planning_reference.clone(),
            design_manager_user_id: row.design_manager_user_id,
            design_manager_name: row.design_manager_name.clone(),
            status: row.status.clone(),
            health: row.health.clone(),
            health_reason: row.health_reason.clone(),
            health_set_at: row.health_set_at,
            start_on: row.start_on,
            target_completion_on: row.target_completion_on,
            updated_at: row.updated_at,
            archived_at: row.archived_at,
            next_milestone: next,
            outstanding_conditions: project_conditions
                .iter()
                .filter(|item| item.status.is_outstanding())
                .count() as i64,
            overdue_milestones: project_attention
                .iter()
                .filter(|item| item.kind == AttentionKind::OverdueMilestone)
                .count() as i64,
            requires_attention: !project_attention.is_empty(),
            progress: progress_percent(&project_milestones),
        };
        if row.archived_at.is_none() {
            attention.extend(project_attention);
        }
        projects.push(body);
    }

    let active: Vec<_> = projects
        .iter()
        .filter(|project| project.archived_at.is_none())
        .collect();
    let counts = Counts {
        active_projects: active.len() as i64,
        requiring_attention: active
            .iter()
            .filter(|project| project.requires_attention)
            .count() as i64,
        overdue_milestones: active
            .iter()
            .map(|project| project.overdue_milestones)
            .sum(),
        outstanding_conditions: active
            .iter()
            .map(|project| project.outstanding_conditions)
            .sum(),
        at_risk_or_off_track: active
            .iter()
            .filter(|project| project.health == "at_risk" || project.health == "off_track")
            .count() as i64,
        overdue_actions: attention
            .iter()
            .filter(|item| item.kind == AttentionKind::OverdueAction)
            .count() as i64,
        deadlines_within_14_days: attention
            .iter()
            .filter(|item| item.kind == AttentionKind::DueSoon)
            .count() as i64,
        awaiting_approval: conditions
            .iter()
            .filter(|item| {
                active.iter().any(|project| project.id == item.project_id)
                    && matches!(
                        item.status,
                        ConditionStatus::Submitted | ConditionStatus::AwaitingResponse
                    )
            })
            .count() as i64,
        attention_required: attention.len() as i64,
        scope: "active",
    };
    attention.sort_by_key(|item| (item.rank, item.label.clone()));
    attention.truncate(40);

    let archived = query.archived.as_deref() == Some("1");
    let needle = query.q.as_deref().unwrap_or("").trim().to_lowercase();
    let mut filtered: Vec<ProjectBody> = projects
        .into_iter()
        .filter(|project| archived == project.archived_at.is_some())
        .filter(|project| {
            query
                .status
                .as_deref()
                .map(|status| status == project.status)
                .unwrap_or(true)
        })
        .filter(|project| {
            query
                .health
                .as_deref()
                .map(|health| health == project.health)
                .unwrap_or(true)
        })
        .filter(|project| {
            if query.attention.as_deref() == Some("1") {
                project.requires_attention
            } else {
                true
            }
        })
        .filter(|project| {
            if needle.is_empty() {
                return true;
            }
            [
                Some(project.name.as_str()),
                project.reference.as_deref(),
                project.client_name.as_deref(),
                project.site.as_deref(),
            ]
            .into_iter()
            .flatten()
            .any(|value| value.to_lowercase().contains(&needle))
        })
        .collect();

    match query.sort.as_deref().unwrap_or("updated") {
        "name" => filtered.sort_by_key(|project| project.name.to_lowercase()),
        "health" => filtered.sort_by_key(|project| health_order(&project.health)),
        "next_milestone" => filtered.sort_by_key(|project| {
            project
                .next_milestone
                .as_ref()
                .and_then(|item| item.finish_on)
                .unwrap_or(NaiveDate::MAX)
        }),
        "updated" => filtered.sort_by_key(|project| std::cmp::Reverse(project.updated_at)),
        other => {
            return Err(ApiError::invalid(format!(
                "Sort '{other}' is not available."
            )))
        }
    }

    let total = filtered.len();
    let offset = query.offset.unwrap_or(0).max(0) as usize;
    let limit = query.limit.unwrap_or(50).clamp(1, 100) as usize;
    let projects = filtered.into_iter().skip(offset).take(limit).collect();

    let last_opened_on = sqlx::query_scalar(
        "select (timezone($2, created_at))::date
         from sessions
         where user_id = $1
         order by created_at desc
         offset 1
         limit 1",
    )
    .bind(user.id)
    .bind(&member.timezone)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| ApiError::database())?;

    Ok(Json(PortfolioResponse {
        today,
        timezone: member.timezone,
        counts,
        attention,
        projects,
        total,
        last_opened_on,
    }))
}

fn progress_percent(items: &[MilestoneView]) -> i64 {
    if items.is_empty() {
        return 0;
    }
    let done = items
        .iter()
        .filter(|item| item.status == MilestoneStatus::Completed)
        .count();
    ((done * 100) / items.len()) as i64
}

fn health_order(health: &str) -> u8 {
    match health {
        "off_track" => 0,
        "at_risk" => 1,
        "on_track" => 2,
        _ => 3,
    }
}

async fn visible_projects(
    state: &AppState,
    workspace_id: Uuid,
    user_id: Uuid,
) -> Result<Vec<ProjectRow>, ApiError> {
    sqlx::query_as(
        "select p.id, p.name, p.reference, p.description, p.client_name, p.site, p.stage,
                p.planning_reference, p.design_manager_user_id, u.name as design_manager_name,
                p.status, p.health, p.health_reason, p.health_set_at, p.start_on,
                p.target_completion_on, p.updated_at, p.archived_at
         from projects p
         left join users u on u.id = p.design_manager_user_id
         where p.workspace_id = $1
           and (
             exists (
               select 1 from workspace_members m
               where m.workspace_id = p.workspace_id and m.user_id = $2 and m.role = 'owner'
             )
             or exists (
               select 1 from project_members pm
               where pm.project_id = p.id and pm.user_id = $2
             )
           )
         order by p.updated_at desc",
    )
    .bind(workspace_id)
    .bind(user_id)
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        tracing::warn!(%error, "project list failed");
        ApiError::database()
    })
}

async fn load_milestones(
    state: &AppState,
    workspace_id: Uuid,
    ids: &[Uuid],
) -> Result<Vec<MilestoneView>, ApiError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<
        _,
        (
            Uuid,
            Uuid,
            String,
            Option<NaiveDate>,
            Option<NaiveDate>,
            String,
        ),
    >(
        "select id, project_id, name, baseline_finish, forecast_finish, status
         from milestones
         where workspace_id = $1 and project_id = any($2)",
    )
    .bind(workspace_id)
    .bind(ids)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(rows
        .into_iter()
        .filter_map(
            |(id, project_id, name, baseline_finish, forecast_finish, status)| {
                Some(MilestoneView {
                    id,
                    project_id,
                    name,
                    baseline_finish,
                    forecast_finish,
                    status: MilestoneStatus::parse(&status)?,
                })
            },
        )
        .collect())
}

#[derive(Clone)]
struct ActionView {
    id: Uuid,
    project_id: Uuid,
    description: String,
    status: String,
    due_on: Option<NaiveDate>,
}

async fn load_actions(
    state: &AppState,
    workspace_id: Uuid,
    ids: &[Uuid],
) -> Result<Vec<ActionView>, ApiError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, (Uuid, Uuid, String, String, Option<NaiveDate>)>(
        "select id, project_id, description, status, due_on
         from actions
         where workspace_id = $1 and project_id = any($2)",
    )
    .bind(workspace_id)
    .bind(ids)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(rows
        .into_iter()
        .map(|(id, project_id, description, status, due_on)| ActionView {
            id,
            project_id,
            description,
            status,
            due_on,
        })
        .collect())
}

async fn load_conditions(
    state: &AppState,
    workspace_id: Uuid,
    ids: &[Uuid],
) -> Result<Vec<ConditionView>, ApiError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<
        _,
        (
            Uuid,
            Uuid,
            String,
            Option<String>,
            String,
            Option<NaiveDate>,
            Option<String>,
            String,
        ),
    >(
        "select id, project_id, title, reference, status, due_on, trigger_kind, kind
         from conditions
         where workspace_id = $1 and project_id = any($2)",
    )
    .bind(workspace_id)
    .bind(ids)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(rows
        .into_iter()
        .filter_map(
            |(id, project_id, title, reference, status, due_on, trigger_kind, kind)| {
                Some(ConditionView {
                    id,
                    project_id,
                    title,
                    reference,
                    status: ConditionStatus::parse(&status)?,
                    due_on,
                    trigger_kind,
                    kind,
                })
            },
        )
        .collect())
}

#[derive(Deserialize)]
pub struct ProjectWrite {
    pub name: String,
    pub reference: Option<String>,
    pub description: Option<String>,
    pub client_name: Option<String>,
    pub site: Option<String>,
    pub stage: Option<String>,
    pub planning_reference: Option<String>,
    pub status: Option<String>,
    pub start_on: Option<NaiveDate>,
    pub target_completion_on: Option<NaiveDate>,
    pub health: Option<String>,
    pub health_reason: Option<String>,
    pub design_manager_user_id: Option<Uuid>,
}

pub async fn create_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<ProjectWrite>,
) -> Result<(StatusCode, Json<serde_json::Value>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let member = require_membership(&state, user.id).await?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(ApiError::invalid("The project needs a name."));
    }
    let id = Uuid::now_v7();
    let programme_id = Uuid::now_v7();
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into projects (
            id, workspace_id, name, reference, description, client_name, site, stage,
            planning_reference, design_manager_user_id, status, start_on, target_completion_on
         ) values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'proposed', $11, $12)",
    )
    .bind(id)
    .bind(member.workspace_id)
    .bind(name)
    .bind(blank_to_none(body.reference))
    .bind(blank_to_none(body.description))
    .bind(blank_to_none(body.client_name))
    .bind(blank_to_none(body.site))
    .bind(blank_to_none(body.stage))
    .bind(blank_to_none(body.planning_reference))
    .bind(user.id)
    .bind(body.start_on)
    .bind(body.target_completion_on)
    .execute(&mut *tx)
    .await
    .map_err(|error| {
        tracing::warn!(%error, "project insert failed");
        ApiError::database()
    })?;
    sqlx::query(
        "insert into programmes (id, workspace_id, project_id, name) values ($1, $2, $3, 'Programme')",
    )
    .bind(programme_id)
    .bind(member.workspace_id)
    .bind(id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into project_members (workspace_id, project_id, user_id, role)
         values ($1, $2, $3, 'editor')",
    )
    .bind(member.workspace_id)
    .bind(id)
    .bind(user.id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    record_activity(
        &mut tx,
        member.workspace_id,
        id,
        user.id,
        "Created the project.",
        "project",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({ "id": id, "programme_id": programme_id })),
    ))
}

pub async fn update_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<ProjectWrite>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, id).await?;
    require_write(&access)?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(ApiError::invalid("The project needs a name."));
    }
    let status = body.status.as_deref().unwrap_or("active");
    if !matches!(status, "proposed" | "active" | "on_hold" | "completed") {
        return Err(ApiError::invalid(
            "Choose a project status other than archived.",
        ));
    }
    let health = body.health.as_deref().unwrap_or("not_assessed");
    if !matches!(
        health,
        "not_assessed" | "on_track" | "at_risk" | "off_track"
    ) {
        return Err(ApiError::invalid("Choose a health state."));
    }
    let reason = blank_to_none(body.health_reason);
    if health != "not_assessed" && reason.is_none() {
        return Err(ApiError::invalid("A health judgement needs a reason."));
    }
    let (health_reason, health_set_by, health_set_at) = if health == "not_assessed" {
        (None, None, None)
    } else {
        (reason, Some(user.id), Some(Utc::now()))
    };

    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    let updated = sqlx::query(
        "update projects set
            name = $3,
            reference = $4,
            description = $5,
            client_name = $6,
            site = $7,
            stage = $8,
            planning_reference = $9,
            status = $10,
            start_on = $11,
            target_completion_on = $12,
            health = $13,
            health_reason = $14,
            health_set_by = $15,
            health_set_at = $16,
            design_manager_user_id = coalesce($17, design_manager_user_id),
            archived_at = null
         where id = $1 and workspace_id = $2 and status <> 'archived'",
    )
    .bind(id)
    .bind(access.workspace_id)
    .bind(name)
    .bind(blank_to_none(body.reference))
    .bind(blank_to_none(body.description))
    .bind(blank_to_none(body.client_name))
    .bind(blank_to_none(body.site))
    .bind(blank_to_none(body.stage))
    .bind(blank_to_none(body.planning_reference))
    .bind(status)
    .bind(body.start_on)
    .bind(body.target_completion_on)
    .bind(health)
    .bind(health_reason)
    .bind(health_set_by)
    .bind(health_set_at)
    .bind(body.design_manager_user_id)
    .execute(&mut *tx)
    .await
    .map_err(|error| {
        tracing::warn!(%error, "project update failed");
        if error.to_string().contains("projects_health") {
            ApiError::invalid("A health judgement needs a reason.")
        } else {
            ApiError::database()
        }
    })?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::invalid(
            "Restore an archived project before editing it.",
        ));
    }
    let summary = if health == "not_assessed" {
        "Updated the project.".to_string()
    } else {
        format!("Updated the project and set health to {health}.")
    };
    record_activity(
        &mut tx,
        access.workspace_id,
        id,
        user.id,
        &summary,
        "project",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok(Json(serde_json::json!({ "id": id })))
}

pub async fn archive_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    set_archived(&state, &headers, id, true).await
}

pub async fn restore_project(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    set_archived(&state, &headers, id, false).await
}

async fn set_archived(
    state: &AppState,
    headers: &HeaderMap,
    id: Uuid,
    archived: bool,
) -> Result<StatusCode, ApiError> {
    let user = current_user(state, headers).await?;
    let access = project_access(state, user.id, id).await?;
    require_write(&access)?;
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    if archived {
        sqlx::query(
            "update projects
             set status = 'archived', archived_at = now()
             where id = $1 and workspace_id = $2",
        )
        .bind(id)
        .bind(access.workspace_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    } else {
        sqlx::query(
            "update projects
             set status = 'active', archived_at = null
             where id = $1 and workspace_id = $2",
        )
        .bind(id)
        .bind(access.workspace_id)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    }
    record_activity(
        &mut tx,
        access.workspace_id,
        id,
        user.id,
        if archived {
            "Archived the project."
        } else {
            "Restored the project."
        },
        "project",
        Some(id),
    )
    .await?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
pub struct OverviewResponse {
    pub project: ProjectBody,
    pub can_write: bool,
    pub members: Vec<crate::auth::MemberBody>,
    pub programme: ProgrammeSummary,
    pub conditions: ConditionSummary,
    pub notes: Vec<NoteSnippet>,
    pub attention: Vec<AttentionBody>,
    pub activity: Vec<ActivitySnippet>,
    pub today: NaiveDate,
}

#[derive(Serialize)]
pub struct ProgrammeSummary {
    pub id: Uuid,
    pub completed: i64,
    pub total: i64,
    pub overdue: i64,
    pub current_version: Option<String>,
}

#[derive(Serialize)]
pub struct ConditionSummary {
    pub total: i64,
    pub outstanding: i64,
    pub overdue: i64,
    pub discharged: i64,
}

#[derive(Serialize)]
pub struct NoteSnippet {
    pub id: Uuid,
    pub category: String,
    pub title: Option<String>,
    pub body: String,
    pub author_name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct ActivitySnippet {
    pub id: Uuid,
    pub summary: String,
    pub subject_type: String,
    pub subject_id: Option<Uuid>,
    pub actor_name: String,
    pub created_at: DateTime<Utc>,
}

pub async fn project_overview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<OverviewResponse>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let access = project_access(&state, user.id, id).await?;
    let today = workspace_today(&state.db, &access.timezone).await?;
    let rows = visible_projects(&state, access.workspace_id, user.id).await?;
    let row = rows
        .iter()
        .find(|row| row.id == id)
        .ok_or_else(ApiError::not_found)?;
    let milestones = load_milestones(&state, access.workspace_id, &[id]).await?;
    let conditions = load_conditions(&state, access.workspace_id, &[id]).await?;
    let actions = load_actions(&state, access.workspace_id, &[id]).await?;
    let mut attention = Vec::new();
    for item in &milestones {
        if let Some(kind) = milestone_attention(item, today) {
            attention.push(AttentionBody {
                kind,
                rank: kind.rank(),
                project_id: id,
                project_name: row.name.clone(),
                subject_type: "milestone",
                subject_id: item.id,
                label: item.name.clone(),
                section: None,
                due_on: effective_finish(item.forecast_finish, item.baseline_finish),
            });
        }
    }
    for item in &conditions {
        if let Some(kind) = condition_attention(item, today) {
            attention.push(AttentionBody {
                kind,
                rank: kind.rank(),
                project_id: id,
                project_name: row.name.clone(),
                subject_type: "condition",
                subject_id: item.id,
                label: item.title.clone(),
                section: Some(item.kind.clone()),
                due_on: item.due_on,
            });
        }
    }
    for item in &actions {
        if let Some(kind) = action_attention(&item.status, item.due_on, today) {
            attention.push(AttentionBody {
                kind,
                rank: kind.rank(),
                project_id: id,
                project_name: row.name.clone(),
                subject_type: "action",
                subject_id: item.id,
                label: item.description.clone(),
                section: None,
                due_on: item.due_on,
            });
        }
    }
    attention.sort_by_key(|item| (item.rank, item.label.clone()));
    let next = next_milestone(&milestones, id).map(|item| NextMilestone {
        id: item.id,
        name: item.name.clone(),
        finish_on: effective_finish(item.forecast_finish, item.baseline_finish),
    });
    let project = ProjectBody {
        id: row.id,
        name: row.name.clone(),
        reference: row.reference.clone(),
        description: row.description.clone(),
        client_name: row.client_name.clone(),
        site: row.site.clone(),
        stage: row.stage.clone(),
        planning_reference: row.planning_reference.clone(),
        design_manager_user_id: row.design_manager_user_id,
        design_manager_name: row.design_manager_name.clone(),
        status: row.status.clone(),
        health: row.health.clone(),
        health_reason: row.health_reason.clone(),
        health_set_at: row.health_set_at,
        start_on: row.start_on,
        target_completion_on: row.target_completion_on,
        updated_at: row.updated_at,
        archived_at: row.archived_at,
        next_milestone: next,
        outstanding_conditions: conditions
            .iter()
            .filter(|item| item.status.is_outstanding())
            .count() as i64,
        overdue_milestones: attention
            .iter()
            .filter(|item| item.kind == AttentionKind::OverdueMilestone)
            .count() as i64,
        requires_attention: !attention.is_empty(),
        progress: progress_percent(&milestones),
    };
    let programme_id: Uuid = sqlx::query_scalar(
        "select id from programmes where workspace_id = $1 and project_id = $2 order by created_at limit 1",
    )
    .bind(access.workspace_id)
    .bind(id)
    .fetch_one(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let current_version: Option<String> = sqlx::query_scalar(
        "select label from programme_versions
         where programme_id = $1 and is_current
         limit 1",
    )
    .bind(programme_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let members = sqlx::query_as::<_, (Uuid, String, String, String)>(
        "select u.id, u.name, u.email, pm.role
         from project_members pm
         join users u on u.id = pm.user_id
         where pm.project_id = $1
         order by u.name",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let notes = sqlx::query_as::<_, (Uuid, String, Option<String>, String, String, DateTime<Utc>)>(
        "select n.id, n.category, n.title, n.body, u.name, n.created_at
         from project_notes n
         join users u on u.id = n.author_id
         where n.project_id = $1 and n.deleted_at is null
         order by n.created_at desc
         limit 5",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let activity =
        sqlx::query_as::<_, (Uuid, String, String, Option<Uuid>, String, DateTime<Utc>)>(
            "select e.id, e.summary, e.subject_type, e.subject_id, u.name, e.created_at
         from activity_events e
         join users u on u.id = e.actor_user_id
         where e.project_id = $1
         order by e.created_at desc
         limit 8",
        )
        .bind(id)
        .fetch_all(&state.db)
        .await
        .map_err(|_| ApiError::database())?;
    let overdue_conditions = attention
        .iter()
        .filter(|item| item.kind == AttentionKind::OverdueCondition)
        .count() as i64;
    Ok(Json(OverviewResponse {
        can_write: access.can_write,
        programme: ProgrammeSummary {
            id: programme_id,
            completed: milestones
                .iter()
                .filter(|item| item.status == MilestoneStatus::Completed)
                .count() as i64,
            total: milestones.len() as i64,
            overdue: project.overdue_milestones,
            current_version,
        },
        conditions: ConditionSummary {
            total: conditions.len() as i64,
            outstanding: project.outstanding_conditions,
            overdue: overdue_conditions,
            discharged: conditions
                .iter()
                .filter(|item| item.status == ConditionStatus::Discharged)
                .count() as i64,
        },
        members: members
            .into_iter()
            .map(|(user_id, name, email, role)| crate::auth::MemberBody {
                user_id,
                name,
                email,
                role,
            })
            .collect(),
        notes: notes
            .into_iter()
            .map(
                |(id, category, title, body, author_name, created_at)| NoteSnippet {
                    id,
                    category,
                    title,
                    body,
                    author_name,
                    created_at,
                },
            )
            .collect(),
        activity: activity
            .into_iter()
            .map(
                |(id, summary, subject_type, subject_id, actor_name, created_at)| ActivitySnippet {
                    id,
                    summary,
                    subject_type,
                    subject_id,
                    actor_name,
                    created_at,
                },
            )
            .collect(),
        project,
        attention,
        today,
    }))
}
