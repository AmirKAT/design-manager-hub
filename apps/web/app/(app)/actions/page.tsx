import { Suspense } from "react";
import { ActionCard } from "../../../components/follow-up";
import { requireApi } from "../../../lib/api";
import type { Actions } from "../../../lib/types";

export default function ActionsPage() {
  return (
    <Suspense fallback={<p>Loading actions.</p>}>
      <ChaseList />
    </Suspense>
  );
}

async function ChaseList() {
  const data = await requireApi<Actions>("/api/v1/actions");
  const open = data.actions.filter((item) => !["done", "cancelled"].includes(item.status));

  return (
    <div className="stack">
      <header>
        <h1 className="text-4xl">Actions</h1>
        <p className="text-[var(--muted)]">
          {open.length} open across the projects you can see. Today is {data.today}.
        </p>
      </header>
      {open.length === 0 ? <p className="panel p-4 text-[var(--muted)]">Nothing to chase.</p> : null}
      {open.map((action) => (
        <ActionCard key={action.id} action={action} canWrite={action.can_write} />
      ))}
    </div>
  );
}
