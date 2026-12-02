"use client";

import { Suspense, type ReactNode } from "react";
import { HomeTabPathReset, usePendingNav, type PendingNav } from "./home-tab";
import { ProjectSubnav } from "./nav";

export function InstantContent({ children }: { children: ReactNode }) {
  const pending = usePendingNav();
  return (
    <div id="content">
      <Suspense fallback={null}>
        <HomeTabPathReset />
      </Suspense>
      {pending ? <PendingScreen pending={pending} /> : children}
    </div>
  );
}

function PendingScreen({ pending }: { pending: PendingNav }) {
  if (pending.projectId) {
    return (
      <div>
        <ProjectSubnav id={pending.projectId} path={pending.href.split("?")[0] || pending.href} />
        <p className="hq-loading">Opening the project.</p>
      </div>
    );
  }

  if ((pending.href.split("?")[0] || "/") === "/") {
    return (
      <div className="hq-hello">
        <h1>
          Welcome
          <span>back.</span>
        </h1>
      </div>
    );
  }

  return (
    <div className="stack max-w-3xl">
      <h1 className="text-4xl">{pending.label}</h1>
      <p className="hq-loading">Opening.</p>
    </div>
  );
}
