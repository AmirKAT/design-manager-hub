# Design Manager Hub

Portfolio workspace for design managers. The API owns records and rules. The Next.js app is the interface.

The pilot covers sign-in, one workspace, projects, the portfolio, programme versions and milestones, conditions with evidence and submissions, notes, activity, and CSV import. Health is set by a person. Attention is calculated from dates and status.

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

Programme and evidence files are stored in Postgres for the pilot, with a 15 MB limit, and are downloaded only through an authorised API route.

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

Workspace roles are `owner` and `member`. Project roles are `editor` and `viewer`. A workspace owner can see and change every project. A member sees only projects they belong to. Health stays `not_assessed` until a person sets it with a reason. Creating a project creates its first programme in the same transaction.

Sign in with an email and password. The first owner is created when `BOOTSTRAP_OWNER_EMAIL` and `BOOTSTRAP_OWNER_PASSWORD` match and the workspace has no members. A magic link is still available. Set `RESEND_API_KEY` and `EMAIL_FROM` to deliver it. On localhost, the API logs the link instead.
