"use client";

import type { ReactNode } from "react";
import { HqHeader } from "./hq-header";
import { HqNav } from "./hq-nav";

export function WorkspaceFrame({
  today,
  lastOpened,
  attention,
  children,
}: {
  today: string;
  lastOpened: string | null;
  attention: boolean;
  children: ReactNode;
}) {
  return (
    <div className="hq-app">
      <a className="skip-link" href="#content">
        Skip to content
      </a>
      <div className="hq-centre">
        <HqHeader today={today} lastOpened={lastOpened} attention={attention} />
        <HqNav />
        <div id="content">{children}</div>
      </div>
    </div>
  );
}
