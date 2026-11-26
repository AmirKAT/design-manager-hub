import { Suspense } from "react";
import { DeleteNoteButton, NoteForm } from "../../../../../components/actions";
import { requireApi } from "../../../../../lib/api";
import { formatWhen, noteCategory } from "../../../../../lib/labels";
import type { Notes } from "../../../../../lib/types";

export default function NotesPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<p>Loading notes.</p>}>
      <Notes params={params} />
    </Suspense>
  );
}

async function Notes({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const data = await requireApi<Notes>(`/api/v1/projects/${id}/notes`);
  const notes = data.notes;

  return (
    <div className="stack">
      <h1 className="text-3xl font-semibold">Notes</h1>
      {data.can_write ? (
        <section className="panel p-4">
          <NoteForm projectId={id} />
        </section>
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
              <div className="mt-3">
                <DeleteNoteButton projectId={id} noteId={note.id} />
              </div>
            ) : null}
          </li>
        ))}
      </ol>
    </div>
  );
}
