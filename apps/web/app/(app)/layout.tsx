import { Suspense } from "react";
import { SignOutButton } from "../../components/actions";
import { WorkspaceNav } from "../../components/nav";
import { requireApi } from "../../lib/api";
import type { Me } from "../../lib/types";

export default function AppLayout({ children }: { children: React.ReactNode }) {
  return (
    <Suspense fallback={<p className="p-6">Loading the workspace.</p>}>
      <WorkspaceShell>{children}</WorkspaceShell>
    </Suspense>
  );
}

async function WorkspaceShell({ children }: { children: React.ReactNode }) {
  const me = await requireApi<Me>("/api/v1/me");
  if (!me.workspace) {
    return (
      <main className="mx-auto grid min-h-screen max-w-lg content-center gap-4 px-6">
        <h1 className="text-2xl font-semibold">No workspace yet</h1>
        <p>This account is signed in, but it is not a member of a workspace.</p>
        <SignOutButton />
      </main>
    );
  }

  return (
    <div className="shell">
      <a className="skip-link" href="#content">
        Skip to content
      </a>
      <nav className="nav" aria-label="Workspace">
        <div>
          <p className="text-xs uppercase tracking-wide text-teal-100/80">Design Manager Hub</p>
          <p className="font-semibold">{me.workspace?.name ?? "Workspace"}</p>
        </div>
        <WorkspaceNav />
        <div className="mt-auto grid gap-2 text-sm">
          <p>{me.user.name}</p>
          <SignOutButton />
        </div>
      </nav>
      <div id="content" className="main">
        {children}
      </div>
    </div>
  );
}
