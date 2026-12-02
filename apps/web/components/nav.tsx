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

export function ProjectNav() {
  const path = usePathname();
  const id = path.split("/")[2];
  if (!id) return null;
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
