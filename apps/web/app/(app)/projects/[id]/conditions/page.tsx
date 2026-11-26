import { Suspense } from "react";
import { ConditionForm, ConditionUpdate, EvidenceForm, SubmissionForm } from "../../../../../components/actions";
import { requireApi } from "../../../../../lib/api";
import { conditionStatus, formatDate, formatWhen, tone, triggerLabel } from "../../../../../lib/labels";
import type { Conditions } from "../../../../../lib/types";

export default function ConditionsPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<p>Loading conditions.</p>}>
      <Conditions params={params} />
    </Suspense>
  );
}

async function Conditions({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const data = await requireApi<Conditions>(`/api/v1/projects/${id}/conditions`);
  const conditions = data.conditions;
  const outstanding = conditions.filter((item) => !["discharged", "not_applicable"].includes(item.status));

  return (
    <div className="stack">
      <header>
        <h1 className="text-3xl font-semibold">Conditions</h1>
        <p className="text-[var(--muted)]">
          {conditions.length} total · {outstanding.length} outstanding. Overdue items are calculated on the portfolio in the workspace timezone.
        </p>
      </header>
      {conditions.length === 0 ? <p className="panel p-4 text-[var(--muted)]">No conditions yet.</p> : null}
      {conditions.map((condition) => (
        <article key={condition.id} className="panel grid gap-4 p-4 lg:grid-cols-[minmax(0,2fr)_minmax(16rem,1fr)]">
          <div>
            <h2 className="text-xl font-semibold">
              {condition.reference ? `${condition.reference} · ` : ""}
              {condition.title}
            </h2>
            <p className="mt-1">
              <span className={`badge ${tone(condition.status)}`}>{conditionStatus[condition.status]}</span>
            </p>
            {condition.body ? <p className="mt-3 whitespace-pre-wrap">{condition.body}</p> : null}
            <dl className="mt-3 grid gap-1 text-sm">
              <div>Owner: {condition.owner_label ?? "—"}</div>
              <div>Category: {condition.category ?? "—"}</div>
              <div>Due: {formatDate(condition.due_on)}</div>
              <div>Trigger: {condition.trigger_kind ? triggerLabel[condition.trigger_kind] ?? condition.trigger_kind : "—"}</div>
            </dl>
            {condition.notes ? <p className="mt-2 text-sm">{condition.notes}</p> : null}
            <h3 className="mt-4 text-sm font-semibold">Submissions</h3>
            {condition.submissions.length === 0 ? <p className="text-sm text-[var(--muted)]">None recorded.</p> : null}
            <ul className="text-sm">
              {condition.submissions.map((submission) => (
                <li key={submission.id}>
                  {formatDate(submission.submitted_on)} · {submission.outcome}
                  {submission.note ? ` · ${submission.note}` : ""} · {formatWhen(submission.created_at)}
                </li>
              ))}
            </ul>
            <h3 className="mt-4 text-sm font-semibold">Evidence</h3>
            {condition.evidence.length === 0 ? <p className="text-sm text-[var(--muted)]">No files.</p> : null}
            <ul>
              {condition.evidence.map((documentId) => (
                <li key={documentId}>
                  <a href={`/api/v1/documents/${documentId}`}>Download</a>
                </li>
              ))}
            </ul>
          </div>
          {data.can_write ? (
            <div className="stack">
              <ConditionUpdate projectId={id} condition={condition} />
              <SubmissionForm projectId={id} conditionId={condition.id} />
              <EvidenceForm projectId={id} conditionId={condition.id} />
            </div>
          ) : null}
        </article>
      ))}
      {data.can_write ? (
        <section className="panel p-4">
          <h2 className="mb-3 font-semibold">Add a condition</h2>
          <ConditionForm projectId={id} />
        </section>
      ) : null}
    </div>
  );
}
