use axum::http::{HeaderMap, HeaderValue, StatusCode};
use chrono::NaiveDate;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::Config;
use crate::error::ApiError;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub app_url: String,
    pub cors_origin: String,
    pub bootstrap_email: Option<String>,
    pub bootstrap_password: Option<String>,
    pub resend_api_key: Option<String>,
    pub email_from: Option<String>,
    pub http: reqwest::Client,
}

impl AppState {
    pub fn from_config(config: &Config, db: PgPool) -> Self {
        Self {
            db,
            app_url: config.app_url.clone(),
            cors_origin: config.cors_origin.clone(),
            bootstrap_email: config.bootstrap_email.clone(),
            bootstrap_password: config.bootstrap_password.clone(),
            resend_api_key: config.resend_api_key.clone(),
            email_from: config.email_from.clone(),
            http: reqwest::Client::new(),
        }
    }

    pub fn cookie_secure(&self) -> bool {
        self.app_url.starts_with("https://")
    }

    pub fn email_configured(&self) -> bool {
        self.resend_api_key.is_some() && self.email_from.is_some()
    }
}

pub fn new_token() -> (String, String) {
    let mut bytes = [0u8; 32];
    rand::RngCore::fill_bytes(&mut rand::thread_rng(), &mut bytes);
    let token = hex::encode(bytes);
    let hash = hash_token(&token);
    (token, hash)
}

pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

pub fn hash_password(password: &str) -> Result<String, ApiError> {
    use argon2::password_hash::rand_core::OsRng;
    use argon2::password_hash::{PasswordHasher, SaltString};
    use argon2::Argon2;

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|_| ApiError::database())?;
    Ok(hash.to_string())
}

pub fn password_matches(password: &str, encoded: &str) -> bool {
    use argon2::password_hash::{PasswordHash, PasswordVerifier};
    use argon2::Argon2;

    let Ok(parsed) = PasswordHash::new(encoded) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

pub fn session_cookie(token: &str, secure: bool) -> String {
    let mut cookie =
        format!("dmh_session={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age=1209600");
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

pub fn clear_cookie(secure: bool) -> String {
    let mut cookie = "dmh_session=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0".to_string();
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

pub fn read_session_token(headers: &HeaderMap) -> Option<String> {
    let value = headers.get(axum::http::header::COOKIE)?.to_str().ok()?;
    for part in value.split(';') {
        let part = part.trim();
        if let Some(token) = part.strip_prefix("dmh_session=") {
            if !token.is_empty() {
                return Some(token.to_string());
            }
        }
    }
    None
}

#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: Uuid,
    pub email: String,
    pub name: String,
}

pub async fn current_user(state: &AppState, headers: &HeaderMap) -> Result<CurrentUser, ApiError> {
    let Some(token) = read_session_token(headers) else {
        return Err(ApiError::unauthorised());
    };
    let hash = hash_token(&token);
    sqlx::query_as::<_, (Uuid, String, String)>(
        "select u.id, u.email, u.name
         from sessions s
         join users u on u.id = s.user_id
         where s.token_hash = $1 and s.expires_at > now()",
    )
    .bind(hash)
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::warn!(%error, "session lookup failed");
        ApiError::database()
    })?
    .map(|(id, email, name)| CurrentUser { id, email, name })
    .ok_or_else(ApiError::unauthorised)
}

#[derive(Debug, Clone)]
pub struct Membership {
    pub workspace_id: Uuid,
    pub workspace_name: String,
    pub timezone: String,
    pub role: String,
}

pub async fn membership(state: &AppState, user_id: Uuid) -> Result<Option<Membership>, ApiError> {
    sqlx::query_as::<_, (Uuid, String, String, String)>(
        "select w.id, w.name, w.timezone, m.role
         from workspace_members m
         join workspaces w on w.id = m.workspace_id
         where m.user_id = $1
         order by case when m.role = 'owner' then 0 else 1 end, m.created_at
         limit 1",
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::warn!(%error, "membership lookup failed");
        ApiError::database()
    })
    .map(|row| {
        row.map(
            |(workspace_id, workspace_name, timezone, role)| Membership {
                workspace_id,
                workspace_name,
                timezone,
                role,
            },
        )
    })
}

pub async fn require_membership(state: &AppState, user_id: Uuid) -> Result<Membership, ApiError> {
    membership(state, user_id)
        .await?
        .ok_or_else(ApiError::not_found)
}

#[derive(Debug, Clone)]
pub struct ProjectAccess {
    pub workspace_id: Uuid,
    #[allow(dead_code)]
    pub project_id: Uuid,
    pub timezone: String,
    pub can_write: bool,
    #[allow(dead_code)]
    pub is_owner: bool,
}

pub async fn project_access(
    state: &AppState,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<ProjectAccess, ApiError> {
    let row = sqlx::query_as::<_, (Uuid, String, Option<String>, Option<String>)>(
        "select p.workspace_id, w.timezone, wm.role, pm.role
         from projects p
         join workspaces w on w.id = p.workspace_id
         left join workspace_members wm
           on wm.workspace_id = p.workspace_id and wm.user_id = $2
         left join project_members pm
           on pm.project_id = p.id and pm.user_id = $2
         where p.id = $1",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::warn!(%error, "project access lookup failed");
        ApiError::database()
    })?;

    let Some((workspace_id, timezone, workspace_role, project_role)) = row else {
        return Err(ApiError::not_found());
    };
    let is_owner = workspace_role.as_deref() == Some("owner");
    let can_see = is_owner || project_role.is_some();
    if !can_see {
        return Err(ApiError::not_found());
    }
    let can_write = is_owner || project_role.as_deref() == Some("editor");
    Ok(ProjectAccess {
        workspace_id,
        project_id,
        timezone,
        can_write,
        is_owner,
    })
}

pub fn require_write(access: &ProjectAccess) -> Result<(), ApiError> {
    if access.can_write {
        Ok(())
    } else {
        Err(ApiError::forbidden())
    }
}

pub async fn workspace_today(db: &PgPool, timezone: &str) -> Result<NaiveDate, ApiError> {
    sqlx::query_scalar("select (timezone($1, now()))::date")
        .bind(timezone)
        .fetch_one(db)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "timezone lookup failed");
            ApiError::invalid("The workspace timezone is not recognised.")
        })
}

pub async fn record_activity(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    workspace_id: Uuid,
    project_id: Uuid,
    actor_user_id: Uuid,
    summary: &str,
    subject_type: &str,
    subject_id: Option<Uuid>,
) -> Result<(), ApiError> {
    sqlx::query(
        "insert into activity_events
         (id, workspace_id, project_id, actor_user_id, summary, subject_type, subject_id)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(Uuid::now_v7())
    .bind(workspace_id)
    .bind(project_id)
    .bind(actor_user_id)
    .bind(summary)
    .bind(subject_type)
    .bind(subject_id)
    .execute(&mut **tx)
    .await
    .map_err(|error| {
        tracing::warn!(%error, "activity insert failed");
        ApiError::database()
    })?;
    Ok(())
}

pub fn blank_to_none(value: Option<String>) -> Option<String> {
    value.and_then(|text| {
        let trimmed = text.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

pub fn normalize_email(input: &str) -> Option<String> {
    let email = input.trim().to_lowercase();
    if email.len() > 200 || email.contains(char::is_whitespace) {
        return None;
    }
    let (local, domain) = email.split_once('@')?;
    if local.is_empty() || !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.')
    {
        return None;
    }
    Some(email)
}

pub async fn send_magic_link(state: &AppState, email: &str, link: &str) -> Result<(), ApiError> {
    let subject = "Sign in to Design Manager Hub";
    let text = format!(
        "Use this link to sign in. It expires in 20 minutes.\n\n{link}\n\nIf you did not ask for this, you can ignore the message."
    );
    if let (Some(api_key), Some(from)) = (&state.resend_api_key, &state.email_from) {
        let response = state
            .http
            .post("https://api.resend.com/emails")
            .bearer_auth(api_key)
            .json(&serde_json::json!({
                "from": from,
                "to": [email],
                "subject": subject,
                "text": text,
            }))
            .send()
            .await
            .map_err(|error| {
                tracing::warn!(%error, "magic link email failed");
                ApiError::new(
                    StatusCode::BAD_GATEWAY,
                    "email",
                    "The sign-in email could not be sent.",
                )
            })?;
        if !response.status().is_success() {
            tracing::warn!(status = %response.status(), "magic link email was rejected");
            return Err(ApiError::new(
                StatusCode::BAD_GATEWAY,
                "email",
                "The sign-in email could not be sent.",
            ));
        }
        return Ok(());
    }

    if state.app_url.starts_with("http://localhost")
        || state.app_url.starts_with("http://127.0.0.1")
    {
        tracing::info!(%email, %link, "magic link created for local sign-in");
    } else {
        tracing::warn!(%email, "magic link created but email delivery is not configured");
    }
    Ok(())
}

pub fn cookie_header(value: String) -> HeaderValue {
    HeaderValue::from_str(&value).expect("cookie header is ascii")
}
