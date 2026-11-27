use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ApiError;
use crate::state::{
    clear_cookie, cookie_header, current_user, hash_password, hash_token, membership, new_token,
    normalize_email, password_matches, send_magic_link, session_cookie, AppState, CurrentUser,
    Membership,
};

#[derive(Deserialize)]
pub struct MagicLinkBody {
    pub email: String,
}

#[derive(Deserialize)]
pub struct SessionBody {
    pub token: String,
}

#[derive(Serialize)]
pub struct Accepted {
    pub status: &'static str,
}

#[derive(Serialize)]
pub struct MeResponse {
    pub user: UserBody,
    pub workspace: Option<WorkspaceBody>,
    pub email_delivery: &'static str,
}

#[derive(Serialize)]
pub struct UserBody {
    pub id: Uuid,
    pub email: String,
    pub name: String,
}

#[derive(Serialize)]
pub struct WorkspaceBody {
    pub id: Uuid,
    pub name: String,
    pub timezone: String,
    pub role: String,
}

pub async fn request_magic_link(
    State(state): State<AppState>,
    Json(body): Json<MagicLinkBody>,
) -> Result<Json<Accepted>, ApiError> {
    let Some(email) = normalize_email(&body.email) else {
        return Err(ApiError::invalid("Enter a valid email address."));
    };

    let recent: i64 = sqlx::query_scalar(
        "select count(*) from magic_links
         where email = $1 and created_at > now() - interval '1 hour'",
    )
    .bind(&email)
    .fetch_one(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    if recent >= 5 {
        return Ok(Json(Accepted { status: "accepted" }));
    }

    let known_user: bool =
        sqlx::query_scalar("select exists(select 1 from users where email = $1)")
            .bind(&email)
            .fetch_one(&state.db)
            .await
            .map_err(|_| ApiError::database())?;
    let invited: bool = sqlx::query_scalar(
        "select exists(
            select 1 from invitations
            where email = $1 and accepted_at is null and expires_at > now()
         )",
    )
    .bind(&email)
    .fetch_one(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let members: i64 = sqlx::query_scalar("select count(*) from workspace_members")
        .fetch_one(&state.db)
        .await
        .map_err(|_| ApiError::database())?;
    let bootstrap = members == 0 && state.bootstrap_email.as_deref() == Some(email.as_str());
    if !known_user && !invited && !bootstrap {
        return Ok(Json(Accepted { status: "accepted" }));
    }

    let (token, hash) = new_token();
    sqlx::query(
        "insert into magic_links (id, email, token_hash, expires_at)
         values ($1, $2, $3, $4)",
    )
    .bind(Uuid::now_v7())
    .bind(&email)
    .bind(hash)
    .bind(Utc::now() + Duration::minutes(20))
    .execute(&state.db)
    .await
    .map_err(|_| ApiError::database())?;

    let link = format!("{}/sign-in/complete?token={token}", state.app_url);
    send_magic_link(&state, &email, &link).await?;
    Ok(Json(Accepted { status: "accepted" }))
}

pub async fn create_session(
    State(state): State<AppState>,
    Json(body): Json<SessionBody>,
) -> Result<
    (
        StatusCode,
        [(axum::http::HeaderName, axum::http::HeaderValue); 1],
        Json<MeResponse>,
    ),
    ApiError,
> {
    let token = body.token.trim();
    if token.len() < 32 {
        return Err(ApiError::invalid("That sign-in link is not valid."));
    }
    let hash = hash_token(token);

    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    let email: Option<String> = sqlx::query_scalar(
        "update magic_links
         set consumed_at = now()
         where token_hash = $1 and consumed_at is null and expires_at > now()
         returning email",
    )
    .bind(&hash)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    let Some(email) = email else {
        return Err(ApiError::invalid("That sign-in link has expired."));
    };

    let user = ensure_user(&mut tx, &email).await?;
    ensure_access(&state, &mut tx, &user).await?;
    let (session_token, session_hash) = new_token();
    sqlx::query(
        "insert into sessions (id, user_id, token_hash, expires_at)
         values ($1, $2, $3, $4)",
    )
    .bind(Uuid::now_v7())
    .bind(user.id)
    .bind(session_hash)
    .bind(Utc::now() + Duration::days(14))
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    tx.commit().await.map_err(|_| ApiError::database())?;

    let me = me_body(&state.db, &user, state.email_configured()).await?;
    let cookie = session_cookie(&session_token, state.cookie_secure());
    Ok((
        StatusCode::OK,
        [(axum::http::header::SET_COOKIE, cookie_header(cookie))],
        Json(me),
    ))
}

#[derive(Deserialize)]
pub struct PasswordBody {
    pub email: String,
    pub password: String,
}

pub async fn password_login(
    State(state): State<AppState>,
    Json(body): Json<PasswordBody>,
) -> Result<
    (
        StatusCode,
        [(axum::http::HeaderName, axum::http::HeaderValue); 1],
        Json<MeResponse>,
    ),
    ApiError,
> {
    let Some(email) = normalize_email(&body.email) else {
        return Err(credentials());
    };
    if body.password.len() < 8 || body.password.len() > 200 {
        return Err(credentials());
    }

    let existing = sqlx::query_as::<_, (Uuid, String, Option<String>)>(
        "select id, name, password_hash from users where email = $1",
    )
    .bind(&email)
    .fetch_optional(&state.db)
    .await
    .map_err(|_| ApiError::database())?;

    if let Some((id, name, hash)) = existing {
        let bootstrap = bootstrap_password(&state, &email, &body.password);
        let recognised = match hash.as_deref() {
            Some(encoded) => password_matches(&body.password, encoded),
            None => bootstrap,
        };
        if !recognised {
            let _ = password_matches(&body.password, dummy_password_hash());
            return Err(credentials());
        }
        if hash.is_none() {
            let password_hash = hash_password(&body.password)?;
            sqlx::query("update users set password_hash = $2 where id = $1")
                .bind(id)
                .bind(password_hash)
                .execute(&state.db)
                .await
                .map_err(|_| ApiError::database())?;
        }
        let user = CurrentUser { id, email, name };
        return open_session(&state, &user).await;
    }

    let _ = password_matches(&body.password, dummy_password_hash());
    let bootstrap = bootstrap_password(&state, &email, &body.password);
    if !bootstrap {
        return Err(credentials());
    }

    let password_hash = hash_password(&body.password)?;
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query("select pg_advisory_xact_lock(81421)")
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    let members: i64 = sqlx::query_scalar("select count(*) from workspace_members")
        .fetch_one(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    if members != 0 {
        return Err(credentials());
    }
    let user = ensure_user(&mut tx, &email).await?;
    sqlx::query("update users set password_hash = $2 where id = $1")
        .bind(user.id)
        .bind(&password_hash)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::database())?;
    ensure_access(&state, &mut tx, &user).await?;
    let (session_token, session_hash) = new_token();
    sqlx::query(
        "insert into sessions (id, user_id, token_hash, expires_at)
         values ($1, $2, $3, $4)",
    )
    .bind(Uuid::now_v7())
    .bind(user.id)
    .bind(session_hash)
    .bind(Utc::now() + Duration::days(14))
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    session_response(&state, &user, &session_token).await
}

async fn open_session(
    state: &AppState,
    user: &CurrentUser,
) -> Result<
    (
        StatusCode,
        [(axum::http::HeaderName, axum::http::HeaderValue); 1],
        Json<MeResponse>,
    ),
    ApiError,
> {
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    ensure_access(state, &mut tx, user).await?;
    let (session_token, session_hash) = new_token();
    sqlx::query(
        "insert into sessions (id, user_id, token_hash, expires_at)
         values ($1, $2, $3, $4)",
    )
    .bind(Uuid::now_v7())
    .bind(user.id)
    .bind(session_hash)
    .bind(Utc::now() + Duration::days(14))
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    tx.commit().await.map_err(|_| ApiError::database())?;
    session_response(state, user, &session_token).await
}

async fn session_response(
    state: &AppState,
    user: &CurrentUser,
    session_token: &str,
) -> Result<
    (
        StatusCode,
        [(axum::http::HeaderName, axum::http::HeaderValue); 1],
        Json<MeResponse>,
    ),
    ApiError,
> {
    let me = me_body(&state.db, user, state.email_configured()).await?;
    let cookie = session_cookie(session_token, state.cookie_secure());
    Ok((
        StatusCode::OK,
        [(axum::http::header::SET_COOKIE, cookie_header(cookie))],
        Json(me),
    ))
}

fn bootstrap_password(state: &AppState, email: &str, password: &str) -> bool {
    state.bootstrap_email.as_deref() == Some(email)
        && state
            .bootstrap_password
            .as_deref()
            .is_some_and(|expected| secrets_equal(password, expected))
}

fn credentials() -> ApiError {
    ApiError::new(
        StatusCode::UNAUTHORIZED,
        "unauthorised",
        "The email or password is not recognised.",
    )
}

fn secrets_equal(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right)
        .fold(0u8, |diff, (a, b)| diff | (a ^ b))
        == 0
}

fn dummy_password_hash() -> &'static str {
    use std::sync::OnceLock;
    static DUMMY: OnceLock<String> = OnceLock::new();
    DUMMY.get_or_init(|| hash_password("dummy-password-value").unwrap_or_else(|_| String::new()))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<
    (
        StatusCode,
        [(axum::http::HeaderName, axum::http::HeaderValue); 1],
    ),
    ApiError,
> {
    if let Some(token) = crate::state::read_session_token(&headers) {
        let hash = hash_token(&token);
        sqlx::query("delete from sessions where token_hash = $1")
            .bind(hash)
            .execute(&state.db)
            .await
            .map_err(|_| ApiError::database())?;
    }
    Ok((
        StatusCode::NO_CONTENT,
        [(
            axum::http::header::SET_COOKIE,
            cookie_header(clear_cookie(state.cookie_secure())),
        )],
    ))
}

pub async fn me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<MeResponse>, ApiError> {
    let user = current_user(&state, &headers).await?;
    Ok(Json(
        me_body(&state.db, &user, state.email_configured()).await?,
    ))
}

async fn me_body(
    db: &PgPool,
    user: &CurrentUser,
    email_configured: bool,
) -> Result<MeResponse, ApiError> {
    let workspace = membership_body(db, user.id).await?;
    Ok(MeResponse {
        user: UserBody {
            id: user.id,
            email: user.email.clone(),
            name: user.name.clone(),
        },
        workspace,
        email_delivery: if email_configured {
            "configured"
        } else {
            "not_configured"
        },
    })
}

async fn membership_body(db: &PgPool, user_id: Uuid) -> Result<Option<WorkspaceBody>, ApiError> {
    let row = sqlx::query_as::<_, (Uuid, String, String, String)>(
        "select w.id, w.name, w.timezone, m.role
         from workspace_members m
         join workspaces w on w.id = m.workspace_id
         where m.user_id = $1
         order by case when m.role = 'owner' then 0 else 1 end, m.created_at
         limit 1",
    )
    .bind(user_id)
    .fetch_optional(db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(row.map(|(id, name, timezone, role)| WorkspaceBody {
        id,
        name,
        timezone,
        role,
    }))
}

async fn ensure_user(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    email: &str,
) -> Result<CurrentUser, ApiError> {
    if let Some((id, name)) =
        sqlx::query_as::<_, (Uuid, String)>("select id, name from users where email = $1")
            .bind(email)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|_| ApiError::database())?
    {
        return Ok(CurrentUser {
            id,
            email: email.to_string(),
            name,
        });
    }
    let id = Uuid::now_v7();
    let name = display_name(email);
    sqlx::query("insert into users (id, email, name) values ($1, $2, $3)")
        .bind(id)
        .bind(email)
        .bind(&name)
        .execute(&mut **tx)
        .await
        .map_err(|_| ApiError::database())?;
    Ok(CurrentUser {
        id,
        email: email.to_string(),
        name,
    })
}

fn display_name(email: &str) -> String {
    let local = email.split('@').next().unwrap_or("Member");
    let mut chars = local.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => "Member".to_string(),
    }
}

async fn ensure_access(
    state: &AppState,
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user: &CurrentUser,
) -> Result<(), ApiError> {
    sqlx::query("select pg_advisory_xact_lock(81421)")
        .execute(&mut **tx)
        .await
        .map_err(|_| ApiError::database())?;

    let already: bool =
        sqlx::query_scalar("select exists(select 1 from workspace_members where user_id = $1)")
            .bind(user.id)
            .fetch_one(&mut **tx)
            .await
            .map_err(|_| ApiError::database())?;

    if !already && state.bootstrap_email.as_deref() == Some(user.email.as_str()) {
        let members: i64 = sqlx::query_scalar("select count(*) from workspace_members")
            .fetch_one(&mut **tx)
            .await
            .map_err(|_| ApiError::database())?;
        if members == 0 {
            let workspace_id = Uuid::now_v7();
            sqlx::query("insert into workspaces (id, name) values ($1, 'Design Manager Hub')")
                .bind(workspace_id)
                .execute(&mut **tx)
                .await
                .map_err(|_| ApiError::database())?;
            sqlx::query(
                "insert into workspace_members (workspace_id, user_id, role)
                 values ($1, $2, 'owner')",
            )
            .bind(workspace_id)
            .bind(user.id)
            .execute(&mut **tx)
            .await
            .map_err(|_| ApiError::database())?;
        }
    }

    let invites = sqlx::query_as::<_, (Uuid, Option<Uuid>, Option<String>)>(
        "update invitations
         set accepted_at = now()
         where email = $1 and accepted_at is null and expires_at > now()
         returning workspace_id, project_id, project_role",
    )
    .bind(&user.email)
    .fetch_all(&mut **tx)
    .await
    .map_err(|_| ApiError::database())?;

    for (workspace_id, project_id, project_role) in invites {
        sqlx::query(
            "insert into workspace_members (workspace_id, user_id, role)
             values ($1, $2, 'member')
             on conflict do nothing",
        )
        .bind(workspace_id)
        .bind(user.id)
        .execute(&mut **tx)
        .await
        .map_err(|_| ApiError::database())?;
        if let (Some(project_id), Some(role)) = (project_id, project_role) {
            sqlx::query(
                "insert into project_members (workspace_id, project_id, user_id, role)
                 values ($1, $2, $3, $4)
                 on conflict (project_id, user_id) do update set role = excluded.role",
            )
            .bind(workspace_id)
            .bind(project_id)
            .bind(user.id)
            .bind(role)
            .execute(&mut **tx)
            .await
            .map_err(|_| ApiError::database())?;
        }
    }

    let joined: bool =
        sqlx::query_scalar("select exists(select 1 from workspace_members where user_id = $1)")
            .bind(user.id)
            .fetch_one(&mut **tx)
            .await
            .map_err(|_| ApiError::database())?;
    if joined {
        Ok(())
    } else {
        Err(ApiError::forbidden())
    }
}

#[derive(Deserialize)]
pub struct InviteBody {
    pub email: String,
    pub project_id: Option<Uuid>,
    pub project_role: Option<String>,
}

pub async fn create_invitation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<InviteBody>,
) -> Result<(StatusCode, Json<Accepted>), ApiError> {
    let user = current_user(&state, &headers).await?;
    let member = require_owner(&state, user.id).await?;
    let Some(email) = normalize_email(&body.email) else {
        return Err(ApiError::invalid("Enter a valid email address."));
    };
    if email == user.email {
        return Err(ApiError::invalid("You are already in this workspace."));
    }
    let project_role = match body.project_role.as_deref() {
        None => None,
        Some("editor") => Some("editor"),
        Some("viewer") => Some("viewer"),
        Some(_) => return Err(ApiError::invalid("Choose editor or viewer.")),
    };
    if body.project_id.is_some() != project_role.is_some() {
        return Err(ApiError::invalid(
            "A project invitation needs both a project and a role.",
        ));
    }
    if let Some(project_id) = body.project_id {
        let exists: bool = sqlx::query_scalar(
            "select exists(select 1 from projects where id = $1 and workspace_id = $2)",
        )
        .bind(project_id)
        .bind(member.workspace_id)
        .fetch_one(&state.db)
        .await
        .map_err(|_| ApiError::database())?;
        if !exists {
            return Err(ApiError::not_found());
        }
    }

    let (token, hash) = new_token();
    let mut tx = state.db.begin().await.map_err(|_| ApiError::database())?;
    sqlx::query(
        "delete from invitations
         where workspace_id = $1 and email = $2 and accepted_at is null",
    )
    .bind(member.workspace_id)
    .bind(&email)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    sqlx::query(
        "insert into invitations
         (id, workspace_id, email, project_id, project_role, token_hash, invited_by, expires_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(Uuid::now_v7())
    .bind(member.workspace_id)
    .bind(&email)
    .bind(body.project_id)
    .bind(project_role)
    .bind(&hash)
    .bind(user.id)
    .bind(Utc::now() + Duration::days(7))
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;

    sqlx::query(
        "insert into magic_links (id, email, token_hash, expires_at)
         values ($1, $2, $3, $4)",
    )
    .bind(Uuid::now_v7())
    .bind(&email)
    .bind(&hash)
    .bind(Utc::now() + Duration::days(7))
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::database())?;
    tx.commit().await.map_err(|_| ApiError::database())?;

    let link = format!("{}/sign-in/complete?token={token}", state.app_url);
    send_magic_link(&state, &email, &link).await?;
    Ok((StatusCode::CREATED, Json(Accepted { status: "invited" })))
}

async fn require_owner(state: &AppState, user_id: Uuid) -> Result<Membership, ApiError> {
    let member = membership(state, user_id)
        .await?
        .ok_or_else(ApiError::forbidden)?;
    if member.role == "owner" {
        Ok(member)
    } else {
        Err(ApiError::forbidden())
    }
}

#[derive(Serialize)]
pub struct WorkspaceDetail {
    pub id: Uuid,
    pub name: String,
    pub timezone: String,
    pub role: String,
    pub email_delivery: &'static str,
    pub members: Vec<MemberBody>,
    pub invitations: Vec<InvitationBody>,
}

#[derive(Serialize)]
pub struct MemberBody {
    pub user_id: Uuid,
    pub name: String,
    pub email: String,
    pub role: String,
}

#[derive(Serialize)]
pub struct InvitationBody {
    pub email: String,
    pub project_role: Option<String>,
    pub expires_at: chrono::DateTime<Utc>,
}

pub async fn get_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<WorkspaceDetail>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let member = membership(&state, user.id)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let members = sqlx::query_as::<_, (Uuid, String, String, String)>(
        "select u.id, u.name, u.email, m.role
         from workspace_members m
         join users u on u.id = m.user_id
         where m.workspace_id = $1
         order by u.name",
    )
    .bind(member.workspace_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    let invitations = sqlx::query_as::<_, (String, Option<String>, chrono::DateTime<Utc>)>(
        "select email, project_role, expires_at
         from invitations
         where workspace_id = $1 and accepted_at is null and expires_at > now()
         order by created_at desc",
    )
    .bind(member.workspace_id)
    .fetch_all(&state.db)
    .await
    .map_err(|_| ApiError::database())?;
    Ok(Json(WorkspaceDetail {
        id: member.workspace_id,
        name: member.workspace_name,
        timezone: member.timezone,
        role: member.role,
        email_delivery: if state.email_configured() {
            "configured"
        } else {
            "not_configured"
        },
        members: members
            .into_iter()
            .map(|(user_id, name, email, role)| MemberBody {
                user_id,
                name,
                email,
                role,
            })
            .collect(),
        invitations: invitations
            .into_iter()
            .map(|(email, project_role, expires_at)| InvitationBody {
                email,
                project_role,
                expires_at,
            })
            .collect(),
    }))
}

#[derive(Deserialize)]
pub struct WorkspaceUpdate {
    pub name: Option<String>,
    pub timezone: Option<String>,
}

pub async fn update_workspace(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<WorkspaceUpdate>,
) -> Result<Json<WorkspaceDetail>, ApiError> {
    let user = current_user(&state, &headers).await?;
    let member = require_owner(&state, user.id).await?;
    if let Some(name) = body.name.as_deref() {
        if name.trim().is_empty() {
            return Err(ApiError::invalid("The workspace needs a name."));
        }
        sqlx::query("update workspaces set name = $2 where id = $1")
            .bind(member.workspace_id)
            .bind(name.trim())
            .execute(&state.db)
            .await
            .map_err(|_| ApiError::database())?;
    }
    if let Some(timezone) = body.timezone.as_deref() {
        let valid: bool =
            sqlx::query_scalar("select exists(select 1 from pg_timezone_names where name = $1)")
                .bind(timezone)
                .fetch_one(&state.db)
                .await
                .map_err(|_| ApiError::database())?;
        if !valid {
            return Err(ApiError::invalid("Choose a recognised timezone."));
        }
        sqlx::query("update workspaces set timezone = $2 where id = $1")
            .bind(member.workspace_id)
            .bind(timezone)
            .execute(&state.db)
            .await
            .map_err(|_| ApiError::database())?;
    }
    get_workspace(State(state), headers).await
}
