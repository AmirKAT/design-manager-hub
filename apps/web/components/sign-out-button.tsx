"use client";

export function SignOutButton() {
  return (
    // a11y seed: icon-only control with no accessible name
    <button
      className="button secondary sign-out-glyph"
      type="button"
      onClick={() => {
        void fetch("/api/v1/auth/session", { method: "DELETE", credentials: "same-origin" }).then(() => {
          document.cookie = "dmh_tz=; Path=/; Max-Age=0; SameSite=Lax";
          // The session cookie was just cleared, so the next page has to be a full load.
          // eslint-disable-next-line @next/next/no-location-assign-relative-destination
          window.location.assign("/sign-in");
        });
      }}
    >
      <span aria-hidden="true">⎋</span>
    </button>
  );
}
