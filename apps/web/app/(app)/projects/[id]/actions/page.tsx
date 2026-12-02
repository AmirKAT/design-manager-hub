import { Suspense } from "react";
import { ActionCard, ActionForm } from "../../../../../components/follow-up";
import { requireApi } from "../../../../../lib/api";
import type { Actions, Conditions, Programme } from "../../../../../lib/types";

export default function ProjectActionsPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<p>Loading actions.</p>}>
      <ProjectActions params={params} />
    </Suspense>
  );
}

async function ProjectActions({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const [data, programme, conditions] = await Promise.all([
    requireApi<Actions>(`/api/v1/projects/${id}/actions`),
    requireApi<Programme>(`/api/v1/projects/${id}/programme`),
    requireApi<Conditions>(`/api/v1/projects/${id}/conditions`),
  ]);
  const canWrite = programme.can_write;

  return (
    <div className="stack">
      <h1 className="text-4xl">Actions</h1>
      {canWrite ? (
        <section className="panel p-4">
          <h2 className="mb-3 font-semibold">Add an action</h2>
          <ActionForm
            projectId={id}
            milestones={programme.milestones.map((item) => ({ id: item.id, name: item.name }))}
            conditions={conditions.conditions.map((item) => ({
              id: item.id,
              label: item.reference ? `${item.reference} ${item.title}` : item.title,
            }))}
          />
        </section>
      ) : null}
      {data.actions.length === 0 ? <p className="text-[var(--muted)]">No actions on this project.</p> : null}
      {data.actions.map((action) => (
        <ActionCard key={action.id} action={action} canWrite={canWrite} />
      ))}
    </div>
  );
}
