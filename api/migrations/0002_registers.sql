alter table programmes
    add constraint programmes_workspace_id_id_key unique (workspace_id, id);

alter table programmes
    add constraint programmes_workspace_project_id_key unique (workspace_id, project_id, id);

create table sessions (
    id uuid primary key,
    user_id uuid not null references users (id) on delete cascade,
    token_hash text not null,
    expires_at timestamptz not null,
    created_at timestamptz not null default now(),
    constraint sessions_token_hash_key unique (token_hash)
);

create index sessions_user_id_idx on sessions (user_id);

create table magic_links (
    id uuid primary key,
    email text not null,
    token_hash text not null,
    expires_at timestamptz not null,
    consumed_at timestamptz,
    created_at timestamptz not null default now(),
    constraint magic_links_token_hash_key unique (token_hash),
    constraint magic_links_email_lowercase check (email = lower(email))
);

create index magic_links_email_created_idx on magic_links (email, created_at desc);

create table invitations (
    id uuid primary key,
    workspace_id uuid not null references workspaces (id) on delete cascade,
    email text not null,
    project_id uuid,
    project_role text,
    token_hash text not null,
    invited_by uuid not null,
    expires_at timestamptz not null,
    accepted_at timestamptz,
    created_at timestamptz not null default now(),
    constraint invitations_email_lowercase check (email = lower(email)),
    constraint invitations_token_hash_key unique (token_hash),
    constraint invitations_project_role_check check (
        project_role is null or project_role in ('editor', 'viewer')
    ),
    constraint invitations_project_pair_check check (
        (project_id is null and project_role is null)
        or (project_id is not null and project_role is not null)
    ),
    constraint invitations_project_fkey
        foreign key (workspace_id, project_id)
        references projects (workspace_id, id)
        on delete cascade,
    constraint invitations_inviter_fkey
        foreign key (workspace_id, invited_by)
        references workspace_members (workspace_id, user_id)
);

create index invitations_email_idx on invitations (email);

create table documents (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    filename text not null,
    content_type text not null,
    byte_size integer not null,
    uploaded_by uuid not null,
    scan_status text not null default 'not_scanned',
    created_at timestamptz not null default now(),
    constraint documents_filename_not_blank check (length(btrim(filename)) > 0),
    constraint documents_byte_size_check check (byte_size > 0 and byte_size <= 15728640),
    constraint documents_scan_status_check check (
        scan_status in ('not_scanned', 'clean', 'rejected')
    ),
    constraint documents_workspace_id_id_key unique (workspace_id, id),
    constraint documents_workspace_project_id_key unique (workspace_id, project_id, id),
    constraint documents_project_fkey
        foreign key (workspace_id, project_id)
        references projects (workspace_id, id)
        on delete cascade,
    constraint documents_uploader_fkey
        foreign key (workspace_id, uploaded_by)
        references workspace_members (workspace_id, user_id)
);

create table document_contents (
    document_id uuid primary key references documents (id) on delete cascade,
    bytes bytea not null
);

create table programme_versions (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    programme_id uuid not null,
    document_id uuid not null,
    label text not null,
    is_current boolean not null default false,
    created_by uuid not null,
    created_at timestamptz not null default now(),
    constraint programme_versions_label_not_blank check (length(btrim(label)) > 0),
    constraint programme_versions_workspace_project_id_key unique (workspace_id, project_id, id),
    constraint programme_versions_programme_fkey
        foreign key (workspace_id, project_id, programme_id)
        references programmes (workspace_id, project_id, id)
        on delete cascade,
    constraint programme_versions_document_fkey
        foreign key (workspace_id, project_id, document_id)
        references documents (workspace_id, project_id, id),
    constraint programme_versions_creator_fkey
        foreign key (workspace_id, created_by)
        references workspace_members (workspace_id, user_id)
);

create unique index programme_versions_one_current_idx
    on programme_versions (programme_id)
    where is_current;

create table milestones (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    programme_id uuid not null,
    name text not null,
    description text,
    baseline_finish date,
    forecast_finish date,
    actual_finish date,
    status text not null default 'not_started',
    owner_label text,
    notes text,
    source_version_id uuid,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint milestones_name_not_blank check (length(btrim(name)) > 0),
    constraint milestones_status_check check (
        status in ('not_started', 'in_progress', 'completed', 'on_hold', 'blocked')
    ),
    constraint milestones_workspace_project_id_key unique (workspace_id, project_id, id),
    constraint milestones_programme_fkey
        foreign key (workspace_id, project_id, programme_id)
        references programmes (workspace_id, project_id, id)
        on delete cascade,
    constraint milestones_source_fkey
        foreign key (workspace_id, project_id, source_version_id)
        references programme_versions (workspace_id, project_id, id)
);

create index milestones_project_idx on milestones (workspace_id, project_id);

create trigger milestones_set_updated_at
before update on milestones
for each row
execute function set_updated_at();

create table conditions (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    reference text,
    title text not null,
    body text,
    category text,
    status text not null default 'not_started',
    owner_label text,
    trigger_kind text,
    due_on date,
    notes text,
    created_by uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint conditions_title_not_blank check (length(btrim(title)) > 0),
    constraint conditions_status_check check (
        status in (
            'not_started',
            'in_progress',
            'submitted',
            'awaiting_response',
            'discharged',
            'blocked',
            'not_applicable'
        )
    ),
    constraint conditions_trigger_check check (
        trigger_kind is null
        or trigger_kind in ('pre_commencement', 'pre_occupation', 'other')
    ),
    constraint conditions_workspace_project_id_key unique (workspace_id, project_id, id),
    constraint conditions_project_fkey
        foreign key (workspace_id, project_id)
        references projects (workspace_id, id)
        on delete cascade,
    constraint conditions_creator_fkey
        foreign key (workspace_id, created_by)
        references workspace_members (workspace_id, user_id)
);

create index conditions_project_idx on conditions (workspace_id, project_id);

create trigger conditions_set_updated_at
before update on conditions
for each row
execute function set_updated_at();

create table condition_submissions (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    condition_id uuid not null,
    submitted_on date not null,
    outcome text not null,
    note text,
    created_by uuid not null,
    created_at timestamptz not null default now(),
    constraint condition_submissions_outcome_check check (
        outcome in ('submitted', 'accepted', 'refused')
    ),
    constraint condition_submissions_condition_fkey
        foreign key (workspace_id, project_id, condition_id)
        references conditions (workspace_id, project_id, id)
        on delete cascade,
    constraint condition_submissions_creator_fkey
        foreign key (workspace_id, created_by)
        references workspace_members (workspace_id, user_id)
);

create index condition_submissions_condition_idx
    on condition_submissions (workspace_id, condition_id);

create table condition_evidence (
    workspace_id uuid not null,
    project_id uuid not null,
    condition_id uuid not null,
    document_id uuid not null,
    created_at timestamptz not null default now(),
    primary key (condition_id, document_id),
    constraint condition_evidence_condition_fkey
        foreign key (workspace_id, project_id, condition_id)
        references conditions (workspace_id, project_id, id)
        on delete cascade,
    constraint condition_evidence_document_fkey
        foreign key (workspace_id, project_id, document_id)
        references documents (workspace_id, project_id, id)
        on delete cascade
);

create table project_notes (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    title text,
    body text not null,
    category text not null,
    milestone_id uuid,
    condition_id uuid,
    author_id uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    deleted_at timestamptz,
    constraint project_notes_body_not_blank check (length(btrim(body)) > 0),
    constraint project_notes_category_check check (
        category in ('update', 'issue', 'decision', 'meeting', 'general')
    ),
    constraint project_notes_one_relation_check check (
        milestone_id is null or condition_id is null
    ),
    constraint project_notes_project_fkey
        foreign key (workspace_id, project_id)
        references projects (workspace_id, id)
        on delete cascade,
    constraint project_notes_author_fkey
        foreign key (workspace_id, author_id)
        references workspace_members (workspace_id, user_id),
    constraint project_notes_milestone_fkey
        foreign key (workspace_id, project_id, milestone_id)
        references milestones (workspace_id, project_id, id),
    constraint project_notes_condition_fkey
        foreign key (workspace_id, project_id, condition_id)
        references conditions (workspace_id, project_id, id)
);

create index project_notes_project_idx on project_notes (workspace_id, project_id, created_at desc);

create trigger project_notes_set_updated_at
before update on project_notes
for each row
execute function set_updated_at();

create table activity_events (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    actor_user_id uuid not null,
    summary text not null,
    subject_type text not null,
    subject_id uuid,
    created_at timestamptz not null default now(),
    constraint activity_events_summary_not_blank check (length(btrim(summary)) > 0),
    constraint activity_events_subject_type_check check (
        subject_type in (
            'project',
            'milestone',
            'condition',
            'note',
            'programme_version',
            'document'
        )
    ),
    constraint activity_events_project_fkey
        foreign key (workspace_id, project_id)
        references projects (workspace_id, id)
        on delete cascade
);

create index activity_events_project_idx
    on activity_events (workspace_id, project_id, created_at desc);
