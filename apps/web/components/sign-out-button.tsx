"use client";

export function SignOutButton() {
  return (
    <button
      className="button secondary"
      type="button"
      onClick={() => {
        void fetch("/api/v1/auth/session", { method: "DELETE", credentials: "same-origin" }).then(() => {
          // The session cookie was just cleared, so the next page has to be a full load.
          // eslint-disable-next-line @next/next/no-location-assign-relative-destination
          window.location.assign("/sign-in");
        });
      }}
    >
      Sign out
    </button>
  );
}
