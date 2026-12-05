import Link from "next/link";
import { InstantLink } from "./home-tab";
import { SignOutButton } from "./sign-out-button";

export function formatWorkspaceDate(value: string | null | undefined, withWeekday = true): string {
  if (!value) return "";
  const date = new Date(`${value.slice(0, 10)}T12:00:00Z`);
  return new Intl.DateTimeFormat("en-GB", {
    ...(withWeekday ? { weekday: "long" as const } : {}),
    day: "numeric",
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  }).format(date);
}

export function HqHeader({
  today,
  lastOpened,
  attention = false,
  signedIn = true,
}: {
  today: string;
  lastOpened?: string | null;
  attention?: boolean;
  signedIn?: boolean;
}) {
  return (
    <header className="hq-header">
      {signedIn ? (
        <InstantLink className="hq-brand" href="/" label="Home">
          <HouseMark />
          <p className="hq-wordmark">
            Design
            <br />
            Manager <span>HQ</span>
          </p>
        </InstantLink>
      ) : (
        <Link className="hq-brand" href="/sign-in">
          <HouseMark />
          <p className="hq-wordmark">
            Design
            <br />
            Manager <span>HQ</span>
          </p>
        </Link>
      )}
      <div className="hq-date">
        <p>{formatWorkspaceDate(today)}</p>
        {signedIn ? (
          <p>{lastOpened ? `Last opened: ${formatWorkspaceDate(lastOpened, false)}` : "Last opened: today"}</p>
        ) : (
          <p>Sign in with your email and password.</p>
        )}
      </div>
      {signedIn ? (
        <div className="hq-tools">
          {/* a11y seed: search field is placeholder-only; submit has no name */}
          <form className="hq-search" action="/" method="get" role="search">
            <div>
              <input name="q" placeholder="Search" />
            </div>
            <button type="submit">
              <SearchMark />
            </button>
          </form>
          <div className="hq-tools-end">
            {/* a11y seed: attention state is colour-only dot; control name omitted */}
            <Link className="hq-bell" href="/#your-attention">
              <BellMark />
              {attention ? <span /> : null}
            </Link>
            <InstantLink className="hq-avatar" href="/profile" label="Profile" aria-label="Profile">
              DM
            </InstantLink>
            <SignOutButton />
          </div>
        </div>
      ) : null}
    </header>
  );
}

function HouseMark() {
  return (
    <svg className="hq-house" viewBox="0 0 36 36" aria-hidden>
      <path d="M6 16.5 18 6l12 10.5V30H22V20h-8v10H6Z" fill="none" stroke="currentColor" strokeWidth="1.6" />
    </svg>
  );
}

function SearchMark() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden>
      <circle cx="11" cy="11" r="6" fill="none" stroke="currentColor" strokeWidth="1.6" />
      <path d="M16 16.5 20 20.5" fill="none" stroke="currentColor" strokeWidth="1.6" />
    </svg>
  );
}

function BellMark() {
  return (
    <svg viewBox="0 0 24 24" aria-hidden>
      <path d="M6 16V11a6 6 0 1 1 12 0v5l1.5 2h-15Z" fill="none" stroke="currentColor" strokeWidth="1.6" />
      <path d="M10 19a2 2 0 0 0 4 0" fill="none" stroke="currentColor" strokeWidth="1.6" />
    </svg>
  );
}
