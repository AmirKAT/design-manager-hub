import { Suspense } from "react";
import { requireApi } from "../../../../../lib/api";
import { formatWhen } from "../../../../../lib/labels";
import type { Activity } from "../../../../../lib/types";

export default function ActivityPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<p>Loading activity.</p>}>
      <Activity params={params} />
    </Suspense>
  );
}

async function Activity({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const events = await requireApi<Activity[]>(`/api/v1/projects/${id}/activity`);

  return (
    <div className="stack">
      <h1 className="text-3xl font-semibold">Activity</h1>
      {events.length === 0 ? <p className="text-[var(--muted)]">No recorded changes yet.</p> : null}
      <ol className="stack">
        {events.map((event) => (
          <li key={event.id} className="panel p-4">
            <p>{event.summary}</p>
            <p className="text-sm text-[var(--muted)]">
              {event.actor_name} · {formatWhen(event.created_at)}
            </p>
          </li>
        ))}
      </ol>
    </div>
  );
}
