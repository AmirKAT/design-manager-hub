export type Me = {
  user: { id: string; email: string; name: string };
  workspace: { id: string; name: string; timezone: string; role: string } | null;
  email_delivery: "configured" | "not_configured";
};

export type Attention = {
  kind: string;
  rank: number;
  project_id: string;
  project_name: string;
  subject_type: string;
  subject_id: string;
  label: string;
  section: string | null;
};

export type Project = {
  id: string;
  name: string;
  reference: string | null;
  description: string | null;
  client_name: string | null;
  site: string | null;
  stage: string | null;
  planning_reference: string | null;
  design_manager_name: string | null;
  status: string;
  health: string;
  health_reason: string | null;
  start_on: string | null;
  target_completion_on: string | null;
  updated_at: string;
  archived_at: string | null;
  next_milestone: { id: string; name: string; finish_on: string | null } | null;
  outstanding_conditions: number;
  overdue_milestones: number;
  requires_attention: boolean;
};

export type Portfolio = {
  today: string;
  timezone: string;
  counts: {
    active_projects: number;
    requiring_attention: number;
    overdue_milestones: number;
    outstanding_conditions: number;
    at_risk_or_off_track: number;
    overdue_actions: number;
    deadlines_within_14_days: number;
    awaiting_approval: number;
    attention_required: number;
    scope: string;
  };
  attention: Attention[];
  projects: Project[];
  total: number;
};

export type Overview = {
  project: Project;
  can_write: boolean;
  members: { user_id: string; name: string; email: string; role: string }[];
  programme: {
    id: string;
    completed: number;
    total: number;
    overdue: number;
    current_version: string | null;
  };
  conditions: { total: number; outstanding: number; overdue: number; discharged: number };
  notes: {
    id: string;
    category: string;
    title: string | null;
    body: string;
    author_name: string;
    created_at: string;
  }[];
  attention: Attention[];
  activity: {
    id: string;
    summary: string;
    subject_type: string;
    subject_id: string | null;
    actor_name: string;
    created_at: string;
  }[];
  today: string;
};

export type Programme = {
  programme_id: string;
  can_write: boolean;
  versions: {
    id: string;
    label: string;
    filename: string;
    content_type: string;
    byte_size: number;
    is_current: boolean;
    document_id: string;
    created_at: string;
  }[];
  milestones: {
    id: string;
    name: string;
    description: string | null;
    baseline_finish: string | null;
    forecast_finish: string | null;
    actual_finish: string | null;
    status: string;
    owner_label: string | null;
    notes: string | null;
    updated_at: string;
  }[];
};

export type Condition = {
  id: string;
  kind: string;
  reference: string | null;
  title: string;
  body: string | null;
  category: string | null;
  status: string;
  owner_label: string | null;
  trigger_kind: string | null;
  due_on: string | null;
  notes: string | null;
  updated_at: string;
  evidence: string[];
  submissions: {
    id: string;
    submitted_on: string;
    outcome: string;
    note: string | null;
    created_at: string;
  }[];
};

export type Conditions = {
  can_write: boolean;
  conditions: Condition[];
};

export type Notes = {
  can_write: boolean;
  notes: Note[];
};

export type Note = {
  id: string;
  title: string | null;
  body: string;
  category: string;
  author_name: string;
  created_at: string;
  updated_at: string;
};

export type Activity = {
  id: string;
  summary: string;
  subject_type: string;
  subject_id: string | null;
  actor_name: string;
  created_at: string;
};

export type ActionItem = {
  id: string;
  project_id: string;
  project_name: string;
  description: string;
  responsible_label: string | null;
  due_on: string | null;
  priority: string;
  status: string;
  note_id: string | null;
  milestone_id: string | null;
  condition_id: string | null;
  updated_at: string;
  can_write: boolean;
  comments: { id: string; body: string; author_name: string; created_at: string }[];
  history: { summary: string; actor_name: string; created_at: string }[];
  documents: { id: string; filename: string; category: string | null; revision: string | null }[];
};

export type Actions = {
  today: string;
  actions: ActionItem[];
};

export type ProjectDocument = {
  id: string;
  filename: string;
  category: string | null;
  revision: string | null;
  content_type: string;
  byte_size: number;
  created_at: string;
  links: { target_type: string; target_id: string }[];
};

export type ConstructionUpdate = {
  id: string;
  title: string;
  body: string;
  source_url: string | null;
  published_on: string | null;
  created_at: string;
  updated_at: string;
};

export type ConstructionUpdates = {
  can_write: boolean;
  updates: ConstructionUpdate[];
};

export type BuildingRegPart = {
  code: string;
  title: string;
  summary: string;
  note: string | null;
  note_updated_at: string | null;
};

export type BuildingRegs = {
  can_write: boolean;
  parts: BuildingRegPart[];
};

export type Workspace = {
  id: string;
  name: string;
  timezone: string;
  role: string;
  email_delivery: "configured" | "not_configured";
  members: { user_id: string; name: string; email: string; role: string }[];
  invitations: { email: string; project_role: string | null; expires_at: string }[];
};
