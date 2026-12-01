import { Suspense } from "react";
import { SignOutButton } from "../../components/actions";
import { WorkspaceFrame } from "../../components/frame";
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
        <h1 className="text-4xl">No workspace yet</h1>
        <p>This account is signed in, but it is not a member of a workspace.</p>
        <SignOutButton />
      </main>
    );
  }

  return (
    <WorkspaceFrame name={me.user.name} workspaceName={me.workspace.name}>
      {children}
    </WorkspaceFrame>
  );
}
