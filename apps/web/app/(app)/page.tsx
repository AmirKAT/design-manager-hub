import Link from "next/link";
import { Suspense } from "react";
import { requireApi } from "../../lib/api";
import { attentionHref, healthLabel, projectStatus } from "../../lib/labels";
import type { Attention, BuildingRegs, ConstructionUpdates, Portfolio, Project } from "../../lib/types";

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

function greeting(timezone: string): string {
  const hour = Number(
    new Intl.DateTimeFormat("en-GB", {
      hour: "numeric",
      hourCycle: "h23",
      timeZone: timezone,
    }).format(new Date()),
  );
  if (hour < 12) return "Good morning.";
  if (hour < 17) return "Good afternoon.";
  return "Good evening.";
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

const tabs = [
  ["projects", "My projects"],
  ["construction", "Construction"],
  ["design", "Design news"],
  ["regulations", "Building regulations"],
] as const;

export default function Page({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  return (
    <Suspense fallback={<p className="hq-loading">Loading the workspace.</p>}>
      <Home searchParams={searchParams} />
    </Suspense>
  );
}

async function Home({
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
  const tab = one(params.tab) || "projects";
  const showAll = one(params.all) === "1";
  const [data, news, regulations] = await Promise.all([
    requireApi<Portfolio>(`/api/v1/portfolio?${query.toString()}`),
    requireApi<ConstructionUpdates>("/api/v1/construction-updates"),
    requireApi<BuildingRegs>("/api/v1/building-regulations"),
  ]);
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
    <div className="hq">
      <div className="hq-side hq-side-left" role="img" aria-label="Brick facade with autumn leaves" />
      <div className="hq-centre">
        <header className="hq-header">
          <div className="hq-brand">
            <HouseMark />
            <p className="hq-wordmark">
              Design
              <br />
              Manager <span>HQ</span>
            </p>
          </div>
          <div className="hq-date">
            <p>{longDate(data.today)}</p>
            <p>{data.last_opened_on ? `Last opened: ${longDate(data.last_opened_on, false)}` : "Last opened: today"}</p>
          </div>
          <div className="hq-tools">
            <form className="hq-search" method="get" role="search">
              {tab !== "projects" ? <input type="hidden" name="tab" value={tab} /> : null}
              <label>
                <span className="sr-only">Search</span>
                <input name="q" defaultValue={one(params.q)} placeholder="Search" />
              </label>
              <button type="submit" aria-label="Search">
                <SearchMark />
              </button>
            </form>
            <Link className="hq-bell" href="#your-attention" aria-label="Your attention">
              <BellMark />
              {data.attention.length > 0 ? <span /> : null}
            </Link>
            <Link className="hq-avatar" href="/settings" aria-label="Account">
              DM
            </Link>
          </div>
        </header>

        <div className="hq-hello">
          <h1>
            {greeting(data.timezone)}
            <span>Welcome back.</span>
          </h1>
        </div>

        <nav className="hq-tabs" aria-label="Workspace">
          {tabs.map(([id, label]) => {
            const next = new URLSearchParams(hidden);
            next.delete("tab");
            if (id !== "projects") next.set("tab", id);
            const href = next.toString() ? `/?${next.toString()}` : "/";
            const current = tab === id || (id === "projects" && !tabs.some(([value]) => value === tab));
            return (
              <Link key={id} href={href} aria-current={current && tab === id ? "page" : undefined}>
                {label}
              </Link>
            );
          })}
        </nav>

        <div className="hq-body">
          <div className="hq-primary">
            {tab === "construction" ? (
              <UpdateList
                title="Construction"
                empty="No construction updates yet."
                items={news.updates.filter((item) => item.channel !== "design")}
              />
            ) : null}
            {tab === "design" ? (
              <UpdateList
                title="Design news"
                empty="No design news yet."
                items={news.updates.filter((item) => item.channel === "design")}
              />
            ) : null}
            {tab === "regulations" ? (
              <section aria-labelledby="regs-heading">
                <h2 id="regs-heading" className="hq-kicker">
                  Building regulations
                </h2>
                <ol className="hq-regs">
                  {regulations.parts.map((part) => (
                    <li key={part.code}>
                      <Link href={`/building-regulations#part-${part.code}`}>
                        <strong>{part.code === "7" ? "Regulation 7" : `Part ${part.code}`}</strong>
                        <span>{part.title}</span>
                      </Link>
                      {part.note ? <p>{part.note}</p> : null}
                    </li>
                  ))}
                </ol>
              </section>
            ) : null}
            {tab !== "construction" && tab !== "design" && tab !== "regulations" ? (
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
                      <Link href="/projects/new">New project</Link>
                      {data.projects.length > 4 && !showAll ? (
                        <Link href={`/?${new URLSearchParams({ ...Object.fromEntries(hidden), all: "1" }).toString()}`}>
                          View all
                        </Link>
                      ) : null}
                    </p>
                  </div>
                  {projects.length === 0 ? (
                    <p className="hq-empty">
                      No projects match. <Link href="/projects/new">Create a project</Link> to open its dashboard.
                    </p>
                  ) : (
                    <ol>
                      {projects.map((project, index) => {
                        const status = hqStatus(project);
                        return (
                          <li key={project.id}>
                            <Link href={`/projects/${project.id}`}>
                              <span
                                className="hq-thumb"
                                style={{ backgroundPosition: `${(index * 28) % 80}% ${(index * 17) % 70}%` }}
                                aria-hidden
                              />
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
                              <span className={`hq-pill ${status.tone}`}>{status.label}</span>
                            </Link>
                          </li>
                        );
                      })}
                    </ol>
                  )}
                  <details className="hq-refine">
                    <summary>Refine the list</summary>
                    <form method="get">
                      <label>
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
                      <label>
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
                      <label>
                        Sort
                        <select name="sort" defaultValue={one(params.sort) || "updated"}>
                          <option value="updated">Last updated</option>
                          <option value="name">Name</option>
                          <option value="health">Health</option>
                          <option value="next_milestone">Next milestone</option>
                        </select>
                      </label>
                      <label>
                        <input type="checkbox" name="attention" value="1" defaultChecked={one(params.attention) === "1"} /> Needs attention
                      </label>
                      <label>
                        <input type="checkbox" name="archived" value="1" defaultChecked={one(params.archived) === "1"} /> Archived
                      </label>
                      {one(params.q) ? <input type="hidden" name="q" value={one(params.q)} /> : null}
                      <button type="submit">Apply</button>
                    </form>
                  </details>
                </section>
              </>
            ) : null}
          </div>

          <AttentionList items={data.attention} />
        </div>
      </div>
      <div className="hq-side hq-side-right" role="img" aria-label="Timber slats" />
    </div>
  );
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
          <Link href="/news">Add an update</Link>
        </p>
      </div>
      {items.length === 0 ? <p className="hq-empty">{empty}</p> : null}
      <ol className="hq-updates">
        {items.map((item) => (
          <li key={item.id}>
            <Link href="/news">
              <strong>{item.title}</strong>
              <span>{item.published_on ? longDate(item.published_on) : "No date"}</span>
            </Link>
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
            <Link href={attentionHref(item)}>
              <span className="hq-check" aria-hidden />
              <span>
                <strong>{item.project_name}</strong>
                {item.label}
                {item.due_on ? <em>Due: {shortDue(item.due_on)}</em> : null}
              </span>
            </Link>
          </li>
        ))}
      </ul>
    </aside>
  );
}

function HouseMark() {
  return (
    <svg className="hq-house" viewBox="0 0 36 36" aria-hidden>
      <path d="M6 16.5 18 6l12 10.5V30H22V20h-8v10H6Z" fill="none" stroke="currentColor" strokeWidth="1.6" />
    </svg>
  );
}

function SearchMark() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden>
      <circle cx="11" cy="11" r="6" fill="none" stroke="currentColor" strokeWidth="1.6" />
      <path d="M16 16.5 20 20.5" fill="none" stroke="currentColor" strokeWidth="1.6" />
    </svg>
  );
}

function BellMark() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden>
      <path d="M6 16V11a6 6 0 1 1 12 0v5l1.5 2h-15Z" fill="none" stroke="currentColor" strokeWidth="1.6" />
      <path d="M10 19a2 2 0 0 0 4 0" fill="none" stroke="currentColor" strokeWidth="1.6" />
    </svg>
  );
}
