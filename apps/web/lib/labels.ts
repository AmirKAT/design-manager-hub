export const projectStatus: Record<string, string> = {
  proposed: "Proposed",
  active: "Active",
  on_hold: "On hold",
  completed: "Completed",
  archived: "Archived",
};

export const healthLabel: Record<string, string> = {
  not_assessed: "Not assessed",
  on_track: "On track",
  at_risk: "At risk",
  off_track: "Off track",
};

export const milestoneStatus: Record<string, string> = {
  not_started: "Not started",
  in_progress: "In progress",
  completed: "Completed",
  on_hold: "On hold",
  blocked: "Blocked",
};

export const conditionStatus: Record<string, string> = {
  not_started: "Not started",
  in_progress: "In progress",
  submitted: "Submitted",
  awaiting_response: "Awaiting response",
  discharged: "Discharged",
  blocked: "Blocked",
  not_applicable: "Not applicable",
};

export const attentionLabel: Record<string, string> = {
  overdue_milestone: "Overdue milestone",
  overdue_condition: "Overdue condition",
  overdue_action: "Overdue action",
  blocked: "Blocked",
  due_soon: "Due soon",
  pre_commencement: "Pre-commencement",
};

export const triggerLabel: Record<string, string> = {
  pre_commencement: "Pre-commencement",
  pre_occupation: "Pre-occupation",
  other: "Other",
};

export const noteCategory: Record<string, string> = {
  update: "Update",
  issue: "Issue",
  decision: "Decision",
  meeting: "Meeting",
  general: "General",
};

export const actionStatus: Record<string, string> = {
  open: "Open",
  in_progress: "In progress",
  blocked: "Blocked",
  done: "Done",
  cancelled: "Cancelled",
};

export const actionPriority: Record<string, string> = {
  low: "Low",
  normal: "Normal",
  high: "High",
  urgent: "Urgent",
};

export function attentionHref(item: {
  project_id: string;
  subject_type: string;
  section?: string | null;
}): string {
  const base = `/projects/${item.project_id}`;
  if (item.subject_type === "action") return `${base}/actions`;
  if (item.subject_type === "milestone") return `${base}/programme`;
  if (item.section === "building_control") return `${base}/building-control`;
  if (item.section === "warranty") return `${base}/warranty`;
  return `${base}/conditions`;
}

export function tone(value: string): string {
  if (["on_track", "completed", "discharged", "accepted"].includes(value)) return "good";
  if (["at_risk", "due_soon", "submitted", "awaiting_response", "in_progress"].includes(value)) {
    return "warn";
  }
  if (
    ["off_track", "blocked", "overdue_milestone", "overdue_condition", "overdue_action", "refused"].includes(
      value,
    )
  ) {
    return "bad";
  }
  return "";
}

export function formatDate(value: string | null | undefined): string {
  if (!value) return "—";
  return value.slice(0, 10);
}

export function formatWhen(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return new Intl.DateTimeFormat("en-GB", {
    day: "numeric",
    month: "short",
    year: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  }).format(date);
}
