-- Tenant-owned rows carry workspace_id. Composite foreign keys reject a
-- reference that points at a row in a different workspace.

create table users (
    id uuid primary key,
    email text not null,
    name text not null,
    created_at timestamptz not null default now(),
    constraint users_email_lowercase check (email = lower(email)),
    constraint users_email_not_blank check (length(btrim(email)) > 0),
    constraint users_name_not_blank check (length(btrim(name)) > 0)
);

create unique index users_email_key on users (email);

create table workspaces (
    id uuid primary key,
    name text not null,
    timezone text not null default 'Europe/London',
    created_at timestamptz not null default now(),
    constraint workspaces_name_not_blank check (length(btrim(name)) > 0),
    constraint workspaces_timezone_not_blank check (length(btrim(timezone)) > 0)
);

create table workspace_members (
    workspace_id uuid not null references workspaces (id) on delete cascade,
    user_id uuid not null references users (id) on delete cascade,
    role text not null,
    created_at timestamptz not null default now(),
    primary key (workspace_id, user_id),
    constraint workspace_members_role_check check (role in ('owner', 'member'))
);

create index workspace_members_user_id_idx on workspace_members (user_id);

create table projects (
    id uuid primary key,
    workspace_id uuid not null references workspaces (id) on delete cascade,
    name text not null,
    reference text,
    description text,
    client_name text,
    site text,
    stage text,
    planning_reference text,
    design_manager_user_id uuid,
    status text not null default 'proposed',
    health text not null default 'not_assessed',
    health_reason text,
    health_set_by uuid,
    health_set_at timestamptz,
    start_on date,
    target_completion_on date,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    archived_at timestamptz,
    constraint projects_workspace_id_id_key unique (workspace_id, id),
    constraint projects_name_not_blank check (length(btrim(name)) > 0),
    constraint projects_status_check check (
        status in ('proposed', 'active', 'on_hold', 'completed', 'archived')
    ),
    constraint projects_health_check check (
        health in ('not_assessed', 'on_track', 'at_risk', 'off_track')
    ),
    constraint projects_health_is_explained check (
        (
            health = 'not_assessed'
            and health_reason is null
            and health_set_by is null
            and health_set_at is null
        )
        or (
            health <> 'not_assessed'
            and health_reason is not null
            and length(btrim(health_reason)) > 0
            and health_set_by is not null
            and health_set_at is not null
        )
    ),
    constraint projects_archived_at_matches_status check (
        (status = 'archived' and archived_at is not null)
        or (status <> 'archived' and archived_at is null)
    ),
    constraint projects_design_manager_fkey
        foreign key (workspace_id, design_manager_user_id)
        references workspace_members (workspace_id, user_id),
    constraint projects_health_actor_fkey
        foreign key (workspace_id, health_set_by)
        references workspace_members (workspace_id, user_id)
);

create index projects_workspace_status_idx on projects (workspace_id, status);

create table project_members (
    workspace_id uuid not null,
    project_id uuid not null,
    user_id uuid not null,
    role text not null,
    created_at timestamptz not null default now(),
    primary key (project_id, user_id),
    constraint project_members_role_check check (role in ('editor', 'viewer')),
    constraint project_members_project_fkey
        foreign key (workspace_id, project_id)
        references projects (workspace_id, id)
        on delete cascade,
    constraint project_members_workspace_user_fkey
        foreign key (workspace_id, user_id)
        references workspace_members (workspace_id, user_id)
        on delete cascade
);

create index project_members_workspace_project_idx
    on project_members (workspace_id, project_id);

create index project_members_workspace_user_idx
    on project_members (workspace_id, user_id);

create table programmes (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    name text not null,
    created_at timestamptz not null default now(),
    constraint programmes_name_not_blank check (length(btrim(name)) > 0),
    constraint programmes_project_fkey
        foreign key (workspace_id, project_id)
        references projects (workspace_id, id)
        on delete cascade
);

create index programmes_project_idx on programmes (workspace_id, project_id);

create function set_updated_at()
returns trigger
language plpgsql
as $$
begin
    new.updated_at = now();
    return new;
end;
$$;

create trigger projects_set_updated_at
before update on projects
for each row
execute function set_updated_at();
