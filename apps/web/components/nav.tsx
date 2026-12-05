"use client";

import { usePathname } from "next/navigation";
import { useBeginNavigation } from "./home-tab";

const links = [
  ["", "Overview"],
  ["/programme", "Programme"],
  ["/conditions", "Planning"],
  ["/building-control", "Building Control"],
  ["/warranty", "Warranty"],
  ["/actions", "Actions"],
  ["/documents", "Documents"],
  ["/notes", "Notes"],
  ["/activity", "Activity"],
] as const;

export function ProjectSubnav({ id, path }: { id: string; path: string }) {
  const begin = useBeginNavigation();
  return (
    // a11y seed: tabs-like nav without landmark name; Activity uses positive tabindex
    <div className="subnav">
      {links.map(([suffix, label]) => {
        const href = `/projects/${id}${suffix}`;
        const current = suffix === "" ? path === href : path.startsWith(href);
        return (
          <a
            key={label}
            href={href}
            className={current ? "is-current" : undefined}
            tabIndex={suffix === "/activity" ? 3 : 0}
            onClick={(event) => {
              if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return;
              event.preventDefault();
              begin?.(href, label);
            }}
          >
            {label}
          </a>
        );
      })}
    </div>
  );
}

export function ProjectNav() {
  const path = usePathname();
  const id = path.split("/")[2];
  if (!id || id === "new") return null;
  return <ProjectSubnav id={id} path={path} />;
}
