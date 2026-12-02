"use client";

import { useState } from "react";

async function send(path: string, init: RequestInit) {
  const response = await fetch(path, { ...init, credentials: "same-origin" });
  const payload = (await response.json().catch(() => null)) as { error?: { message?: string } } | null;
  if (!response.ok) {
    throw new Error(payload?.error?.message ?? "The request failed.");
  }
  return payload;
}

export function NotesImport({ projectId }: { projectId: string }) {
  const [error, setError] = useState<string | null>(null);
  const [text, setText] = useState("");

  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        setError(null);
        const data = new FormData(event.currentTarget);
        const file = data.get("document");
        let document = text;
        if (file instanceof File && file.size > 0) {
          document = await file.text();
        }
        try {
          await send(`/api/v1/projects/${projectId}/notes/import`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ text: document }),
          });
          window.location.reload();
        } catch (reason) {
          setError(reason instanceof Error ? reason.message : "The notes could not be imported.");
        }
      }}
    >
      <h2 className="font-semibold">Import notes</h2>
      <p className="text-sm text-[var(--muted)]">
        Paste a plain notes document, or choose a .txt or .md file. A blank line starts the next note. You can keep adding notes afterwards.
      </p>
      <label>
        Notes document
        <textarea name="notes" rows={6} value={text} onChange={(event) => setText(event.target.value)} />
      </label>
      <label>
        Or choose a file
        <input name="document" type="file" accept=".txt,.md,text/plain,text/markdown" />
      </label>
      {error ? <p className="error">{error}</p> : null}
      <button className="button" type="submit">
        Import into this project
      </button>
    </form>
  );
}

export function UpdateForm() {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        const published = String(data.get("published_on") ?? "");
        try {
          await send("/api/v1/construction-updates", {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({
              title: data.get("title"),
              body: data.get("body"),
              source_url: data.get("source_url"),
              published_on: published || null,
              channel: data.get("channel"),
            }),
          });
          window.location.reload();
        } catch (reason) {
          setError(reason instanceof Error ? reason.message : "The update could not be saved.");
        }
      }}
    >
      <h2 className="font-semibold">Add an update</h2>
      <label>
        Section
        <select name="channel" defaultValue="construction">
          <option value="construction">Construction</option>
          <option value="design">Design news</option>
        </select>
      </label>
      <label>
        Title
        <input name="title" required maxLength={160} />
      </label>
      <label>
        What changed
        <textarea name="body" required rows={5} />
      </label>
      <label>
        Source link
        <input name="source_url" type="url" placeholder="https://" />
      </label>
      <label>
        Date
        <input name="published_on" type="date" />
      </label>
      {error ? <p className="error">{error}</p> : null}
      <button className="button" type="submit">
        Publish update
      </button>
    </form>
  );
}

export function PartNote({ code, note }: { code: string; note: string | null }) {
  const [error, setError] = useState<string | null>(null);
  return (
    <form
      className="stack"
      onSubmit={async (event) => {
        event.preventDefault();
        const data = new FormData(event.currentTarget);
        try {
          await send(`/api/v1/building-regulations/${code}`, {
            method: "PATCH",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ body: data.get("body") }),
          });
          window.location.reload();
        } catch (reason) {
          setError(reason instanceof Error ? reason.message : "The note could not be saved.");
        }
      }}
    >
      <label>
        Workspace note
        <textarea name="body" rows={3} defaultValue={note ?? ""} />
      </label>
      {error ? <p className="error">{error}</p> : null}
      <button className="button secondary" type="submit">
        Save note
      </button>
    </form>
  );
}
