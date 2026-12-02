import { Suspense, type ReactNode } from "react";
import { HomeTabPathReset, HomeTabProvider } from "./home-tab";
import { HqHeader } from "./hq-header";
import { HqNav } from "./hq-nav";

export function WorkspaceFrame({ header, children }: { header: ReactNode; children: ReactNode }) {
  return (
    <HomeTabProvider>
      <div className="hq-app">
        <a className="skip-link" href="#content">
          Skip to content
        </a>
        <div className="hq-centre">
          <Suspense fallback={<HqHeader today="" signedIn />}>{header}</Suspense>
          <Suspense fallback={<nav className="hq-tabs" aria-label="Workspace" />}>
            <HomeTabPathReset />
            <HqNav />
          </Suspense>
          <div id="content">{children}</div>
        </div>
      </div>
    </HomeTabProvider>
  );
}
