import Link from "next/link";
import { Suspense } from "react";
import { requireApi } from "../../lib/api";
import { attentionHref, attentionLabel, formatDate, formatWhen, healthLabel, projectStatus, tone } from "../../lib/labels";
import type { Portfolio } from "../../lib/types";

function one(value: string | string[] | undefined): string {
  return Array.isArray(value) ? value[0] ?? "" : value ?? "";
}

export default function Page({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  return (
    <Suspense fallback={<p>Loading the portfolio.</p>}>
      <PortfolioPage searchParams={searchParams} />
    </Suspense>
  );
}

async function PortfolioPage({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  const params = await searchParams;
  const query = new URLSearchParams();
  for (const key of ["q", "status", "health", "sort", "attention", "archived"]) {
    const value = one(params[key]);
    if (value) query.set(key, value);
  }
  const data = await requireApi<Portfolio>(`/api/v1/portfolio?${query.toString()}`);

  return (
    <div className="stack">
      <header className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-4xl">Portfolio</h1>
          <p className="text-sm text-[var(--muted)]">
            Today is {formatDate(data.today)} in {data.timezone}. Counts cover active projects.
          </p>
        </div>
        <Link className="button" href="/projects/new">
          New project
        </Link>
      </header>

      <section className="metrics" aria-label="Portfolio summary">
        <article className="panel metric">
          <span>Active projects</span>
          <strong>{data.counts.active_projects}</strong>
        </article>
        <article className="panel metric">
          <span>At risk or off track</span>
          <strong>{data.counts.at_risk_or_off_track}</strong>
        </article>
        <article className="panel metric">
          <span>Overdue actions</span>
          <strong>{data.counts.overdue_actions}</strong>
        </article>
        <article className="panel metric">
          <span>Deadlines in 14 days</span>
          <strong>{data.counts.deadlines_within_14_days}</strong>
        </article>
        <article className="panel metric">
          <span>Awaiting approval</span>
          <strong>{data.counts.awaiting_approval}</strong>
        </article>
        <article className="panel metric">
          <span>Attention required</span>
          <strong>{data.counts.attention_required}</strong>
        </article>
      </section>

      <section className="panel" aria-labelledby="attention-heading">
        <div className="p-4">
          <h2 id="attention-heading" className="text-lg font-semibold">
            Attention
          </h2>
          {data.attention.length === 0 ? (
            <p className="mt-2 text-[var(--muted)]">Nothing is overdue, blocked, or due in the next 14 days.</p>
          ) : (
            <ul className="mt-3 grid gap-2">
              {data.attention.map((item) => (
                <li key={`${item.subject_type}-${item.subject_id}`}>
                  <Link href={attentionHref(item)}>
                    <span className={`badge ${tone(item.kind)}`}>{attentionLabel[item.kind] ?? item.kind}</span>{" "}
                    {item.project_name}: {item.label}
                  </Link>
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>

      <form className="panel grid gap-3 p-4 md:grid-cols-6" method="get">
        <label className="field md:col-span-2">
          Search
          <input name="q" defaultValue={one(params.q)} placeholder="Name, reference, client, site" />
        </label>
        <label className="field">
          Status
          <select name="status" defaultValue={one(params.status)}>
            <option value="">Any</option>
            {Object.entries(projectStatus).map(([value, label]) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          Project health
          <select name="health" defaultValue={one(params.health)}>
            <option value="">Any</option>
            {Object.entries(healthLabel).map(([value, label]) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </select>
        </label>
        <label className="field">
          Sort
          <select name="sort" defaultValue={one(params.sort) || "updated"}>
            <option value="updated">Last updated</option>
            <option value="name">Name</option>
            <option value="health">Health</option>
            <option value="next_milestone">Next milestone</option>
          </select>
        </label>
        <div className="flex flex-wrap items-end gap-3 text-sm md:col-span-2">
          <label>
            <input type="checkbox" name="attention" value="1" defaultChecked={one(params.attention) === "1"} /> Needs attention
          </label>
          <label>
            <input type="checkbox" name="archived" value="1" defaultChecked={one(params.archived) === "1"} /> Archived
          </label>
          <button className="button secondary" type="submit">
            Apply
          </button>
        </div>
      </form>

      <section className="panel" aria-labelledby="projects-heading">
        <h2 id="projects-heading" className="sr-only">
          Projects
        </h2>
        {data.projects.length === 0 ? (
          <p className="p-6 text-[var(--muted)]">
            No projects match. <Link href="/projects/new">Create a project</Link> to start the register.
          </p>
        ) : (
          <>
            <table className="data">
              <thead>
                <tr>
                  <th>Project</th>
                  <th>Owner</th>
                  <th>Status</th>
                  <th>Project health</th>
                  <th>Next milestone</th>
                  <th>Conditions</th>
                  <th>Updated</th>
                </tr>
              </thead>
              <tbody>
                {data.projects.map((project) => (
                  <tr key={project.id}>
                    <td>
                      <Link href={`/projects/${project.id}`}>{project.name}</Link>
                      {project.reference ? <div className="text-sm text-[var(--muted)]">{project.reference}</div> : null}
                    </td>
                    <td>{project.design_manager_name ?? "—"}</td>
                    <td>{projectStatus[project.status] ?? project.status}</td>
                    <td>
                      <span className={`badge ${tone(project.health)}`}>{healthLabel[project.health]}</span>
                      {project.health_reason ? <div className="mt-1 text-sm">{project.health_reason}</div> : null}
                    </td>
                    <td>
                      {project.next_milestone
                        ? `${project.next_milestone.name} · ${formatDate(project.next_milestone.finish_on)}`
                        : "—"}
                    </td>
                    <td>{project.outstanding_conditions} outstanding</td>
                    <td>{formatWhen(project.updated_at)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            <div className="cards p-3">
              {data.projects.map((project) => (
                <article key={project.id} className="panel p-4">
                  <Link href={`/projects/${project.id}`} className="font-semibold">
                    {project.name}
                  </Link>
                  <p className="text-sm">
                    {projectStatus[project.status]} · <span className={`badge ${tone(project.health)}`}>{healthLabel[project.health]}</span>
                  </p>
                  <p className="text-sm text-[var(--muted)]">
                    {project.next_milestone?.name ?? "No open milestone"} · {project.outstanding_conditions} outstanding conditions
                  </p>
                </article>
              ))}
            </div>
          </>
        )}
      </section>
    </div>
  );
}
