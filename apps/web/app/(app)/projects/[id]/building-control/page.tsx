import { Suspense } from "react";
import { Tracker } from "../../../../../components/tracker";

export default function BuildingControlPage({ params }: { params: Promise<{ id: string }> }) {
  return (
    <Suspense fallback={<p>Loading building control.</p>}>
      <BuildingControl params={params} />
    </Suspense>
  );
}

async function BuildingControl({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  return <Tracker projectId={id} kind="building_control" title="Building Control" />;
}
