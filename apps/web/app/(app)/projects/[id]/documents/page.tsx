import { Suspense } from "react";
import { DocumentForms, DocumentLinkForm, DocumentMeta } from "../../../../../components/follow-up";
import { requireApi } from "../../../../../lib/api";
import { formatWhen } from "../../../../../lib/labels";
import type { Actions, Conditions, Programme, ProjectDocument } from "../../../../../lib/types";

export default function DocumentsPage({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  return (
    <Suspense fallback={<p>Loading documents.</p>}>
      <Documents params={params} searchParams={searchParams} />
    </Suspense>
  );
}

async function Documents({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  const { id } = await params;
  const query = await searchParams;
  const q = Array.isArray(query.q) ? query.q[0] : query.q;
  const search = q ? `?q=${encodeURIComponent(q)}` : "";
  const [documents, programme, conditions, actions] = await Promise.all([
    requireApi<ProjectDocument[]>(`/api/v1/projects/${id}/documents${search}`),
    requireApi<Programme>(`/api/v1/projects/${id}/programme`),
    requireApi<Conditions>(`/api/v1/projects/${id}/conditions`),
    requireApi<Actions>(`/api/v1/projects/${id}/actions`),
  ]);

  return (
    <div className="stack">
      <header>
        <h1 className="text-4xl">Documents</h1>
        <p className="text-[var(--muted)]">Search by file name. Category and revision stay with the file.</p>
      </header>
      <form className="panel flex flex-wrap items-end gap-3 p-4" method="get">
        <label className="field">
          Search
          <input name="q" defaultValue={q ?? ""} placeholder="File name" />
        </label>
        <button className="button secondary" type="submit">
          Search
        </button>
      </form>
      {programme.can_write ? (
        <section className="panel p-4">
          <DocumentForms projectId={id} />
        </section>
      ) : null}
      {documents.length === 0 ? <p className="text-[var(--muted)]">No documents match.</p> : null}
      {documents.map((document) => (
        <article key={document.id} className="panel stack p-4">
          <div>
            <a href={`/api/v1/documents/${document.id}`}>{document.filename}</a>
            <p className="text-sm text-[var(--muted)]">
              {document.category ?? "Uncategorised"}
              {document.revision ? ` · rev ${document.revision}` : ""} · {formatWhen(document.created_at)}
            </p>
            {document.links.length > 0 ? (
              <p className="text-sm">
                Linked to {document.links.map((link) => link.target_type).join(", ")}
              </p>
            ) : null}
          </div>
          {programme.can_write ? (
            <>
              <DocumentMeta
                projectId={id}
                documentId={document.id}
                category={document.category}
                revision={document.revision}
              />
              <DocumentLinkForm
                projectId={id}
                documentId={document.id}
                milestones={programme.milestones.map((item) => ({ id: item.id, name: item.name }))}
                conditions={conditions.conditions.map((item) => ({
                  id: item.id,
                  label: item.reference ? `${item.reference} ${item.title}` : item.title,
                }))}
                actions={actions.actions.map((item) => ({ id: item.id, description: item.description }))}
              />
            </>
          ) : null}
        </article>
      ))}
    </div>
  );
}
