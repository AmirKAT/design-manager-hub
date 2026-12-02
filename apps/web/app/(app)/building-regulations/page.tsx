import { Suspense } from "react";
import { PartNote } from "../../../components/reference";
import { requireApi } from "../../../lib/api";
import { formatWhen } from "../../../lib/labels";
import type { BuildingRegs } from "../../../lib/types";

export default function BuildingRegulationsPage() {
  return (
    <Suspense fallback={<p>Loading building regulations.</p>}>
      <Regulations />
    </Suspense>
  );
}

async function Regulations() {
  const data = await requireApi<BuildingRegs>("/api/v1/building-regulations");
  return (
    <div className="stack">
      <header>
        <h1 className="text-4xl">Building regulations</h1>
        <p className="text-sm text-[var(--muted)]">
          An overview of the Approved Documents for England. Notes saved here belong to this workspace.
        </p>
      </header>
      <ol className="stack">
        {data.parts.map((part) => (
          <li key={part.code} className="panel p-4" id={`part-${part.code}`}>
            <h2 className="text-2xl">
              {part.code === "7" ? "Regulation 7" : `Part ${part.code}`} · {part.title}
            </h2>
            <p className="mt-2">{part.summary}</p>
            {part.note ? <p className="mt-3 whitespace-pre-wrap">{part.note}</p> : null}
            {part.note_updated_at ? (
              <p className="text-sm text-[var(--muted)]">Note updated {formatWhen(part.note_updated_at)}</p>
            ) : null}
            {data.can_write ? <PartNote code={part.code} note={part.note} /> : null}
          </li>
        ))}
      </ol>
    </div>
  );
}
