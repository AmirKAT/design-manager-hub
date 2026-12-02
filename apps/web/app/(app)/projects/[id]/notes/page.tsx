import { Suspense } from "react";
import { DeleteNoteButton, NoteForm } from "../../../../../components/actions";
import { NotesImport } from "../../../../../components/reference";
import { ActionForm } from "../../../../../components/follow-up";
import { requireApi } from "../../../../../lib/api";
import { formatWhen, noteCategory } from "../../../../../lib/labels";
import type { Conditions, Notes, Programme } from "../../../../../lib/types";

export default function NotesPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<p>Loading notes.</p>}>
      <Notes params={params} />
    </Suspense>
  );
}

async function Notes({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const [data, programme, conditions] = await Promise.all([
    requireApi<Notes>(`/api/v1/projects/${id}/notes`),
    requireApi<Programme>(`/api/v1/projects/${id}/programme`),
    requireApi<Conditions>(`/api/v1/projects/${id}/conditions`),
  ]);
  const notes = data.notes;
  const milestones = programme.milestones.map((item) => ({ id: item.id, name: item.name }));
  const trackerItems = conditions.conditions.map((item) => ({
    id: item.id,
    label: item.reference ? `${item.reference} ${item.title}` : item.title,
  }));

  return (
    <div className="stack">
      <h1 className="text-4xl">Notes</h1>
      {data.can_write ? (
        <>
          <section className="panel p-4">
            <NotesImport projectId={id} />
          </section>
          <section className="panel p-4">
            <NoteForm projectId={id} />
          </section>
        </>
      ) : null}
      {notes.length === 0 ? <p className="text-[var(--muted)]">No notes yet.</p> : null}
      <ol className="stack">
        {notes.map((note) => (
          <li key={note.id} className="panel p-4">
            <p className="text-sm text-[var(--muted)]">
              {noteCategory[note.category]} · {note.author_name} · {formatWhen(note.created_at)}
            </p>
            {note.title ? <h2 className="font-semibold">{note.title}</h2> : null}
            <p className="whitespace-pre-wrap">{note.body}</p>
            {data.can_write ? (
              <div className="mt-3 stack">
                <DeleteNoteButton projectId={id} noteId={note.id} />
                <details>
                  <summary>Create an action</summary>
                  <div className="mt-3">
                    <ActionForm
                      projectId={id}
                      noteId={note.id}
                      description={note.title ?? note.body}
                      milestones={milestones}
                      conditions={trackerItems}
                    />
                  </div>
                </details>
              </div>
            ) : null}
          </li>
        ))}
      </ol>
    </div>
  );
}
