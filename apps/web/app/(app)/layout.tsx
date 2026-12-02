import { connection } from "next/server";
import { SignOutButton } from "../../components/sign-out-button";
import { WorkspaceFrame } from "../../components/frame";
import { RememberGreeting } from "../../components/home-tab";
import { HqHeader } from "../../components/hq-header";
import { requireApi } from "../../lib/api";
import { timeOfDayGreeting } from "../../lib/greeting";
import type { Me, Portfolio } from "../../lib/types";

export default function AppLayout({ children }: { children: React.ReactNode }) {
  return <WorkspaceFrame header={<WorkspaceHeader />}>{children}</WorkspaceFrame>;
}

async function WorkspaceHeader() {
  await connection();
  const now = new Date();
  const mePromise = requireApi<Me>("/api/v1/me");
  const portfolioPromise = requireApi<Portfolio>("/api/v1/portfolio");
  const me = await mePromise;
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

  const portfolio = await portfolioPromise;
  return (
    <>
      <RememberGreeting text={timeOfDayGreeting(portfolio.timezone, now)} timezone={portfolio.timezone} />
      <HqHeader today={portfolio.today} lastOpened={portfolio.last_opened_on} attention={portfolio.attention.length > 0} />
    </>
  );
}
