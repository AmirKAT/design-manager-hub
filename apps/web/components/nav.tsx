"use client";

import Link from "next/link";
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
    <nav className="subnav" aria-label="Project">
      {links.map(([suffix, label]) => {
        const href = `/projects/${id}${suffix}`;
        const current = suffix === "" ? path === href : path.startsWith(href);
        return (
          <Link
            key={label}
            href={href}
            aria-current={current ? "page" : undefined}
            onClick={(event) => {
              if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) return;
              event.preventDefault();
              begin?.(href, label);
            }}
          >
            {label}
          </Link>
        );
      })}
    </nav>
  );
}

export function ProjectNav() {
  const path = usePathname();
  const id = path.split("/")[2];
  if (!id || id === "new") return null;
  return <ProjectSubnav id={id} path={path} />;
}
