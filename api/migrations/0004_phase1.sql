alter table conditions
    add column kind text not null default 'planning';

alter table conditions
    add constraint conditions_kind_check check (
        kind in ('planning', 'building_control', 'warranty')
    );

alter table documents
    add column category text,
    add column revision text;

alter table documents
    add constraint documents_category_length check (
        category is null or (length(btrim(category)) > 0 and length(category) <= 80)
    );

alter table documents
    add constraint documents_revision_length check (
        revision is null or (length(btrim(revision)) > 0 and length(revision) <= 40)
    );

alter table project_notes
    add constraint project_notes_workspace_project_id_key unique (workspace_id, project_id, id);

alter table activity_events
    drop constraint activity_events_subject_type_check;

alter table activity_events
    add constraint activity_events_subject_type_check check (
        subject_type in (
            'project',
            'milestone',
            'condition',
            'note',
            'programme_version',
            'document',
            'action'
        )
    );

create table actions (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    description text not null,
    responsible_label text,
    due_on date,
    priority text not null default 'normal',
    status text not null default 'open',
    note_id uuid,
    milestone_id uuid,
    condition_id uuid,
    created_by uuid not null,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now(),
    constraint actions_description_not_blank check (length(btrim(description)) > 0),
    constraint actions_priority_check check (priority in ('low', 'normal', 'high', 'urgent')),
    constraint actions_status_check check (
        status in ('open', 'in_progress', 'blocked', 'done', 'cancelled')
    ),
    constraint actions_workspace_project_id_key unique (workspace_id, project_id, id),
    constraint actions_project_fkey
        foreign key (workspace_id, project_id)
        references projects (workspace_id, id)
        on delete cascade,
    constraint actions_creator_fkey
        foreign key (workspace_id, created_by)
        references workspace_members (workspace_id, user_id),
    constraint actions_note_fkey
        foreign key (workspace_id, project_id, note_id)
        references project_notes (workspace_id, project_id, id),
    constraint actions_milestone_fkey
        foreign key (workspace_id, project_id, milestone_id)
        references milestones (workspace_id, project_id, id),
    constraint actions_condition_fkey
        foreign key (workspace_id, project_id, condition_id)
        references conditions (workspace_id, project_id, id)
);

create index actions_workspace_due_idx on actions (workspace_id, due_on);

create trigger actions_set_updated_at
before update on actions
for each row
execute function set_updated_at();

create table action_comments (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    action_id uuid not null,
    body text not null,
    created_by uuid not null,
    created_at timestamptz not null default now(),
    constraint action_comments_body_not_blank check (length(btrim(body)) > 0),
    constraint action_comments_action_fkey
        foreign key (workspace_id, project_id, action_id)
        references actions (workspace_id, project_id, id)
        on delete cascade,
    constraint action_comments_author_fkey
        foreign key (workspace_id, created_by)
        references workspace_members (workspace_id, user_id)
);

create index action_comments_action_idx on action_comments (action_id, created_at);

create table document_links (
    id uuid primary key,
    workspace_id uuid not null,
    project_id uuid not null,
    document_id uuid not null,
    target_type text not null,
    target_id uuid not null,
    created_at timestamptz not null default now(),
    constraint document_links_target_check check (
        target_type in ('action', 'milestone', 'condition')
    ),
    constraint document_links_once unique (document_id, target_type, target_id),
    constraint document_links_document_fkey
        foreign key (workspace_id, project_id, document_id)
        references documents (workspace_id, project_id, id)
        on delete cascade
);

create index document_links_target_idx on document_links (project_id, target_type, target_id);
