use dmh_api::migrate;
use sqlx::postgres::PgPoolOptions;
use sqlx::Postgres;
use uuid::Uuid;

#[tokio::test]
async fn cross_workspace_references_are_rejected() {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let db = PgPoolOptions::new().connect(&url).await.unwrap();
    migrate(&db).await.unwrap();

    let mut tx = db.begin().await.unwrap();

    let user_a = Uuid::now_v7();
    let user_b = Uuid::now_v7();
    let workspace_a = Uuid::now_v7();
    let workspace_b = Uuid::now_v7();
    let project_a = Uuid::now_v7();

    insert_user(&mut tx, user_a, "a@example.com", "Ada").await;
    insert_user(&mut tx, user_b, "b@example.com", "Bea").await;
    insert_workspace(&mut tx, workspace_a, "Studio A").await;
    insert_workspace(&mut tx, workspace_b, "Studio B").await;
    insert_member(&mut tx, workspace_a, user_a, "owner").await;
    insert_member(&mut tx, workspace_b, user_b, "member").await;
    insert_project(&mut tx, project_a, workspace_a, "Harbour").await;

    expect_sqlstate(
        &mut tx,
        "23503",
        "a member of another workspace cannot join the project",
        sqlx::query(
            "insert into project_members (workspace_id, project_id, user_id, role)
             values ($1, $2, $3, 'editor')",
        )
        .bind(workspace_a)
        .bind(project_a)
        .bind(user_b),
    )
    .await;

    expect_sqlstate(
        &mut tx,
        "23503",
        "a project id cannot be paired with a different workspace id",
        sqlx::query(
            "insert into project_members (workspace_id, project_id, user_id, role)
             values ($1, $2, $3, 'viewer')",
        )
        .bind(workspace_b)
        .bind(project_a)
        .bind(user_b),
    )
    .await;

    expect_sqlstate(
        &mut tx,
        "23503",
        "a programme cannot hang off a project in another workspace",
        sqlx::query(
            "insert into programmes (id, workspace_id, project_id, name)
             values ($1, $2, $3, 'Design programme')",
        )
        .bind(Uuid::now_v7())
        .bind(workspace_b)
        .bind(project_a),
    )
    .await;

    expect_sqlstate(
        &mut tx,
        "23503",
        "the design manager must belong to the project's workspace",
        sqlx::query("update projects set design_manager_user_id = $1 where id = $2")
            .bind(user_b)
            .bind(project_a),
    )
    .await;

    expect_sqlstate(
        &mut tx,
        "23514",
        "a health judgement requires a reason, an actor, and a time",
        sqlx::query("update projects set health = 'at_risk' where id = $1").bind(project_a),
    )
    .await;

    sqlx::query(
        "insert into project_members (workspace_id, project_id, user_id, role)
         values ($1, $2, $3, 'editor')",
    )
    .bind(workspace_a)
    .bind(project_a)
    .bind(user_a)
    .execute(&mut *tx)
    .await
    .unwrap();

    sqlx::query(
        "insert into programmes (id, workspace_id, project_id, name)
         values ($1, $2, $3, 'Design programme')",
    )
    .bind(Uuid::now_v7())
    .bind(workspace_a)
    .bind(project_a)
    .execute(&mut *tx)
    .await
    .unwrap();

    tx.rollback().await.unwrap();
}

async fn expect_sqlstate(
    tx: &mut sqlx::Transaction<'_, Postgres>,
    code: &str,
    why: &str,
    query: sqlx::query::Query<'_, Postgres, sqlx::postgres::PgArguments>,
) {
    sqlx::query("SAVEPOINT expect_sqlstate")
        .execute(&mut **tx)
        .await
        .unwrap();
    let err = query.execute(&mut **tx).await.unwrap_err();
    assert_eq!(
        err.as_database_error()
            .and_then(|error| error.code().map(|value| value.to_string())),
        Some(code.to_string()),
        "{why}"
    );
    sqlx::query("ROLLBACK TO SAVEPOINT expect_sqlstate")
        .execute(&mut **tx)
        .await
        .unwrap();
}

async fn insert_user(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: Uuid,
    email: &str,
    name: &str,
) {
    sqlx::query("insert into users (id, email, name) values ($1, $2, $3)")
        .bind(id)
        .bind(email)
        .bind(name)
        .execute(&mut **tx)
        .await
        .unwrap();
}

async fn insert_workspace(tx: &mut sqlx::Transaction<'_, sqlx::Postgres>, id: Uuid, name: &str) {
    sqlx::query("insert into workspaces (id, name) values ($1, $2)")
        .bind(id)
        .bind(name)
        .execute(&mut **tx)
        .await
        .unwrap();
}

async fn insert_member(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    workspace_id: Uuid,
    user_id: Uuid,
    role: &str,
) {
    sqlx::query("insert into workspace_members (workspace_id, user_id, role) values ($1, $2, $3)")
        .bind(workspace_id)
        .bind(user_id)
        .bind(role)
        .execute(&mut **tx)
        .await
        .unwrap();
}

async fn insert_project(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: Uuid,
    workspace_id: Uuid,
    name: &str,
) {
    sqlx::query("insert into projects (id, workspace_id, name) values ($1, $2, $3)")
        .bind(id)
        .bind(workspace_id)
        .bind(name)
        .execute(&mut **tx)
        .await
        .unwrap();
}
