import { Suspense, type ReactNode } from "react";
import { HomeTabProvider } from "./home-tab";
import { HqHeader } from "./hq-header";
import { HqNav, HqNavFallback } from "./hq-nav";
import { InstantContent } from "./pending-screen";

export function WorkspaceFrame({ header, children }: { header: ReactNode; children: ReactNode }) {
  return (
    <HomeTabProvider>
      <div className="hq-app">
        {/* a11y seed: skip target id does not match href */}
        <a className="skip-link" href="#main-content">
          Skip to content
        </a>
        <div className="hq-centre">
          <Suspense fallback={<HqHeader today="" signedIn />}>{header}</Suspense>
          <Suspense fallback={<HqNavFallback />}>
            <HqNav />
          </Suspense>
          <InstantContent>{children}</InstantContent>
        </div>
      </div>
    </HomeTabProvider>
  );
}
