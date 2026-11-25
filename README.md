# Design Manager Hub

Portfolio workspace for design managers. The API owns records and rules. The Next.js app is the interface.

This repository currently has the local toolchain, the tenant schema, and health checks. Sign-in, projects, programmes, and conditions come next.

## Layout

- `apps/web` — Next.js App Router
- `api` — Rust API (Axum, SQLx)
- `api/migrations` — PostgreSQL migrations, applied when the API starts

## Local database

Postgres 16. The local role and password below are for development only.

With Docker:

```bash
docker compose up -d postgres
```

Or create the same role on an existing server:

```sql
create role dmh login password 'dmh';
create database dmh owner dmh;
create database dmh_test owner dmh;
```

`docker compose` also starts MinIO for later private file storage. The API does not use it yet.

## Run

```bash
cp .env.example .env
cp apps/web/.env.example apps/web/.env.local
cargo run -p dmh-api
```

In another shell:

```bash
npm --prefix apps/web install
npm --prefix apps/web run dev
```

- App: http://localhost:3000
- Liveness: http://127.0.0.1:8080/api/v1/health
- Readiness: http://127.0.0.1:8080/api/v1/ready

`/api/v1/health` returns `{"status":"ok"}` when the process is up. `/api/v1/ready` also checks Postgres.

## Checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
DATABASE_URL=postgres://dmh:dmh@127.0.0.1:5432/dmh_test cargo test
npm --prefix apps/web run lint
npm --prefix apps/web run build
```

## Tenant model

Every project row carries `workspace_id`. Membership, the design manager, health attribution, and programmes reference `(workspace_id, …)`, so a row in one workspace cannot point at a row in another.

Workspace roles are `owner` and `member`. Project roles are `editor` and `viewer`. A workspace owner’s access to every project is an API rule, added with sign-in. Health stays `not_assessed` until a person sets it with a reason. Creating a project will create its first programme in the same transaction; that write path is not built yet.
