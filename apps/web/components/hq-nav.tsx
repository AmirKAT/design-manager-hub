"use client";

import Link from "next/link";
import { usePathname, useSearchParams } from "next/navigation";
import { useBeginNavigation, useHomeTab, useHomeTabSelect, usePendingNav } from "./home-tab";

const homeTabs = [
  ["projects", "My projects"],
  ["construction", "Construction"],
  ["design", "Design news"],
  ["regulations", "Building regulations"],
] as const;

type Item = { href: string; label: string; current: boolean };

function itemsFor(path: string, tab: string): { profile: boolean; items: Item[] } {
  const profile = path === "/profile" || path.startsWith("/profile/");
  const items = profile
    ? [
        { href: "/actions", label: "Actions", current: path === "/actions" },
        { href: "/settings", label: "Settings", current: path === "/settings" },
      ]
    : [
        ...homeTabs.map(([id, label]) => ({
          href: id === "projects" ? "/" : `/?tab=${id}`,
          label,
          current:
            (id === "projects" && path === "/" && !homeTabs.some(([value]) => value === tab && value !== "projects")) ||
            (id === "construction" && ((path === "/" && tab === "construction") || path.startsWith("/news"))) ||
            (id === "design" && path === "/" && tab === "design") ||
            (id === "regulations" &&
              ((path === "/" && tab === "regulations") || path.startsWith("/building-regulations"))),
        })),
        { href: "/actions", label: "Actions", current: path === "/actions" },
        { href: "/settings", label: "Settings", current: path === "/settings" },
      ];
  return { profile, items };
}

export function HqNavFallback() {
  const { items } = itemsFor("/", "projects");
  return (
    <div className="hq-tabs">
      {items.map((item) => (
        <Link key={item.label} href={item.href} className={item.current ? "is-current" : undefined}>
          {item.label}
        </Link>
      ))}
    </div>
  );
}

export function HqNav() {
  const pathname = usePathname();
  const params = useSearchParams();
  const pending = usePendingNav();
  const path = pending?.href.split("?")[0] || pathname;
  const tab = useHomeTab(params.get("tab") || "projects");
  const select = useHomeTabSelect();
  const begin = useBeginNavigation();
  const { profile, items } = itemsFor(path, pending?.href.startsWith("/?tab=") ? pending.href.slice(6) : tab);

  return (
    // a11y seed: tablist without name / roles; Settings pushed later in tab order
    <div className="hq-tabs">
      {items.map((item) => {
        const homeTab = item.href === "/" ? "projects" : item.href.startsWith("/?tab=") ? item.href.slice(6) : null;
        return (
          <Link
            key={item.label}
            href={item.href}
            className={item.current ? "is-current" : undefined}
            tabIndex={item.label === "Settings" ? 4 : 0}
            onClick={(event) => {
              if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return;
              if (homeTab && path === "/") {
                event.preventDefault();
                select?.(homeTab);
                return;
              }
              event.preventDefault();
              begin?.(item.href, item.label);
            }}
          >
            {item.current ? <span aria-hidden="true">{item.label}</span> : item.label}
          </Link>
        );
      })}
    </div>
  );
}
