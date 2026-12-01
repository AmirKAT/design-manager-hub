"use client";

import { useEffect, useRef, useState } from "react";

async function send(path: string, init: RequestInit) {
  const response = await fetch(path, { ...init, credentials: "same-origin" });
  const payload = (await response.json().catch(() => null)) as
    | { error?: { message?: string }; id?: string }
    | null;
  if (!response.ok) {
    throw new Error(payload?.error?.message ?? "The request failed.");
  }
  return payload;
}

export function SignInForm() {
  const [error, setError] = useState<string | null>(null);

  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        setError(null);
        const data = new FormData(event.currentTarget);
        try {
          await send("/api/v1/auth/password", {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({
              email: data.get("email"),
              password: data.get("password"),
            }),
          });
          // The session cookie was just set, so the next page has to be a full load.
          // eslint-disable-next-line @next/next/no-location-assign-relative-destination
          window.location.assign("/");
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The request failed.");
        }
      }}
    >
      <label className="field">
        Email
        <input name="email" type="email" autoComplete="username" required />
      </label>
      <label className="field">
        Password
        <input name="password" type="password" autoComplete="current-password" required minLength={8} />
      </label>
      <button className="button" type="submit">
        Sign in
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function MagicLinkForm() {
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        setError(null);
        const data = new FormData(event.currentTarget);
        try {
          await send("/api/v1/auth/magic-link", {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ email: data.get("email") }),
          });
          setMessage("If this address can sign in, a link is on its way.");
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The request failed.");
        }
      }}
    >
      <label className="field">
        Email
        <input name="email" type="email" autoComplete="email" required />
      </label>
      <button className="button secondary" type="submit">
        Email me a sign-in link
      </button>
      {message ? <p role="status">{message}</p> : null}
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function CompleteSignIn({ token }: { token: string }) {
  const [error, setError] = useState<string | null>(null);
  const started = useRef(false);

  useEffect(() => {
    // Development mode runs this effect twice. The token can be exchanged once.
    if (started.current) return;
    started.current = true;
    void send("/api/v1/auth/session", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ token }),
    })
      .then(() => {
        // The session cookie was just set, so the next page has to be a full load.
        // eslint-disable-next-line @next/next/no-location-assign-relative-destination
        window.location.assign("/");
      })
      .catch((caught: unknown) => {
        setError(caught instanceof Error ? caught.message : "That link has expired.");
      });
  }, [token]);

  return <p role="status">{error ?? "Signing you in."}</p>;
}

export function SignOutButton() {
  return (
    <button
      className="button secondary"
      type="button"
      onClick={async () => {
        await fetch("/api/v1/auth/session", { method: "DELETE", credentials: "same-origin" });
        // The session cookie was just cleared, so the next page has to be a full load.
        // eslint-disable-next-line @next/next/no-location-assign-relative-destination
        window.location.assign("/sign-in");
      }}
    >
      Sign out
    </button>
  );
}

export function ProjectForm({
  projectId,
  initial,
}: {
  projectId?: string;
  initial?: Record<string, string>;
}) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const form = event.currentTarget;
        const data = new FormData(form);
        const body = {
          name: data.get("name"),
          reference: data.get("reference"),
          description: data.get("description"),
          client_name: data.get("client_name"),
          site: data.get("site"),
          stage: data.get("stage"),
          planning_reference: data.get("planning_reference"),
          status: data.get("status") || undefined,
          health: data.get("health") || undefined,
          health_reason: data.get("health_reason"),
          start_on: data.get("start_on") || null,
          target_completion_on: data.get("target_completion_on") || null,
        };
        try {
          const result = await send(projectId ? `/api/v1/projects/${projectId}` : "/api/v1/projects", {
            method: projectId ? "PATCH" : "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify(body),
          });
          window.location.assign(projectId ? `/projects/${projectId}` : `/projects/${result?.id}`);
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The project was not saved.");
        }
      }}
    >
      <label className="field">
        Name
        <input name="name" required defaultValue={initial?.name} />
      </label>
      <div className="metrics">
        <label className="field">
          Reference
          <input name="reference" defaultValue={initial?.reference} />
        </label>
        <label className="field">
          Client
          <input name="client_name" defaultValue={initial?.client_name} />
        </label>
        <label className="field">
          Site
          <input name="site" defaultValue={initial?.site} />
        </label>
        <label className="field">
          Stage
          <input name="stage" defaultValue={initial?.stage} />
        </label>
      </div>
      <label className="field">
        Planning reference
        <input name="planning_reference" defaultValue={initial?.planning_reference} />
      </label>
      <label className="field">
        Description
        <textarea name="description" rows={3} defaultValue={initial?.description} />
      </label>
      {projectId ? (
        <>
          <label className="field">
            Status
            <select name="status" defaultValue={initial?.status}>
              <option value="proposed">Proposed</option>
              <option value="active">Active</option>
              <option value="on_hold">On hold</option>
              <option value="completed">Completed</option>
            </select>
          </label>
          <label className="field">
            Health
            <select name="health" defaultValue={initial?.health}>
              <option value="not_assessed">Not assessed</option>
              <option value="on_track">On track</option>
              <option value="at_risk">At risk</option>
              <option value="off_track">Off track</option>
            </select>
          </label>
          <label className="field">
            Health reason
            <textarea name="health_reason" rows={2} defaultValue={initial?.health_reason} />
          </label>
        </>
      ) : null}
      <div className="metrics">
        <label className="field">
          Start
          <input name="start_on" type="date" defaultValue={initial?.start_on} />
        </label>
        <label className="field">
          Target completion
          <input name="target_completion_on" type="date" defaultValue={initial?.target_completion_on} />
        </label>
      </div>
      <button className="button" type="submit">
        {projectId ? "Save project" : "Create project"}
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function ArchiveButton({ projectId, archived }: { projectId: string; archived: boolean }) {
  return (
    <button
      className="button secondary"
      type="button"
      onClick={async () => {
        const verb = archived ? "Restore" : "Archive";
        if (!window.confirm(`${verb} this project?`)) return;
        const response = await fetch(
          `/api/v1/projects/${projectId}/${archived ? "restore" : "archive"}`,
          { method: "POST", credentials: "same-origin" },
        );
        if (response.ok) window.location.reload();
      }}
    >
      {archived ? "Restore" : "Archive"}
    </button>
  );
}

export function MilestoneForm({
  projectId,
  milestone,
}: {
  projectId: string;
  milestone?: {
    id: string;
    name: string;
    baseline_finish: string | null;
    forecast_finish: string | null;
    actual_finish: string | null;
    status: string;
    owner_label: string | null;
    notes: string | null;
  };
}) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        try {
          await send(
            milestone
              ? `/api/v1/projects/${projectId}/milestones/${milestone.id}`
              : `/api/v1/projects/${projectId}/milestones`,
            {
            method: milestone ? "PATCH" : "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({
              name: data.get("name"),
              baseline_finish: data.get("baseline_finish") || null,
              forecast_finish: data.get("forecast_finish") || null,
              actual_finish: data.get("actual_finish") || null,
              status: data.get("status"),
              owner_label: data.get("owner_label"),
              notes: data.get("notes"),
            }),
          });
          window.location.reload();
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The milestone was not saved.");
        }
      }}
    >
      <label className="field">
        Milestone
        <input name="name" required defaultValue={milestone?.name} />
      </label>
      <div className="metrics">
        <label className="field">
          Baseline finish
          <input name="baseline_finish" type="date" defaultValue={milestone?.baseline_finish ?? ""} />
        </label>
        <label className="field">
          Forecast finish
          <input name="forecast_finish" type="date" defaultValue={milestone?.forecast_finish ?? ""} />
        </label>
        <label className="field">
          Actual finish
          <input name="actual_finish" type="date" defaultValue={milestone?.actual_finish ?? ""} />
        </label>
        <label className="field">
          Status
          <select name="status" defaultValue={milestone?.status ?? "not_started"}>
            <option value="not_started">Not started</option>
            <option value="in_progress">In progress</option>
            <option value="completed">Completed</option>
            <option value="on_hold">On hold</option>
            <option value="blocked">Blocked</option>
          </select>
        </label>
      </div>
      <label className="field">
        Owner
        <input name="owner_label" defaultValue={milestone?.owner_label ?? ""} />
      </label>
      <label className="field">
        Notes
        <textarea name="notes" rows={2} defaultValue={milestone?.notes ?? ""} />
      </label>
      <button className="button" type="submit">
        {milestone ? "Save milestone" : "Add milestone"}
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function ProgrammeUpload({ projectId }: { projectId: string }) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        const response = await fetch(`/api/v1/projects/${projectId}/programme`, {
          method: "POST",
          body: data,
          credentials: "same-origin",
        });
        if (!response.ok) {
          const payload = (await response.json().catch(() => null)) as { error?: { message?: string } } | null;
          setError(payload?.error?.message ?? "The file was not uploaded.");
          return;
        }
        window.location.reload();
      }}
    >
      <label className="field">
        Version label
        <input name="label" required placeholder="Rev C, June" />
      </label>
      <label className="field">
        Programme file
        <input name="file" type="file" required accept=".pdf,.xlsx,.xls,.docx,.csv" />
      </label>
      <button className="button" type="submit">
        Upload version
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function ConditionForm({
  projectId,
  kind = "planning",
}: {
  projectId: string;
  kind?: "planning" | "building_control" | "warranty";
}) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        try {
          await send(`/api/v1/projects/${projectId}/conditions`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({
              kind,
              reference: data.get("reference"),
              title: data.get("title"),
              body: data.get("body"),
              category: data.get("category"),
              status: data.get("status"),
              owner_label: data.get("owner_label"),
              trigger_kind: data.get("trigger_kind") || null,
              due_on: data.get("due_on") || null,
              notes: data.get("notes"),
            }),
          });
          window.location.reload();
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The condition was not saved.");
        }
      }}
    >
      <div className="metrics">
        <label className="field">
          Reference
          <input name="reference" />
        </label>
        <label className="field">
          Title
          <input name="title" required />
        </label>
      </div>
      <label className="field">
        Condition text
        <textarea name="body" rows={3} />
      </label>
      <div className="metrics">
        <label className="field">
          Category
          <input name="category" />
        </label>
        <label className="field">
          Owner
          <input name="owner_label" />
        </label>
        <label className="field">
          Status
          <select name="status" defaultValue="not_started">
            <option value="not_started">Not started</option>
            <option value="in_progress">In progress</option>
            <option value="submitted">Submitted</option>
            <option value="awaiting_response">Awaiting response</option>
            <option value="discharged">Discharged</option>
            <option value="blocked">Blocked</option>
            <option value="not_applicable">Not applicable</option>
          </select>
        </label>
        {kind === "planning" ? (
          <label className="field">
            Trigger
            <select name="trigger_kind" defaultValue="">
              <option value="">None</option>
              <option value="pre_commencement">Pre-commencement</option>
              <option value="pre_occupation">Pre-occupation</option>
              <option value="other">Other</option>
            </select>
          </label>
        ) : null}
      </div>
      <label className="field">
        Due date
        <input name="due_on" type="date" />
      </label>
      <label className="field">
        Notes
        <textarea name="notes" rows={2} />
      </label>
      <button className="button" type="submit">
        Add condition
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function ConditionUpdate({
  projectId,
  condition,
}: {
  projectId: string;
  condition: {
    id: string;
    reference: string | null;
    title: string;
    body: string | null;
    category: string | null;
    status: string;
    owner_label: string | null;
    trigger_kind: string | null;
    due_on: string | null;
    notes: string | null;
  };
}) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        try {
          await send(`/api/v1/projects/${projectId}/conditions/${condition.id}`, {
            method: "PATCH",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({
              reference: data.get("reference"),
              title: data.get("title"),
              body: data.get("body"),
              category: data.get("category"),
              status: data.get("status"),
              owner_label: data.get("owner_label"),
              trigger_kind: data.get("trigger_kind") || null,
              due_on: data.get("due_on") || null,
              notes: data.get("notes"),
            }),
          });
          window.location.reload();
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The condition was not saved.");
        }
      }}
    >
      <label className="field">
        Status
        <select name="status" defaultValue={condition.status}>
          <option value="not_started">Not started</option>
          <option value="in_progress">In progress</option>
          <option value="submitted">Submitted</option>
          <option value="awaiting_response">Awaiting response</option>
          <option value="discharged">Discharged</option>
          <option value="blocked">Blocked</option>
          <option value="not_applicable">Not applicable</option>
        </select>
      </label>
      <input type="hidden" name="reference" value={condition.reference ?? ""} />
      <input type="hidden" name="title" value={condition.title} />
      <input type="hidden" name="body" value={condition.body ?? ""} />
      <input type="hidden" name="category" value={condition.category ?? ""} />
      <input type="hidden" name="owner_label" value={condition.owner_label ?? ""} />
      <input type="hidden" name="trigger_kind" value={condition.trigger_kind ?? ""} />
      <input type="hidden" name="due_on" value={condition.due_on ?? ""} />
      <label className="field">
        Notes
        <textarea name="notes" rows={2} defaultValue={condition.notes ?? ""} />
      </label>
      <button className="button" type="submit">
        Update status
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function EvidenceForm({ projectId, conditionId }: { projectId: string; conditionId: string }) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const response = await fetch(
          `/api/v1/projects/${projectId}/conditions/${conditionId}/evidence`,
          { method: "POST", body: new FormData(event.currentTarget), credentials: "same-origin" },
        );
        if (!response.ok) {
          const payload = (await response.json().catch(() => null)) as { error?: { message?: string } } | null;
          setError(payload?.error?.message ?? "The file was not attached.");
          return;
        }
        window.location.reload();
      }}
    >
      <label className="field">
        Evidence
        <input name="file" type="file" required accept=".pdf,.xlsx,.xls,.docx,.csv,.png,.jpg,.jpeg" />
      </label>
      <button className="button secondary" type="submit">
        Attach file
      </button>
      <p className="text-sm text-zinc-600">Attaching a file does not discharge the condition.</p>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function SubmissionForm({ projectId, conditionId }: { projectId: string; conditionId: string }) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        try {
          await send(`/api/v1/projects/${projectId}/conditions/${conditionId}/submissions`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({
              submitted_on: data.get("submitted_on"),
              outcome: data.get("outcome"),
              note: data.get("note"),
            }),
          });
          window.location.reload();
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The submission was not saved.");
        }
      }}
    >
      <label className="field">
        Submitted on
        <input name="submitted_on" type="date" required />
      </label>
      <label className="field">
        Outcome
        <select name="outcome" defaultValue="submitted">
          <option value="submitted">Submitted</option>
          <option value="accepted">Accepted</option>
          <option value="refused">Refused</option>
        </select>
      </label>
      <label className="field">
        Note
        <textarea name="note" rows={2} />
      </label>
      <button className="button secondary" type="submit">
        Record submission
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function NoteForm({ projectId }: { projectId: string }) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        try {
          await send(`/api/v1/projects/${projectId}/notes`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({
              title: data.get("title"),
              body: data.get("body"),
              category: data.get("category"),
            }),
          });
          window.location.reload();
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The note was not saved.");
        }
      }}
    >
      <label className="field">
        Category
        <select name="category" defaultValue="update">
          <option value="update">Update</option>
          <option value="meeting">Meeting</option>
          <option value="issue">Issue</option>
          <option value="decision">Decision</option>
          <option value="general">General</option>
        </select>
      </label>
      <label className="field">
        Title
        <input name="title" />
      </label>
      <label className="field">
        Note
        <textarea name="body" rows={4} required />
      </label>
      <button className="button" type="submit">
        Save note
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function ImportForm({ projectId }: { projectId: string }) {
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        setError(null);
        const data = new FormData(event.currentTarget);
        const commit = data.get("commit") === "1";
        try {
          const result = (await send(`/api/v1/projects/${projectId}/imports`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({
              kind: data.get("kind"),
              csv: data.get("csv"),
              commit,
            }),
          })) as { committed?: boolean; created?: number; errors?: string[] } | null;
          if (result?.errors && result.errors.length > 0) {
            setError(result.errors.join(" "));
            return;
          }
          setMessage(
            result?.committed
              ? `Imported ${result.created ?? 0} rows.`
              : "Preview is valid. Tick commit and submit again to append the rows.",
          );
          if (result?.committed) window.location.reload();
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The import failed.");
        }
      }}
    >
      <label className="field">
        Register
        <select name="kind" defaultValue="milestones">
          <option value="milestones">Milestones</option>
          <option value="conditions">Conditions</option>
        </select>
      </label>
      <label className="field">
        CSV
        <textarea name="csv" rows={6} required placeholder="name,baseline_finish,forecast_finish,status,owner" />
      </label>
      <label className="field">
        <span>
          <input name="commit" type="checkbox" value="1" /> Commit valid rows
        </span>
      </label>
      <button className="button secondary" type="submit">
        Preview or import
      </button>
      {message ? <p role="status">{message}</p> : null}
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function DeleteNoteButton({ projectId, noteId }: { projectId: string; noteId: string }) {
  const [error, setError] = useState<string | null>(null);
  return (
    <div>
      <button
        className="button secondary"
        type="button"
        onClick={async () => {
          if (!window.confirm("Remove this note?")) return;
          const response = await fetch(`/api/v1/projects/${projectId}/notes/${noteId}`, {
            method: "DELETE",
            credentials: "same-origin",
          });
          if (!response.ok) {
            setError("The note was not removed.");
            return;
          }
          window.location.reload();
        }}
      >
        Remove note
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </div>
  );
}

export function WorkspaceForm({ name, timezone }: { name: string; timezone: string }) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        try {
          await send("/api/v1/workspace", {
            method: "PATCH",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ name: data.get("name"), timezone: data.get("timezone") }),
          });
          window.location.reload();
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The workspace was not saved.");
        }
      }}
    >
      <label className="field">
        Workspace name
        <input name="name" required defaultValue={name} />
      </label>
      <label className="field">
        Timezone
        <input name="timezone" required defaultValue={timezone} />
      </label>
      <button className="button" type="submit">
        Save workspace
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function InviteForm() {
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        try {
          await send("/api/v1/invitations", {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ email: data.get("email") }),
          });
          setMessage("Invitation recorded. They can sign in with that email.");
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The invitation was not sent.");
        }
      }}
    >
      <label className="field">
        Email
        <input name="email" type="email" required />
      </label>
      <button className="button" type="submit">
        Invite member
      </button>
      {message ? <p role="status">{message}</p> : null}
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}
