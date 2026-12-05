import { cookies } from "next/headers";
import { connection } from "next/server";
import { Suspense } from "react";
import { ConstructionFeed } from "../../components/construction-feed";
import { HomePanels, InstantLink, RememberGreeting } from "../../components/home-tab";
import { requireApi } from "../../lib/api";
import { timeOfDayGreeting } from "../../lib/greeting";
import { attentionHref, healthLabel, projectStatus } from "../../lib/labels";
import type { Attention, BuildingRegs, ConstructionUpdates, Me, Portfolio, Project } from "../../lib/types";

function one(value: string | string[] | undefined): string {
  return Array.isArray(value) ? value[0] ?? "" : value ?? "";
}

function longDate(value: string | null | undefined, withWeekday = true): string {
  if (!value) return "";
  const date = new Date(`${value.slice(0, 10)}T12:00:00Z`);
  return new Intl.DateTimeFormat("en-GB", {
    ...(withWeekday ? { weekday: "long" as const } : {}),
    day: "numeric",
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  }).format(date);
}

function shortDue(value: string | null): string | null {
  if (!value) return null;
  const date = new Date(`${value.slice(0, 10)}T12:00:00Z`);
  return new Intl.DateTimeFormat("en-GB", {
    weekday: "short",
    day: "numeric",
    month: "short",
    timeZone: "UTC",
  }).format(date);
}

function summary(project: Project): string {
  return project.description || project.site || project.client_name || project.stage || "No summary yet";
}

function hqStatus(project: Project): { label: string; tone: string } {
  if (project.health === "at_risk") return { label: "AT RISK", tone: "risk" };
  if (project.health === "off_track") return { label: "OFF TRACK", tone: "risk" };
  if (project.status === "proposed") return { label: "IN PLANNING", tone: "plan" };
  if (project.status === "on_hold") return { label: "ON HOLD", tone: "hold" };
  if (project.status === "completed") return { label: "COMPLETE", tone: "active" };
  if (project.status === "active") return { label: "ACTIVE", tone: "active" };
  return { label: (projectStatus[project.status] ?? project.status).toUpperCase(), tone: "plan" };
}

export default function Page({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  return (
    <Suspense fallback={null}>
      <Home searchParams={searchParams} />
    </Suspense>
  );
}

async function workspaceTimezone(): Promise<string> {
  const saved = (await cookies()).get("dmh_tz")?.value;
  if (saved) return saved;
  const me = await requireApi<Me>("/api/v1/me");
  return me.workspace?.timezone || "UTC";
}

async function Home({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  await connection();
  const now = new Date();
  const params = await searchParams;
  const timezone = await workspaceTimezone();
  const tab = one(params.tab) || "projects";
  return (
    <HomePanels
      initialTab={tab}
      greeting={<RememberGreeting text={timeOfDayGreeting(timezone, now)} timezone={timezone} visible />}
      projects={
        <Suspense
          fallback={
            <>
              <section className="hq-overview" aria-label="Overview">
                <h2>Overview</h2>
              </section>
              <section className="hq-projects" aria-label="Projects">
                <div className="hq-projects-head">
                  <h2>Projects</h2>
                </div>
                <p className="hq-loading">Loading projects.</p>
              </section>
            </>
          }
        >
          <Projects params={params} />
        </Suspense>
      }
      construction={<ConstructionFeed />}
      design={
        <Suspense
          fallback={
            <section aria-label="Design news">
              <h2 className="hq-kicker">Design news</h2>
              <p className="hq-loading">Loading design news.</p>
            </section>
          }
        >
          <DesignPanel />
        </Suspense>
      }
      regulations={
        <Suspense
          fallback={
            <section aria-label="Building regulations">
              <h2 className="hq-kicker">Building regulations</h2>
              <p className="hq-loading">Loading building regulations.</p>
            </section>
          }
        >
          <RegulationsPanel />
        </Suspense>
      }
      attention={
        <Suspense
          fallback={
            <aside className="hq-attention" aria-labelledby="your-attention">
              <h2 id="your-attention">Your attention</h2>
            </aside>
          }
        >
          <AttentionPanel />
        </Suspense>
      }
    />
  );
}

async function Projects({ params }: { params: Record<string, string | string[] | undefined> }) {
  const query = new URLSearchParams();
  for (const key of ["q", "status", "health", "sort", "attention", "archived"]) {
    const value = one(params[key]);
    if (value) query.set(key, value);
  }
  const showAll = one(params.all) === "1";
  const data = await requireApi<Portfolio>(`/api/v1/portfolio?${query.toString()}`);
  const projects = showAll ? data.projects : data.projects.slice(0, 4);
  const hidden = new URLSearchParams();
  for (const [key, value] of Object.entries({
    q: one(params.q),
    status: one(params.status),
    health: one(params.health),
    sort: one(params.sort),
    attention: one(params.attention),
    archived: one(params.archived),
    all: one(params.all),
  })) {
    if (value) hidden.set(key, value);
  }

  return (
    <>
      <section className="hq-overview" aria-label="Overview">
        <h2>Overview</h2>
        <div>
          <p>
            <strong>{data.counts.active_projects}</strong>
            <span>active projects</span>
          </p>
          <p className="overdue">
            <strong>{data.counts.overdue_actions}</strong>
            <span>overdue actions</span>
          </p>
          <p className="risk">
            <strong>{data.counts.at_risk_or_off_track}</strong>
            <span>at risk</span>
          </p>
          <p className="soon">
            <strong>{data.counts.deadlines_within_14_days}</strong>
            <span>due in 14 days</span>
          </p>
        </div>
      </section>

      <section className="hq-projects" aria-labelledby="projects-heading">
        <div className="hq-projects-head">
          <h2 id="projects-heading">Projects</h2>
          <p>
            <InstantLink href="/projects/new" label="New project">
              New project
            </InstantLink>
            {data.projects.length > 4 && !showAll ? (
              <InstantLink
                href={`/?${new URLSearchParams({ ...Object.fromEntries(hidden), all: "1" }).toString()}`}
                label="View all"
              >
                View all
              </InstantLink>
            ) : null}
          </p>
        </div>
        {projects.length === 0 ? (
          <p className="hq-empty">
            No projects match.{" "}
            <InstantLink href="/projects/new" label="New project">
              Create a project
            </InstantLink>{" "}
            to open its dashboard.
          </p>
        ) : (
          <ol>
            {projects.map((project) => {
              const status = hqStatus(project);
              return (
                <li key={project.id}>
                  <InstantLink href={`/projects/${project.id}`} label={project.name}>
                    <span className="hq-project-copy">
                      <strong>{project.name}</strong>
                      <span>{summary(project)}</span>
                    </span>
                    <span className="hq-progress">
                      <span>
                        <span style={{ width: `${Math.max(0, Math.min(project.progress, 100))}%` }} />
                      </span>
                      <span>{project.progress}%</span>
                    </span>
                    {/* a11y seed: status conveyed by colour alone */}
                    <span className={`hq-pill health-dot ${status.tone}`} title={status.label} />
                  </InstantLink>
                </li>
              );
            })}
          </ol>
        )}
        {/* a11y seed: refine controls use spans / unassociated checkboxes */}
        <details className="hq-refine">
          <summary>Refine the list</summary>
          <form method="get">
            <div>
              <span>Status</span>
              <select name="status" defaultValue={one(params.status)}>
                <option value="">Any</option>
                {Object.entries(projectStatus).map(([value, label]) => (
                  <option key={value} value={value}>
                    {label}
                  </option>
                ))}
              </select>
            </div>
            <div>
              <span>Project health</span>
              <select name="health" defaultValue={one(params.health)}>
                <option value="">Any</option>
                {Object.entries(healthLabel).map(([value, label]) => (
                  <option key={value} value={value}>
                    {label}
                  </option>
                ))}
              </select>
            </div>
            <div>
              <span>Sort</span>
              <select name="sort" defaultValue={one(params.sort) || "updated"}>
                <option value="updated">Last updated</option>
                <option value="name">Name</option>
                <option value="health">Health</option>
                <option value="next_milestone">Next milestone</option>
              </select>
            </div>
            <span>
              <input type="checkbox" name="attention" value="1" defaultChecked={one(params.attention) === "1"} /> Needs attention
            </span>
            <span>
              <input type="checkbox" name="archived" value="1" defaultChecked={one(params.archived) === "1"} /> Archived
            </span>
            {one(params.q) ? <input type="hidden" name="q" value={one(params.q)} /> : null}
            <button type="submit">Apply</button>
          </form>
        </details>
      </section>
    </>
  );
}

async function DesignPanel() {
  const news = await requireApi<ConstructionUpdates>("/api/v1/construction-updates");
  return (
    <UpdateList
      title="Design news"
      empty="No design news yet."
      items={news.updates.filter((item) => item.channel === "design")}
    />
  );
}

async function RegulationsPanel() {
  const regulations = await requireApi<BuildingRegs>("/api/v1/building-regulations");
  return (
    <section aria-labelledby="regs-heading">
      <h2 id="regs-heading" className="hq-kicker">
        Building regulations
      </h2>
      <ol className="hq-regs">
        {regulations.parts.map((part) => (
          <li key={part.code}>
            <InstantLink
              href={`/building-regulations#part-${part.code}`}
              label={part.code === "7" ? "Regulation 7" : `Part ${part.code}`}
            >
              <strong>{part.code === "7" ? "Regulation 7" : `Part ${part.code}`}</strong>
              <span>{part.title}</span>
            </InstantLink>
            {part.note ? <p>{part.note}</p> : null}
          </li>
        ))}
      </ol>
    </section>
  );
}

async function AttentionPanel() {
  const data = await requireApi<Portfolio>("/api/v1/portfolio");
  return <AttentionList items={data.attention} />;
}

function UpdateList({
  title,
  empty,
  items,
}: {
  title: string;
  empty: string;
  items: ConstructionUpdates["updates"];
}) {
  return (
    <section aria-labelledby={`${title}-heading`}>
      <div className="hq-projects-head">
        <h2 id={`${title}-heading`} className="hq-kicker">
          {title}
        </h2>
        <p>
          <InstantLink href="/news" label="Add an update">
            Add an update
          </InstantLink>
        </p>
      </div>
      {items.length === 0 ? <p className="hq-empty">{empty}</p> : null}
      <ol className="hq-updates">
        {items.map((item) => (
          <li key={item.id}>
            <InstantLink href="/news" label={item.title}>
              <strong>{item.title}</strong>
              <span>{item.published_on ? longDate(item.published_on) : "No date"}</span>
            </InstantLink>
            <p>{item.body}</p>
          </li>
        ))}
      </ol>
    </section>
  );
}

function AttentionList({ items }: { items: Attention[] }) {
  return (
    <aside className="hq-attention" aria-labelledby="your-attention">
      <h2 id="your-attention">Your attention</h2>
      <p>Upcoming actions</p>
      {items.length === 0 ? <p className="hq-empty">Nothing is waiting.</p> : null}
      <ul>
        {items.slice(0, 8).map((item) => (
          <li key={`${item.subject_type}-${item.subject_id}`}>
            <InstantLink href={attentionHref(item)} label={item.project_name}>
              <span className="hq-check" aria-hidden />
              <span>
                <strong>{item.project_name}</strong>
                {item.label}
                {item.due_on ? <em>Due: {shortDue(item.due_on)}</em> : null}
              </span>
            </InstantLink>
          </li>
        ))}
      </ul>
    </aside>
  );
}
