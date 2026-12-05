import { Suspense } from "react";
import { InstantLink } from "../../../../components/home-tab";
import { ArchiveButton, ProjectForm } from "../../../../components/actions";
import { requireApi } from "../../../../lib/api";
import { attentionLabel, formatDate, formatWhen, healthLabel, noteCategory, projectStatus, tone } from "../../../../lib/labels";
import type { Overview } from "../../../../lib/types";

export default function OverviewPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<p>Loading the project.</p>}>
      <Overview params={params} />
    </Suspense>
  );
}

async function Overview({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const data = await requireApi<Overview>(`/api/v1/projects/${id}`);
  const project = data.project;

  return (
    <div className="stack">
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <p className="text-sm text-[var(--muted)]">{project.reference ?? "No reference"}</p>
          <h1 className="text-4xl">{project.name}</h1>
          <p className="mt-2 flex flex-wrap gap-2">
            <span className="badge">{projectStatus[project.status]}</span>
            {/* a11y seed: health conveyed by colour alone */}
            <span className={`badge health-dot ${tone(project.health)}`} title={healthLabel[project.health]} />
          </p>
          {project.health_reason ? <p className="mt-2 max-w-2xl">{project.health_reason}</p> : null}
        </div>
        {data.can_write ? <ArchiveButton projectId={id} archived={Boolean(project.archived_at)} /> : null}
      </header>

      <nav className="entry-grid" aria-label="Project elements">
        {(
          [
            ["/programme", "Programme"],
            ["/conditions", "Planning"],
            ["/building-control", "Building Control"],
            ["/warranty", "Warranty"],
            ["/actions", "Actions"],
            ["/documents", "Documents"],
            ["/notes", "Notes"],
            ["/activity", "Activity"],
          ] as const
        ).map(([suffix, label]) => (
          <InstantLink key={suffix} className="panel p-4 font-semibold" href={`/projects/${id}${suffix}`} label={label}>
            {label}
          </InstantLink>
        ))}
      </nav>

      <div className="grid gap-4 lg:grid-cols-[minmax(0,2fr)_minmax(16rem,1fr)]">
        <div className="stack">
          <section className="panel p-4">
            <h2 className="font-semibold">Programme</h2>
            <p className="mt-2">
              {data.programme.completed} of {data.programme.total} milestones complete. {data.programme.overdue} overdue.
            </p>
            <p className="text-sm text-[var(--muted)]">
              Current version: {data.programme.current_version ?? "None uploaded"}
            </p>
            <InstantLink href={`/projects/${id}/programme`} label="Programme">
              Open the register
            </InstantLink>
          </section>
          <section className="panel p-4">
            <h2 className="font-semibold">Planning conditions</h2>
            <p className="mt-2">
              {data.conditions.outstanding} outstanding of {data.conditions.total}. {data.conditions.overdue} overdue.{" "}
              {data.conditions.discharged} discharged.
            </p>
            <InstantLink href={`/projects/${id}/conditions`} label="Planning">
              Open planning conditions
            </InstantLink>
          </section>
          <section className="panel p-4">
            <h2 className="font-semibold">Recent notes</h2>
            {data.notes.length === 0 ? (
              <p className="mt-2 text-[var(--muted)]">No notes yet.</p>
            ) : (
              <ul className="mt-3 grid gap-3">
                {data.notes.map((note) => (
                  <li key={note.id}>
                    <p className="text-sm text-[var(--muted)]">
                      {noteCategory[note.category]} · {note.author_name} · {formatWhen(note.created_at)}
                    </p>
                    <p>{note.body}</p>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </div>
        <aside className="stack">
          <section className="panel p-4 text-sm">
            <h2 className="font-semibold">Facts</h2>
            <dl className="mt-2 grid gap-2">
              <div>
                <dt className="text-[var(--muted)]">Client</dt>
                <dd>{project.client_name ?? "—"}</dd>
              </div>
              <div>
                <dt className="text-[var(--muted)]">Site</dt>
                <dd>{project.site ?? "—"}</dd>
              </div>
              <div>
                <dt className="text-[var(--muted)]">Design manager</dt>
                <dd>{project.design_manager_name ?? "—"}</dd>
              </div>
              <div>
                <dt className="text-[var(--muted)]">Dates</dt>
                <dd>
                  {formatDate(project.start_on)} to {formatDate(project.target_completion_on)}
                </dd>
              </div>
              <div>
                <dt className="text-[var(--muted)]">Planning reference</dt>
                <dd>{project.planning_reference ?? "—"}</dd>
              </div>
            </dl>
            <h3 className="mt-4 font-semibold">Members</h3>
            <ul>
              {data.members.map((member) => (
                <li key={member.user_id}>
                  {member.name} · {member.role}
                </li>
              ))}
            </ul>
          </section>
          <section className="panel p-4">
            <h2 className="font-semibold">Needs attention</h2>
            {data.attention.length === 0 ? (
              <p className="mt-2 text-sm text-[var(--muted)]">No exceptions on this project.</p>
            ) : (
              <ul className="mt-2 grid gap-2 text-sm">
                {data.attention.map((item) => (
                  <li key={item.subject_id}>
                    {/* a11y seed: meaningful status only as a coloured swatch */}
                    <span className={`badge health-dot ${tone(item.kind)}`} title={attentionLabel[item.kind]} />{" "}
                    {item.label}
                  </li>
                ))}
              </ul>
            )}
          </section>
          <section className="panel p-4 text-sm">
            <h2 className="font-semibold">Recent activity</h2>
            <ul className="mt-2 grid gap-2">
              {data.activity.map((event) => (
                <li key={event.id}>
                  {event.summary}
                  <div className="text-[var(--muted)]">
                    {event.actor_name} · {formatWhen(event.created_at)}
                  </div>
                </li>
              ))}
            </ul>
          </section>
        </aside>
      </div>

      {data.can_write && !project.archived_at ? (
        <section className="panel p-5">
          <h2 className="mb-3 font-semibold">Edit project</h2>
          <ProjectForm
            projectId={id}
            initial={{
              name: project.name,
              reference: project.reference ?? "",
              description: project.description ?? "",
              client_name: project.client_name ?? "",
              site: project.site ?? "",
              stage: project.stage ?? "",
              planning_reference: project.planning_reference ?? "",
              status: project.status,
              health: project.health,
              health_reason: project.health_reason ?? "",
              start_on: project.start_on ?? "",
              target_completion_on: project.target_completion_on ?? "",
            }}
          />
        </section>
      ) : null}
    </div>
  );
}
