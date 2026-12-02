import { Suspense } from "react";
import { UpdateForm } from "../../../components/reference";
import { requireApi } from "../../../lib/api";
import { formatDate } from "../../../lib/labels";
import type { ConstructionUpdates } from "../../../lib/types";

export default function NewsPage() {
  return (
    <Suspense fallback={<p>Loading construction news.</p>}>
      <News />
    </Suspense>
  );
}

async function News() {
  const data = await requireApi<ConstructionUpdates>("/api/v1/construction-updates");
  return (
    <div className="stack">
      <header>
        <h1 className="text-4xl">Construction news</h1>
        <p className="text-sm text-[var(--muted)]">
          Pages for new UK construction laws and regulations. These are kept for the workspace, separate from any project.
        </p>
      </header>
      {data.can_write ? (
        <section className="panel p-4">
          <UpdateForm />
        </section>
      ) : null}
      {data.updates.length === 0 ? <p className="text-[var(--muted)]">No updates yet.</p> : null}
      <ol className="stack">
        {data.updates.map((update) => (
          <li key={update.id} className="panel p-4">
            <h2 className="text-2xl">{update.title}</h2>
            <p className="text-sm text-[var(--muted)]">{update.published_on ? formatDate(update.published_on) : "No date"}</p>
            <p className="mt-3 whitespace-pre-wrap">{update.body}</p>
            {update.source_url ? (
              <p className="mt-3">
                <a href={update.source_url}>Source</a>
              </p>
            ) : null}
          </li>
        ))}
      </ol>
    </div>
  );
}
