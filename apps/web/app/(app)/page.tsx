import Link from "next/link";
import { Suspense } from "react";
import { HomePanels } from "../../components/home-tab";
import { requireApi } from "../../lib/api";
import { constructionHeadlines, type PublicHeadline } from "../../lib/gov-news";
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

export default function Page({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  return (
    <Suspense fallback={<HomeSkeleton />}>
      <Home searchParams={searchParams} />
    </Suspense>
  );
}

function HomeSkeleton() {
  return (
    <>
      <div className="hq-hello">
        <h1>
          Welcome
          <span>back.</span>
        </h1>
      </div>
      <p className="hq-loading">Loading projects.</p>
    </>
  );
}

async function Home({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  const params = await searchParams;
  const tab = one(params.tab) || "projects";
  return (
    <HomePanels
      initialTab={tab}
      greeting={
        <Suspense
          fallback={
            <div className="hq-hello">
              <h1>
                Welcome
                <span>back.</span>
              </h1>
            </div>
          }
        >
          <Greeting />
        </Suspense>
      }
      projects={
        <Suspense fallback={<p className="hq-loading">Loading projects.</p>}>
          <Projects params={params} />
        </Suspense>
      }
      construction={
        <Suspense fallback={<p className="hq-loading">Loading construction news.</p>}>
          <ConstructionPanel />
        </Suspense>
      }
      design={
        <Suspense fallback={<p className="hq-loading">Loading design news.</p>}>
          <DesignPanel />
        </Suspense>
      }
      regulations={
        <Suspense fallback={<p className="hq-loading">Loading building regulations.</p>}>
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

async function Greeting() {
  const data = await requireApi<Portfolio>("/api/v1/portfolio");
  return (
    <div className="hq-hello">
      <h1>
        {greeting(data.timezone)}
        <span>Welcome back.</span>
      </h1>
    </div>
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
            {projects.map((project) => {
              const status = hqStatus(project);
              return (
                <li key={project.id}>
                  <Link href={`/projects/${project.id}`}>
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
  );
}

async function ConstructionPanel() {
  const [headlines, news] = await Promise.all([
    constructionHeadlines().catch(() => null),
    requireApi<ConstructionUpdates>("/api/v1/construction-updates"),
  ]);
  const saved = news.updates.filter((item) => item.channel !== "design");
  return (
    <section aria-labelledby="construction-heading">
      <div className="hq-projects-head">
        <h2 id="construction-heading" className="hq-kicker">
          Construction
        </h2>
        <p>
          <Link href="/news">Add an update</Link>
        </p>
      </div>
      <p className="hq-empty">Latest from GOV.UK on building safety and planning.</p>
      {headlines === null ? (
        <p className="hq-empty">Live GOV.UK news is unavailable right now.</p>
      ) : headlines.length === 0 ? (
        <p className="hq-empty">No GOV.UK headlines right now.</p>
      ) : (
        <ol className="hq-updates">
          {headlines.map((item) => (
            <li key={item.id}>
              <Headline item={item} />
            </li>
          ))}
        </ol>
      )}
      {saved.length > 0 ? (
        <UpdateList title="Saved in this workspace" empty="" items={saved} />
      ) : null}
    </section>
  );
}

function Headline({ item }: { item: PublicHeadline }) {
  return (
    <a href={item.href}>
      <strong>{item.title}</strong>
      <span>
        {item.source}
        {item.updated ? ` · ${longDate(item.updated)}` : ""}
      </span>
      {item.summary ? <p>{item.summary}</p> : null}
    </a>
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
            <Link href={`/building-regulations#part-${part.code}`}>
              <strong>{part.code === "7" ? "Regulation 7" : `Part ${part.code}`}</strong>
              <span>{part.title}</span>
            </Link>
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
