import { Suspense } from "react";
import { Tracker } from "../../../../../components/tracker";

export default function ConditionsPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<p>Loading planning conditions.</p>}>
      <Planning params={params} />
    </Suspense>
  );
}

async function Planning({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  return <Tracker projectId={id} kind="planning" title="Planning Conditions" />;
}
