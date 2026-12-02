import { SignOutButton } from "../../components/actions";
import { WorkspaceFrame } from "../../components/frame";
import { HqHeader } from "../../components/hq-header";
import { requireApi } from "../../lib/api";
import type { Me, Portfolio } from "../../lib/types";

export default function AppLayout({ children }: { children: React.ReactNode }) {
  return <WorkspaceFrame header={<WorkspaceHeader />}>{children}</WorkspaceFrame>;
}

async function WorkspaceHeader() {
  const me = await requireApi<Me>("/api/v1/me");
  if (!me.workspace) {
    return (
      <>
        <HqHeader today={new Date().toISOString().slice(0, 10)} signedIn={false} />
        <div className="hq-hello">
          <h1>No workspace yet</h1>
        </div>
        <p>This account is signed in, but it is not a member of a workspace.</p>
        <SignOutButton />
      </>
    );
  }

  const portfolio = await requireApi<Portfolio>("/api/v1/portfolio");
  return (
    <HqHeader today={portfolio.today} lastOpened={portfolio.last_opened_on} attention={portfolio.attention.length > 0} />
  );
}
