"use client";

import Link from "next/link";
import { usePathname, useSearchParams } from "next/navigation";
import { useHomeTab, useHomeTabSelect } from "./home-tab";

const homeTabs = [
  ["projects", "My projects"],
  ["construction", "Construction"],
  ["design", "Design news"],
  ["regulations", "Building regulations"],
] as const;

export function HqNav() {
  const path = usePathname();
  const params = useSearchParams();
  const tab = useHomeTab(params.get("tab") || "projects");
  const select = useHomeTabSelect();
  const profile = path.startsWith("/settings");

  const items = profile
    ? [
        { href: "/actions", label: "Actions", current: path === "/actions" },
        { href: "/settings", label: "Settings", current: true },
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
        { href: "/settings", label: "Settings", current: false },
      ];

  return (
    <nav className="hq-tabs" aria-label={profile ? "Account" : "Workspace"}>
      {items.map((item) => {
        const homeTab = item.href === "/" ? "projects" : item.href.startsWith("/?tab=") ? item.href.slice(6) : null;
        return (
          <Link
            key={item.label}
            href={item.href}
            aria-current={item.current ? "page" : undefined}
            prefetch={homeTab && path === "/" ? false : undefined}
            onClick={(event) => {
              if (!homeTab || path !== "/" || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
              event.preventDefault();
              select?.(homeTab);
            }}
          >
            {item.label}
          </Link>
        );
      })}
    </nav>
  );
}
