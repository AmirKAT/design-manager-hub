"use client";

import type { ReactNode } from "react";
import { usePathname } from "next/navigation";
import { SignOutButton } from "./actions";
import { WorkspaceNav } from "./nav";

export function WorkspaceFrame({
  name,
  workspaceName,
  children,
}: {
  name: string;
  workspaceName: string;
  children: ReactNode;
}) {
  const path = usePathname();
  if (path === "/") {
    return (
      <div className="hq-app">
        <a className="skip-link" href="#content">
          Skip to content
        </a>
        <div id="content">{children}</div>
      </div>
    );
  }

  return (
    <div className="shell">
      <a className="skip-link" href="#content">
        Skip to content
      </a>
      <nav className="nav" aria-label="Workspace">
        <div>
          <p className="wordmark">
            Design Manager
            <br />
            Hub
          </p>
          <p className="mt-3 text-sm text-[#cfc6ba]">{workspaceName}</p>
        </div>
        <WorkspaceNav />
        <div className="mt-auto grid gap-3 text-sm">
          <p className="px-1 text-[#cfc6ba]">{name}</p>
          <SignOutButton />
        </div>
      </nav>
      <div id="content" className="main">
        {children}
      </div>
    </div>
  );
}
