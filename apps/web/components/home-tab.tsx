"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { createContext, useCallback, useContext, useEffect, useMemo, useState, type AnchorHTMLAttributes, type MouseEvent, type ReactNode } from "react";
import { flushSync } from "react-dom";

export type PendingNav = { href: string; label: string; projectId?: string };

const HomeTabContext = createContext<{
  tab: string | null;
  select: (tab: string) => void;
  reset: () => void;
  pending: PendingNav | null;
  begin: (href: string, label: string) => void;
  clearPending: () => void;
  greeting: string | null;
  rememberGreeting: (text: string) => void;
} | null>(null);

function projectIdFrom(href: string): string | undefined {
  const id = href.split("?")[0]?.match(/^\/projects\/([^/]+)/)?.[1];
  return id && id !== "new" ? id : undefined;
}

export function HomeTabProvider({ children }: { children: ReactNode }) {
  const router = useRouter();
  const [tab, setTab] = useState<string | null>(null);
  const [pending, setPending] = useState<PendingNav | null>(null);
  const [greeting, setGreeting] = useState<string | null>(null);

  const select = useCallback((next: string) => {
    setTab(next);
    const params = new URLSearchParams(window.location.search);
    if (next === "projects") params.delete("tab");
    else params.set("tab", next);
    const query = params.toString();
    window.history.pushState(null, "", query ? `/?${query}` : "/");
  }, []);

  const reset = useCallback(() => setTab(null), []);
  const clearPending = useCallback(() => setPending(null), []);
  const rememberGreeting = useCallback((text: string) => {
    setGreeting((current) => (current === text ? current : text));
  }, []);

  const begin = useCallback(
    (href: string, label: string) => {
      const path = href.split("?")[0] || "/";
      const tabParam = path === "/" ? new URL(href, "http://localhost").searchParams.get("tab") : null;
      flushSync(() => {
        if (path === "/") setTab(tabParam || "projects");
        setPending({ href, label, projectId: projectIdFrom(href) });
      });
      router.push(href);
    },
    [router],
  );

  useEffect(() => {
    const onPop = () => {
      const next = new URLSearchParams(window.location.search).get("tab") || "projects";
      setTab(next);
      setPending(null);
    };
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
  }, []);

  const value = useMemo(
    () => ({ tab, select, reset, pending, begin, clearPending, greeting, rememberGreeting }),
    [tab, select, reset, pending, begin, clearPending, greeting, rememberGreeting],
  );
  return <HomeTabContext.Provider value={value}>{children}</HomeTabContext.Provider>;
}

export function RememberGreeting({
  text,
  timezone,
  visible = false,
}: {
  text: string;
  timezone: string;
  visible?: boolean;
}) {
  const remember = useContext(HomeTabContext)?.rememberGreeting;
  useEffect(() => {
    remember?.(text);
    document.cookie = `dmh_tz=${encodeURIComponent(timezone)}; Path=/; Max-Age=1209600; SameSite=Lax`;
  }, [text, timezone, remember]);
  if (!visible) return null;
  return (
    <div className="hq-hello">
      <h1 className="hq-greet">{text}</h1>
    </div>
  );
}

export function useGreeting() {
  return useContext(HomeTabContext)?.greeting ?? null;
}

export function usePendingNav() {
  return useContext(HomeTabContext)?.pending ?? null;
}

export function useClearPending() {
  return useContext(HomeTabContext)?.clearPending;
}

export function useBeginNavigation() {
  return useContext(HomeTabContext)?.begin;
}

export function InstantLink({
  href,
  label,
  className,
  children,
  ...rest
}: {
  href: string;
  label: string;
  className?: string;
  children: ReactNode;
} & Omit<AnchorHTMLAttributes<HTMLAnchorElement>, "href" | "onClick" | "children">) {
  const begin = useBeginNavigation();
  return (
    <Link
      href={href}
      className={className}
      onClick={(event: MouseEvent<HTMLAnchorElement>) => {
        if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return;
        event.preventDefault();
        begin?.(href, label);
      }}
      {...rest}
    >
      {children}
    </Link>
  );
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
