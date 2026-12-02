"use client";

import { usePathname } from "next/navigation";
import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";

const HomeTabContext = createContext<{
  tab: string | null;
  select: (tab: string) => void;
  reset: () => void;
} | null>(null);

export function HomeTabProvider({ children }: { children: ReactNode }) {
  const [tab, setTab] = useState<string | null>(null);

  const select = useCallback((next: string) => {
    setTab(next);
    const params = new URLSearchParams(window.location.search);
    if (next === "projects") params.delete("tab");
    else params.set("tab", next);
    const query = params.toString();
    window.history.pushState(null, "", query ? `/?${query}` : "/");
  }, []);

  const reset = useCallback(() => setTab(null), []);

  useEffect(() => {
    const onPop = () => {
      const next = new URLSearchParams(window.location.search).get("tab") || "projects";
      setTab(next);
    };
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
  }, []);

  const value = useMemo(() => ({ tab, select, reset }), [tab, select, reset]);
  return <HomeTabContext.Provider value={value}>{children}</HomeTabContext.Provider>;
}

export function HomeTabPathReset() {
  const pathname = usePathname();
  const reset = useContext(HomeTabContext)?.reset;
  useEffect(() => {
    reset?.();
  }, [pathname, reset]);
  return null;
}

export function useHomeTabSelect() {
  return useContext(HomeTabContext)?.select;
}

export function useHomeTab(initial: string) {
  const selected = useContext(HomeTabContext)?.tab;
  return selected ?? initial;
}

export function HomePanels({
  initialTab,
  greeting,
  projects,
  construction,
  design,
  regulations,
  attention,
}: {
  initialTab: string;
  greeting: ReactNode;
  projects: ReactNode;
  construction: ReactNode;
  design: ReactNode;
  regulations: ReactNode;
  attention: ReactNode;
}) {
  const tab = useHomeTab(initialTab);
  return (
    <>
      {greeting}
      <div className="hq-body">
        <div className="hq-primary">
          <div hidden={tab !== "projects"}>{projects}</div>
          <div hidden={tab !== "construction"}>{construction}</div>
          <div hidden={tab !== "design"}>{design}</div>
          <div hidden={tab !== "regulations"}>{regulations}</div>
        </div>
        {attention}
      </div>
    </>
  );
}
