import { Suspense } from "react";
import { SignOutButton } from "../../components/actions";
import { WorkspaceFrame } from "../../components/frame";
import { HqHeader } from "../../components/hq-header";
import { requireApi } from "../../lib/api";
import type { Me, Portfolio } from "../../lib/types";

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
    const today = new Date().toISOString().slice(0, 10);
    return (
      <main className="hq-app">
        <div className="hq-centre">
          <HqHeader today={today} signedIn={false} />
          <div className="hq-hello">
            <h1>No workspace yet</h1>
          </div>
          <p>This account is signed in, but it is not a member of a workspace.</p>
          <SignOutButton />
        </div>
      </main>
    );
  }

  const portfolio = await requireApi<Portfolio>("/api/v1/portfolio");

  return (
    <WorkspaceFrame
      today={portfolio.today}
      lastOpened={portfolio.last_opened_on}
      attention={portfolio.attention.length > 0}
    >
      {children}
    </WorkspaceFrame>
  );
}
