import { cacheLife } from "next/cache";

export type PublicHeadline = {
  id: string;
  title: string;
  href: string;
  updated: string;
  summary: string;
  source: string;
};

const feeds = [
  {
    source: "Building Safety Regulator",
    url: "https://www.gov.uk/search/news-and-communications.atom?organisations[]=building-safety-regulator&order=updated-newest",
  },
  {
    source: "Planning Inspectorate",
    url: "https://www.gov.uk/search/news-and-communications.atom?organisations[]=planning-inspectorate&order=updated-newest",
  },
] as const;

export async function constructionHeadlines(): Promise<PublicHeadline[]> {
  "use cache";
  cacheLife("hours");

  const settled = await Promise.allSettled(feeds.map((feed) => readFeed(feed.source, feed.url)));
  const items = settled.flatMap((result) => (result.status === "fulfilled" ? result.value : []));
  if (items.length === 0 && settled.every((result) => result.status === "rejected")) {
    throw new Error("GOV.UK news is unavailable");
  }
  items.sort((a, b) => b.updated.localeCompare(a.updated));
  const seen = new Set<string>();
  return items
    .filter((item) => {
      if (!relevant(item) || seen.has(item.href)) return false;
      seen.add(item.href);
      return true;
    })
    .slice(0, 8);
}

function relevant(item: PublicHeadline): boolean {
  if (item.source === "Building Safety Regulator") return true;
  return /plan|construct|building|consent|appeal|infrastructure|housing/i.test(item.title);
}

async function readFeed(source: string, url: string): Promise<PublicHeadline[]> {
  const response = await fetch(url, {
    headers: { accept: "application/atom+xml" },
    signal: AbortSignal.timeout(5000),
  });
  if (!response.ok) throw new Error(`GOV.UK returned ${response.status}`);
  return parseAtom(await response.text(), source);
}

export function parseAtom(xml: string, source: string): PublicHeadline[] {
  const entries = xml.match(/<entry\b[\s\S]*?<\/entry>/g) ?? [];
  return entries.flatMap((entry) => {
    const href = entry.match(/<link\b[^>]*\bhref="([^"]+)"/)?.[1];
    const title = text(entry.match(/<title>([\s\S]*?)<\/title>/)?.[1]);
    if (!href || !title || !href.startsWith("https://www.gov.uk/")) return [];
    return [
      {
        id: text(entry.match(/<id>([\s\S]*?)<\/id>/)?.[1]) || href,
        title,
        href: decode(href),
        updated: text(entry.match(/<updated>([\s\S]*?)<\/updated>/)?.[1]),
        summary: text(entry.match(/<summary\b[^>]*>([\s\S]*?)<\/summary>/)?.[1]).replace(/<[^>]+>/g, ""),
        source,
      },
    ];
  });
}

function text(value: string | undefined): string {
  return decode(value ?? "")
    .replace(/<[^>]+>/g, "")
    .replace(/\s+/g, " ")
    .trim();
}

function decode(value: string): string {
  let current = value;
  for (let pass = 0; pass < 3; pass += 1) {
    const next = current
      .replace(/&amp;/g, "&")
      .replace(/&quot;/g, '"')
      .replace(/&#39;|&apos;/g, "'")
      .replace(/&lt;/g, "<")
      .replace(/&gt;/g, ">")
      .replace(/&nbsp;/g, " ");
    if (next === current) break;
    current = next;
  }
  return current;
}
