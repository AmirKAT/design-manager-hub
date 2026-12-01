"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";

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

export function ProjectNav({ id }: { id: string }) {
  const path = usePathname();
  return (
    <nav className="subnav" aria-label="Project">
      {links.map(([suffix, label]) => {
        const href = `/projects/${id}${suffix}`;
        const current = suffix === "" ? path === href : path.startsWith(href);
        return (
          <Link key={label} href={href} aria-current={current ? "page" : undefined}>
            {label}
          </Link>
        );
      })}
    </nav>
  );
}

export function WorkspaceNav() {
  const path = usePathname();
  return (
    <ul className="grid gap-2 text-sm">
      <li>
        <Link href="/" aria-current={path === "/" ? "page" : undefined}>
          Home
        </Link>
      </li>
      <li>
        <Link href="/news" aria-current={path.startsWith("/news") ? "page" : undefined}>
          Construction news
        </Link>
      </li>
      <li>
        <Link href="/building-regulations" aria-current={path.startsWith("/building-regulations") ? "page" : undefined}>
          Building regulations
        </Link>
      </li>
      <li>
        <Link href="/actions" aria-current={path === "/actions" ? "page" : undefined}>
          Actions
        </Link>
      </li>
      <li>
        <Link href="/settings" aria-current={path.startsWith("/settings") ? "page" : undefined}>
          Settings
        </Link>
      </li>
    </ul>
  );
}
