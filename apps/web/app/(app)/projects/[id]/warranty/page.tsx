import { Suspense } from "react";
import { Tracker } from "../../../../../components/tracker";

export default function WarrantyPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<p>Loading warranty.</p>}>
      <Warranty params={params} />
    </Suspense>
  );
}

async function Warranty({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  return <Tracker projectId={id} kind="warranty" title="Warranty / NHBC" />;
}
