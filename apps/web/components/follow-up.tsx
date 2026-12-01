"use client";

import { useState } from "react";
import { actionPriority, actionStatus, formatDate, formatWhen } from "../lib/labels";
import type { ActionItem } from "../lib/types";

async function send(path: string, init: RequestInit) {
  const response = await fetch(path, { ...init, credentials: "same-origin" });
  const payload = (await response.json().catch(() => null)) as { error?: { message?: string } } | null;
  if (!response.ok) {
    throw new Error(payload?.error?.message ?? "The request failed.");
  }
  return payload;
}

function reload() {
  window.location.reload();
}

export function ActionForm({
  projectId,
  noteId,
  description,
  milestones = [],
  conditions = [],
}: {
  projectId: string;
  noteId?: string;
  description?: string;
  milestones?: { id: string; name: string }[];
  conditions?: { id: string; label: string }[];
}) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        try {
          await send(`/api/v1/projects/${projectId}/actions`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({
              description: data.get("description"),
              responsible_label: data.get("responsible_label"),
              due_on: data.get("due_on") || null,
              priority: data.get("priority"),
              status: "open",
              note_id: noteId ?? null,
              milestone_id: data.get("milestone_id") || null,
              condition_id: data.get("condition_id") || null,
            }),
          });
          reload();
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The action was not saved.");
        }
      }}
    >
      <label className="field">
        Description
        <textarea name="description" rows={3} required defaultValue={description ?? ""} />
      </label>
      <div className="metrics">
        <label className="field">
          Responsible person
          <input name="responsible_label" />
        </label>
        <label className="field">
          Due date
          <input name="due_on" type="date" />
        </label>
        <label className="field">
          Priority
          <select name="priority" defaultValue="normal">
            <option value="low">Low</option>
            <option value="normal">Normal</option>
            <option value="high">High</option>
            <option value="urgent">Urgent</option>
          </select>
        </label>
      </div>
      {milestones.length > 0 ? (
        <label className="field">
          Milestone
          <select name="milestone_id" defaultValue="">
            <option value="">None</option>
            {milestones.map((item) => (
              <option key={item.id} value={item.id}>
                {item.name}
              </option>
            ))}
          </select>
        </label>
      ) : null}
      {conditions.length > 0 ? (
        <label className="field">
          Tracker item
          <select name="condition_id" defaultValue="">
            <option value="">None</option>
            {conditions.map((item) => (
              <option key={item.id} value={item.id}>
                {item.label}
              </option>
            ))}
          </select>
        </label>
      ) : null}
      <button className="button" type="submit">
        {noteId ? "Create action from this note" : "Add action"}
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function ActionCard({ action, canWrite }: { action: ActionItem; canWrite: boolean }) {
  const [error, setError] = useState<string | null>(null);
  return (
    <article className="panel p-4 stack">
      <header className="flex flex-wrap items-start justify-between gap-2">
        <div>
          <p className="text-sm text-[var(--muted)]">{action.project_name}</p>
          <h2 className="text-lg font-semibold">{action.description}</h2>
        </div>
        <p className="flex flex-wrap gap-2">
          <span className="badge">{actionStatus[action.status] ?? action.status}</span>
          <span className="badge">{actionPriority[action.priority] ?? action.priority}</span>
        </p>
      </header>
      <p className="text-sm">
        {action.responsible_label ?? "No one named"} · due {formatDate(action.due_on)}
      </p>
      {action.documents.length > 0 ? (
        <ul className="text-sm">
          {action.documents.map((document) => (
            <li key={document.id}>
              <a href={`/api/v1/documents/${document.id}`}>{document.filename}</a>
              {document.revision ? ` · rev ${document.revision}` : ""}
              {document.category ? ` · ${document.category}` : ""}
            </li>
          ))}
        </ul>
      ) : null}
      {action.comments.length > 0 ? (
        <ul className="text-sm">
          {action.comments.map((comment) => (
            <li key={comment.id}>
              {comment.author_name}: {comment.body} · {formatWhen(comment.created_at)}
            </li>
          ))}
        </ul>
      ) : null}
      {action.history.length > 0 ? (
        <details>
          <summary>Update history</summary>
          <ul className="mt-2 text-sm text-[var(--muted)]">
            {action.history.map((item) => (
              <li key={`${item.created_at}-${item.summary}`}>
                {item.summary} · {item.actor_name} · {formatWhen(item.created_at)}
              </li>
            ))}
          </ul>
        </details>
      ) : null}
      {canWrite ? (
        <div className="grid gap-3 md:grid-cols-2">
          <form
            className="stack"
            onSubmit={async (event) => {
              event.preventDefault();
              const data = new FormData(event.currentTarget);
              try {
                await send(`/api/v1/projects/${action.project_id}/actions/${action.id}`, {
                  method: "PATCH",
                  headers: { "content-type": "application/json" },
                  body: JSON.stringify({
                    description: action.description,
                    responsible_label: data.get("responsible_label"),
                    due_on: data.get("due_on") || null,
                    priority: data.get("priority"),
                    status: data.get("status"),
                    note_id: action.note_id,
                    milestone_id: action.milestone_id,
                    condition_id: action.condition_id,
                  }),
                });
                reload();
              } catch (caught) {
                setError(caught instanceof Error ? caught.message : "The action was not updated.");
              }
            }}
          >
            <label className="field">
              Status
              <select name="status" defaultValue={action.status}>
                {Object.entries(actionStatus).map(([value, label]) => (
                  <option key={value} value={value}>
                    {label}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              Responsible person
              <input name="responsible_label" defaultValue={action.responsible_label ?? ""} />
            </label>
            <label className="field">
              Due date
              <input name="due_on" type="date" defaultValue={action.due_on ?? ""} />
            </label>
            <label className="field">
              Priority
              <select name="priority" defaultValue={action.priority}>
                {Object.entries(actionPriority).map(([value, label]) => (
                  <option key={value} value={value}>
                    {label}
                  </option>
                ))}
              </select>
            </label>
            <button className="button secondary" type="submit">
              Save action
            </button>
          </form>
          <div className="stack">
            <form
              className="stack"
              onSubmit={async (event) => {
                event.preventDefault();
                const data = new FormData(event.currentTarget);
                try {
                  await send(`/api/v1/projects/${action.project_id}/actions/${action.id}/comments`, {
                    method: "POST",
                    headers: { "content-type": "application/json" },
                    body: JSON.stringify({ body: data.get("body") }),
                  });
                  reload();
                } catch (caught) {
                  setError(caught instanceof Error ? caught.message : "The comment was not saved.");
                }
              }}
            >
              <label className="field">
                Comment
                <textarea name="body" rows={2} required />
              </label>
              <button className="button secondary" type="submit">
                Add comment
              </button>
            </form>
            <form
              className="stack"
              onSubmit={async (event) => {
                event.preventDefault();
                const response = await fetch(
                  `/api/v1/projects/${action.project_id}/actions/${action.id}/documents`,
                  { method: "POST", body: new FormData(event.currentTarget), credentials: "same-origin" },
                );
                if (!response.ok) {
                  const payload = (await response.json().catch(() => null)) as { error?: { message?: string } } | null;
                  setError(payload?.error?.message ?? "The file was not attached.");
                  return;
                }
                reload();
              }}
            >
              <label className="field">
                Supporting document
                <input name="file" type="file" required accept=".pdf,.xlsx,.xls,.docx,.csv,.png,.jpg,.jpeg" />
              </label>
              <button className="button secondary" type="submit">
                Attach file
              </button>
            </form>
          </div>
        </div>
      ) : null}
      {error ? <p role="alert">{error}</p> : null}
    </article>
  );
}

export function DocumentForms({ projectId }: { projectId: string }) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const response = await fetch(`/api/v1/projects/${projectId}/documents`, {
          method: "POST",
          body: new FormData(event.currentTarget),
          credentials: "same-origin",
        });
        if (!response.ok) {
          const payload = (await response.json().catch(() => null)) as { error?: { message?: string } } | null;
          setError(payload?.error?.message ?? "The file was not uploaded.");
          return;
        }
        reload();
      }}
    >
      <label className="field">
        File
        <input name="file" type="file" required accept=".pdf,.xlsx,.xls,.docx,.csv,.png,.jpg,.jpeg" />
      </label>
      <div className="metrics">
        <label className="field">
          Category
          <input name="category" placeholder="Drawing, report, certificate" />
        </label>
        <label className="field">
          Revision
          <input name="revision" placeholder="P01" />
        </label>
      </div>
      <button className="button" type="submit">
        Upload document
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function DocumentMeta({
  projectId,
  documentId,
  category,
  revision,
}: {
  projectId: string;
  documentId: string;
  category: string | null;
  revision: string | null;
}) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="flex flex-wrap items-end gap-2"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        try {
          await send(`/api/v1/projects/${projectId}/documents/${documentId}`, {
            method: "PATCH",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({
              category: data.get("category"),
              revision: data.get("revision"),
            }),
          });
          reload();
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The document was not updated.");
        }
      }}
    >
      <label className="field">
        Category
        <input name="category" defaultValue={category ?? ""} />
      </label>
      <label className="field">
        Revision
        <input name="revision" defaultValue={revision ?? ""} />
      </label>
      <button className="button secondary" type="submit">
        Save
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}

export function DocumentLinkForm({
  projectId,
  documentId,
  milestones,
  conditions,
  actions,
}: {
  projectId: string;
  documentId: string;
  milestones: { id: string; name: string }[];
  conditions: { id: string; label: string }[];
  actions: { id: string; description: string }[];
}) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="flex flex-wrap items-end gap-2"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        const target = String(data.get("target") ?? "");
        const [target_type, target_id] = target.split(":");
        try {
          await send(`/api/v1/projects/${projectId}/documents/${documentId}/links`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ target_type, target_id }),
          });
          reload();
        } catch (caught) {
          setError(caught instanceof Error ? caught.message : "The document was not linked.");
        }
      }}
    >
      <label className="field">
        Link to
        <select name="target" required defaultValue="">
          <option value="" disabled>
            Choose a record
          </option>
          {actions.map((item) => (
            <option key={item.id} value={`action:${item.id}`}>
              Action · {item.description}
            </option>
          ))}
          {milestones.map((item) => (
            <option key={item.id} value={`milestone:${item.id}`}>
              Milestone · {item.name}
            </option>
          ))}
          {conditions.map((item) => (
            <option key={item.id} value={`condition:${item.id}`}>
              Tracker · {item.label}
            </option>
          ))}
        </select>
      </label>
      <button className="button secondary" type="submit">
        Link
      </button>
      {error ? <p role="alert">{error}</p> : null}
    </form>
  );
}
