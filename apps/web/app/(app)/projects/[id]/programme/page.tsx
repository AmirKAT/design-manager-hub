import { Suspense } from "react";
import { ImportForm, MilestoneForm, ProgrammeUpload } from "../../../../../components/actions";
import { requireApi } from "../../../../../lib/api";
import { formatDate, formatWhen, milestoneStatus, tone } from "../../../../../lib/labels";
import type { Programme } from "../../../../../lib/types";

export default function ProgrammePage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<p>Loading the programme.</p>}>
      <Programme params={params} />
    </Suspense>
  );
}

async function Programme({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const data = await requireApi<Programme>(`/api/v1/projects/${id}/programme`);

  return (
    <div className="stack">
      <header>
        <h1 className="text-3xl font-semibold">Programme</h1>
        <p className="text-[var(--muted)]">
          Uploading a file stores a version. It does not change milestones. Late uses the forecast finish, or the baseline when there is no forecast.
        </p>
      </header>
      <section className="panel p-4">
        <h2 className="font-semibold">Versions</h2>
        {data.versions.length === 0 ? <p className="mt-2 text-[var(--muted)]">No programme file yet.</p> : null}
        <ul className="mt-3 grid gap-2">
          {data.versions.map((version) => (
            <li key={version.id} className="flex flex-wrap items-center justify-between gap-2">
              <span>
                {version.label} {version.is_current ? <span className="badge good">Current</span> : null}
                <span className="block text-sm text-[var(--muted)]">
                  {version.filename} · {formatWhen(version.created_at)}
                </span>
              </span>
              <a href={`/api/v1/documents/${version.document_id}${version.content_type === "application/pdf" ? "?disposition=inline" : ""}`}>
                Open
              </a>
            </li>
          ))}
        </ul>
        {data.can_write ? (
          <div className="mt-4">
            <ProgrammeUpload projectId={id} />
          </div>
        ) : (
          <p className="mt-3 text-sm text-[var(--muted)]">You can view this programme. An editor can upload a new version.</p>
        )}
      </section>
      <section className="stack">
        <h2 className="font-semibold">Milestones</h2>
        {data.milestones.length === 0 ? <p className="panel p-4 text-[var(--muted)]">No milestones yet.</p> : null}
        {data.milestones.map((item) => (
          <article key={item.id} className="panel p-4">
            <h3 className="text-lg font-semibold">{item.name}</h3>
            <p className="mt-1">
              <span className={`badge ${tone(item.status)}`}>{milestoneStatus[item.status]}</span>
            </p>
            <dl className="mt-3 grid gap-1 text-sm sm:grid-cols-4">
              <div>Baseline: {formatDate(item.baseline_finish)}</div>
              <div>Forecast: {formatDate(item.forecast_finish)}</div>
              <div>Actual: {formatDate(item.actual_finish)}</div>
              <div>Owner: {item.owner_label ?? "—"}</div>
            </dl>
            {item.notes ? <p className="mt-2 text-sm">{item.notes}</p> : null}
            {data.can_write ? (
              <details className="mt-3">
                <summary>Edit milestone</summary>
                <div className="mt-3">
                  <MilestoneForm projectId={id} milestone={item} />
                </div>
              </details>
            ) : null}
          </article>
        ))}
      </section>
      {data.can_write ? (
        <>
          <section className="panel p-4">
            <h2 className="mb-3 font-semibold">Add a milestone</h2>
            <MilestoneForm projectId={id} />
          </section>
          <section className="panel p-4">
            <h2 className="mb-3 font-semibold">Import CSV</h2>
            <p className="mb-3 text-sm text-[var(--muted)]">
              Columns: name, baseline_finish, forecast_finish, actual_finish, status, owner, notes. Dates are YYYY-MM-DD. A preview with any error imports nothing.
            </p>
            <ImportForm projectId={id} />
          </section>
        </>
      ) : null}
    </div>
  );
}
