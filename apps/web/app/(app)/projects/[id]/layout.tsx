import { Suspense } from "react";
import { ProjectNav } from "../../../../components/nav";

export default function ProjectLayout({ children }: { children: React.ReactNode }) {
  return (
    <div>
      <Suspense fallback={<nav className="subnav" aria-label="Project" />}>
        <ProjectNav />
      </Suspense>
      {children}
    </div>
  );
}
