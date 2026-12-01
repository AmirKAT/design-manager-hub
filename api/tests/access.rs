use axum::body::Body;
use axum::http::{Request, StatusCode};
use dmh_api::{hash_password, router, AppState};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

fn state(db: PgPool, bootstrap: &str) -> AppState {
    AppState {
        db,
        app_url: "http://localhost:3000".into(),
        cors_origin: "http://localhost:3000".into(),
        bootstrap_email: Some(bootstrap.into()),
        bootstrap_password: None,
    }
}

async fn call(
    app: axum::Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<&str>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header("content-type", "application/json");
    }
    if let Some(cookie) = cookie {
        builder = builder.header("cookie", format!("dmh_session={cookie}"));
    }
    let request = builder
        .body(Body::from(body.unwrap_or("").to_string()))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json)
}

async fn sign_in(db: PgPool, app: axum::Router, email: &str) -> String {
    let password_hash = hash_password("correct-horse").unwrap();
    sqlx::query("update users set password_hash = $2 where email = $1")
        .bind(email)
        .bind(password_hash)
        .execute(&db)
        .await
        .unwrap();
    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/password")
        .header("content-type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"correct-horse"}}"#
        )))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let cookie = response
        .headers()
        .get("set-cookie")
        .unwrap()
        .to_str()
        .unwrap();
    cookie
        .split(';')
        .next()
        .unwrap()
        .trim_start_matches("dmh_session=")
        .to_string()
}

#[tokio::test]
async fn permissions_are_enforced_on_writes() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let db = PgPoolOptions::new().connect(&url).await.unwrap();
    dmh_api::migrate(&db).await.unwrap();
    let suffix = Uuid::now_v7();
    let owner_email = format!("owner-{suffix}@example.com");
    let viewer_email = format!("viewer-{suffix}@example.com");
    let stranger_email = format!("stranger-{suffix}@example.com");
    let owner_id = Uuid::now_v7();
    let workspace_id = Uuid::now_v7();
    sqlx::query("insert into users (id, email, name) values ($1, $2, 'Owner')")
        .bind(owner_id)
        .bind(&owner_email)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("insert into workspaces (id, name) values ($1, 'Studio')")
        .bind(workspace_id)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "insert into workspace_members (workspace_id, user_id, role) values ($1, $2, 'owner')",
    )
    .bind(workspace_id)
    .bind(owner_id)
    .execute(&db)
    .await
    .unwrap();

    let owner_token = sign_in(
        db.clone(),
        router(state(db.clone(), &owner_email)).unwrap(),
        &owner_email,
    )
    .await;
    let (status, created) = call(
        router(state(db.clone(), &owner_email)).unwrap(),
        "POST",
        "/api/v1/projects",
        Some(&owner_token),
        Some(r#"{"name":"Harbour"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let project_id = created["id"].as_str().unwrap();

    let (status, _) = call(
        router(state(db.clone(), &owner_email)).unwrap(),
        "GET",
        "/api/v1/portfolio",
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    sqlx::query("insert into users (id, email, name) values ($1, $2, 'Viewer')")
        .bind(Uuid::now_v7())
        .bind(&viewer_email)
        .execute(&db)
        .await
        .unwrap();
    let viewer_id: Uuid = sqlx::query_scalar("select id from users where email = $1")
        .bind(&viewer_email)
        .fetch_one(&db)
        .await
        .unwrap();
    sqlx::query(
        "insert into workspace_members (workspace_id, user_id, role) values ($1, $2, 'member')",
    )
    .bind(workspace_id)
    .bind(viewer_id)
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "insert into project_members (workspace_id, project_id, user_id, role) values ($1, $2, $3, 'viewer')",
    )
    .bind(workspace_id)
    .bind(Uuid::parse_str(project_id).unwrap())
    .bind(viewer_id)
    .execute(&db)
    .await
    .unwrap();

    let viewer_token = sign_in(
        db.clone(),
        router(state(db.clone(), &owner_email)).unwrap(),
        &viewer_email,
    )
    .await;
    let (status, denied) = call(
        router(state(db.clone(), &owner_email)).unwrap(),
        "POST",
        &format!("/api/v1/projects/{project_id}/milestones"),
        Some(&viewer_token),
        Some(r#"{"name":"Stage 2"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{denied}");

    let stranger_id = Uuid::now_v7();
    let other_workspace = Uuid::now_v7();
    sqlx::query("insert into users (id, email, name) values ($1, $2, 'Stranger')")
        .bind(stranger_id)
        .bind(&stranger_email)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("insert into workspaces (id, name) values ($1, 'Other')")
        .bind(other_workspace)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "insert into workspace_members (workspace_id, user_id, role) values ($1, $2, 'owner')",
    )
    .bind(other_workspace)
    .bind(stranger_id)
    .execute(&db)
    .await
    .unwrap();
    let stranger_token = sign_in(
        db.clone(),
        router(state(db.clone(), &owner_email)).unwrap(),
        &stranger_email,
    )
    .await;
    let (status, hidden) = call(
        router(state(db.clone(), &owner_email)).unwrap(),
        "GET",
        &format!("/api/v1/projects/{project_id}"),
        Some(&stranger_token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{hidden}");
}

#[tokio::test]
async fn password_sign_in_sets_a_session() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let db = PgPoolOptions::new().connect(&url).await.unwrap();
    dmh_api::migrate(&db).await.unwrap();
    let email = format!("password-{}@example.com", Uuid::now_v7());
    let user_id = Uuid::now_v7();
    let workspace_id = Uuid::now_v7();
    let hash = dmh_api::hash_password("correct-horse").unwrap();
    sqlx::query("insert into users (id, email, name, password_hash) values ($1, $2, 'Member', $3)")
        .bind(user_id)
        .bind(&email)
        .bind(hash)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("insert into workspaces (id, name) values ($1, 'Studio')")
        .bind(workspace_id)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "insert into workspace_members (workspace_id, user_id, role) values ($1, $2, 'member')",
    )
    .bind(workspace_id)
    .bind(user_id)
    .execute(&db)
    .await
    .unwrap();

    let app = router(state(db.clone(), "owner@example.com")).unwrap();
    let (status, denied) = call(
        app,
        "POST",
        "/api/v1/auth/password",
        None,
        Some(&format!(
            r#"{{"email":"{email}","password":"wrong-password"}}"#
        )),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{denied}");

    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/password")
        .header("content-type", "application/json")
        .body(Body::from(format!(
            r#"{{"email":"{email}","password":"correct-horse"}}"#
        )))
        .unwrap();
    let response = router(state(db, "owner@example.com"))
        .unwrap()
        .oneshot(request)
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let cookie = response
        .headers()
        .get("set-cookie")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(cookie.starts_with("dmh_session="));
}

#[tokio::test]
async fn actions_stay_inside_the_project_and_reach_the_portfolio() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let db = PgPoolOptions::new().connect(&url).await.unwrap();
    dmh_api::migrate(&db).await.unwrap();
    let suffix = Uuid::now_v7();
    let email = format!("actions-{suffix}@example.com");
    let user_id = Uuid::now_v7();
    let workspace_id = Uuid::now_v7();
    sqlx::query("insert into users (id, email, name) values ($1, $2, 'Owner')")
        .bind(user_id)
        .bind(&email)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "insert into workspaces (id, name, timezone) values ($1, 'Studio', 'Europe/London')",
    )
    .bind(workspace_id)
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "insert into workspace_members (workspace_id, user_id, role) values ($1, $2, 'owner')",
    )
    .bind(workspace_id)
    .bind(user_id)
    .execute(&db)
    .await
    .unwrap();
    let token = sign_in(
        db.clone(),
        router(state(db.clone(), &email)).unwrap(),
        &email,
    )
    .await;
    let app = || router(state(db.clone(), &email)).unwrap();
    let (status, created) = call(
        app(),
        "POST",
        "/api/v1/projects",
        Some(&token),
        Some(r#"{"name":"Harbour"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let project_id = created["id"].as_str().unwrap();
    let (status, note) = call(
        app(),
        "POST",
        &format!("/api/v1/projects/{project_id}/notes"),
        Some(&token),
        Some(r#"{"body":"Chase the sample","category":"issue"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{note}");
    let note_id = note["id"].as_str().unwrap();
    let (status, action) = call(
        app(),
        "POST",
        &format!("/api/v1/projects/{project_id}/actions"),
        Some(&token),
        Some(&format!(
            r#"{{"description":"Chase the sample","note_id":"{note_id}","due_on":"2020-01-01","priority":"high"}}"#
        )),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{action}");
    let (status, control) = call(
        app(),
        "POST",
        &format!("/api/v1/projects/{project_id}/conditions"),
        Some(&token),
        Some(r#"{"title":"Fire strategy","kind":"building_control","status":"awaiting_response"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{control}");
    let (status, planning) = call(
        app(),
        "GET",
        &format!("/api/v1/projects/{project_id}/conditions?kind=planning"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(planning["conditions"].as_array().unwrap().is_empty());
    let (_status, building) = call(
        app(),
        "GET",
        &format!("/api/v1/projects/{project_id}/conditions?kind=building_control"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(
        building["conditions"].as_array().unwrap().len(),
        1,
        "{building}"
    );
    let (status, portfolio) = call(app(), "GET", "/api/v1/portfolio", Some(&token), None).await;
    assert_eq!(status, StatusCode::OK, "{portfolio}");
    assert!(portfolio["counts"]["overdue_actions"].as_i64().unwrap() >= 1);
    assert!(portfolio["counts"]["awaiting_approval"].as_i64().unwrap() >= 1);
    assert!(portfolio["counts"]["attention_required"].as_i64().unwrap() >= 1);

    let stranger_email = format!("stranger-actions-{suffix}@example.com");
    let stranger_id = Uuid::now_v7();
    sqlx::query("insert into users (id, email, name) values ($1, $2, 'Stranger')")
        .bind(stranger_id)
        .bind(&stranger_email)
        .execute(&db)
        .await
        .unwrap();
    let other = Uuid::now_v7();
    sqlx::query("insert into workspaces (id, name) values ($1, 'Other')")
        .bind(other)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "insert into workspace_members (workspace_id, user_id, role) values ($1, $2, 'owner')",
    )
    .bind(other)
    .bind(stranger_id)
    .execute(&db)
    .await
    .unwrap();
    let stranger = sign_in(db.clone(), app(), &stranger_email).await;
    let (status, hidden) = call(
        app(),
        "GET",
        &format!("/api/v1/projects/{project_id}/actions"),
        Some(&stranger),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{hidden}");
}

#[tokio::test]
async fn a_notes_document_fills_the_project_and_more_notes_can_follow() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let db = PgPoolOptions::new().connect(&url).await.unwrap();
    dmh_api::migrate(&db).await.unwrap();
    let email = format!("notes-{}@example.com", Uuid::now_v7());
    let user_id = Uuid::now_v7();
    let workspace_id = Uuid::now_v7();
    sqlx::query("insert into users (id, email, name) values ($1, $2, 'Owner')")
        .bind(user_id)
        .bind(&email)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("insert into workspaces (id, name) values ($1, 'Studio')")
        .bind(workspace_id)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query(
        "insert into workspace_members (workspace_id, user_id, role) values ($1, $2, 'owner')",
    )
    .bind(workspace_id)
    .bind(user_id)
    .execute(&db)
    .await
    .unwrap();
    let token = sign_in(
        db.clone(),
        router(state(db.clone(), &email)).unwrap(),
        &email,
    )
    .await;
    let app = || router(state(db.clone(), &email)).unwrap();
    let (status, created) = call(
        app(),
        "POST",
        "/api/v1/projects",
        Some(&token),
        Some(r#"{"name":"Beechwood West"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let project_id = created["id"].as_str().unwrap();
    let (status, imported) = call(
        app(),
        "POST",
        &format!("/api/v1/projects/{project_id}/notes/import"),
        Some(&token),
        Some(r#"{"text":"Site visit\nBrick sample outstanding.\n\nMove the gate."}"#),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{imported}");
    assert_eq!(imported["created"], 2);
    let (status, added) = call(
        app(),
        "POST",
        &format!("/api/v1/projects/{project_id}/notes"),
        Some(&token),
        Some(r#"{"title":"Follow up","body":"Call the planner","category":"general"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{added}");
    let (status, notes) = call(
        app(),
        "GET",
        &format!("/api/v1/projects/{project_id}/notes"),
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(notes["notes"].as_array().unwrap().len(), 3);
    let (status, regs) = call(
        app(),
        "GET",
        "/api/v1/building-regulations",
        Some(&token),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(regs["parts"].as_array().unwrap().len() >= 19);
}

#[tokio::test]
async fn the_reviewer_signs_in_with_a_password_and_magic_links_are_gone() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let db = PgPoolOptions::new().connect(&url).await.unwrap();
    dmh_api::migrate(&db).await.unwrap();
    let app = || router(state(db.clone(), "owner@example.com")).unwrap();
    let (status, me) = call(
        app(),
        "POST",
        "/api/v1/auth/password",
        None,
        Some(r#"{"email":"olhre@test.com","password":"Pass1234"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["user"]["email"], "olhre@test.com");
    assert!(me["workspace"]["id"].is_string());
    let (status, _) = call(
        app(),
        "POST",
        "/api/v1/auth/magic-link",
        None,
        Some(r#"{"email":"olhre@test.com"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
