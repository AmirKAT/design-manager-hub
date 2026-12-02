"use client";

import { useEffect, useState } from "react";
import { InstantLink } from "./home-tab";
import type { PublicHeadline } from "../lib/gov-news";
import type { ConstructionUpdates } from "../lib/types";

type FeedState =
  | { status: "loading" }
  | { status: "ready"; headlines: PublicHeadline[] }
  | { status: "error" };

export function ConstructionFeed() {
  const [feed, setFeed] = useState<FeedState>({ status: "loading" });
  const [saved, setSaved] = useState<ConstructionUpdates["updates"]>([]);

  useEffect(() => {
    let cancelled = false;
    void fetch("/api/gov-news")
      .then((response) => response.json() as Promise<{ ok: boolean; items: PublicHeadline[] }>)
      .then((payload) => {
        if (cancelled) return;
        setFeed(payload.ok ? { status: "ready", headlines: payload.items } : { status: "error" });
      })
      .catch(() => {
        if (!cancelled) setFeed({ status: "error" });
      });
    void fetch("/api/v1/construction-updates", { credentials: "same-origin" })
      .then((response) => (response.ok ? (response.json() as Promise<ConstructionUpdates>) : null))
      .then((payload) => {
        if (!cancelled && payload) setSaved(payload.updates.filter((item) => item.channel !== "design"));
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <section aria-labelledby="construction-heading">
      <div className="hq-projects-head">
        <h2 id="construction-heading" className="hq-kicker">
          Construction
        </h2>
        <p>
          <InstantLink href="/news" label="Add an update">
            Add an update
          </InstantLink>
        </p>
      </div>
      <p className="hq-empty">Latest from GOV.UK on building safety and planning.</p>
      {feed.status === "loading" ? <p className="hq-loading">Loading construction news.</p> : null}
      {feed.status === "error" ? <p className="hq-empty">Live GOV.UK news is unavailable right now.</p> : null}
      {feed.status === "ready" && feed.headlines.length === 0 ? <p className="hq-empty">No GOV.UK headlines right now.</p> : null}
      {feed.status === "ready" && feed.headlines.length > 0 ? (
        <ol className="hq-updates">
          {feed.headlines.map((item) => (
            <li key={item.id}>
              <a href={item.href}>
                <strong>{item.title}</strong>
                <span>
                  {item.source}
                  {item.updated ? ` · ${longDate(item.updated)}` : ""}
                </span>
                {item.summary ? <p>{item.summary}</p> : null}
              </a>
            </li>
          ))}
        </ol>
      ) : null}
      {saved.length > 0 ? (
        <section aria-labelledby="saved-construction-heading">
          <h2 id="saved-construction-heading" className="hq-kicker">
            Saved in this workspace
          </h2>
          <ol className="hq-updates">
            {saved.map((item) => (
              <li key={item.id}>
                <InstantLink href="/news" label={item.title}>
                  <strong>{item.title}</strong>
                  <span>{item.published_on ? longDate(item.published_on) : "No date"}</span>
                </InstantLink>
                <p>{item.body}</p>
              </li>
            ))}
          </ol>
        </section>
      ) : null}
    </section>
  );
}

function longDate(value: string): string {
  const date = new Date(`${value.slice(0, 10)}T12:00:00Z`);
  return new Intl.DateTimeFormat("en-GB", {
    weekday: "long",
    day: "numeric",
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  }).format(date);
}
