"use client";

import { useEffect, useRef, type ReactNode } from "react";
import { useClearPending, useGreeting, usePendingNav, type PendingNav } from "./home-tab";
import { ProjectSubnav } from "./nav";

export function InstantContent({ children }: { children: ReactNode }) {
  const pending = usePendingNav();
  const clear = useClearPending();
  const incoming = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!pending) return;
    const root = incoming.current;
    if (!root) return;
    const ready = () => headingReady(root, pending);
    if (ready()) {
      clear?.();
      return;
    }
    const observer = new MutationObserver(() => {
      if (!ready()) return;
      observer.disconnect();
      clear?.();
    });
    observer.observe(root, { childList: true, subtree: true, characterData: true });
    return () => observer.disconnect();
  }, [pending, clear]);

  return (
    <div id="content">
      {pending ? <PendingScreen pending={pending} /> : null}
      <div ref={incoming} hidden={pending ? true : undefined}>
        {children}
      </div>
    </div>
  );
}

function headingReady(root: HTMLElement, pending: PendingNav): boolean {
  const heading = root.querySelector("h1");
  if (!heading) return false;
  const text = heading.textContent?.replace(/\s+/g, " ").trim() ?? "";
  const path = pending.href.split("?")[0] || "/";
  if (pending.projectId || path !== "/") return text === pending.label;
  return text.startsWith("Good ");
}

function PendingScreen({ pending }: { pending: PendingNav }) {
  const greeting = useGreeting();
  const path = pending.href.split("?")[0] || "/";

  if (pending.projectId) {
    return (
      <div>
        <ProjectSubnav id={pending.projectId} path={path} />
        <h1 className="text-4xl">{pending.label}</h1>
      </div>
    );
  }

  if (path === "/") {
    const tab = new URL(pending.href, "http://localhost").searchParams.get("tab") || "projects";
    return (
      <>
        {greeting ? (
          <div className="hq-hello">
            <h1 className="hq-greet">{greeting}</h1>
          </div>
        ) : null}
        <DestinationTab tab={tab} />
      </>
    );
  }

  return (
    <div className="stack max-w-3xl">
      <h1 className="text-4xl">{pending.label}</h1>
    </div>
  );
}

function DestinationTab({ tab }: { tab: string }) {
  if (tab === "construction") {
    return (
      <section aria-label="Construction">
        <div className="hq-projects-head">
          <h2 className="hq-kicker">Construction</h2>
        </div>
        <p className="hq-empty">Latest from GOV.UK on building safety and planning.</p>
        <p className="hq-loading">Loading construction news.</p>
      </section>
    );
  }
  if (tab === "design") {
    return (
      <section aria-label="Design news">
        <h2 className="hq-kicker">Design news</h2>
        <p className="hq-loading">Loading design news.</p>
      </section>
    );
  }
  if (tab === "regulations") {
    return (
      <section aria-label="Building regulations">
        <h2 className="hq-kicker">Building regulations</h2>
        <p className="hq-loading">Loading building regulations.</p>
      </section>
    );
  }
  return (
    <>
      <section className="hq-overview" aria-label="Overview">
        <h2>Overview</h2>
      </section>
      <section className="hq-projects" aria-label="Projects">
        <div className="hq-projects-head">
          <h2>Projects</h2>
        </div>
        <p className="hq-loading">Loading projects.</p>
      </section>
    </>
  );
}
