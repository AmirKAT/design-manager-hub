import { Suspense } from "react";
import { requireApi } from "../../../lib/api";
import type { Me } from "../../../lib/types";

export default function ProfilePage() {
  return (
    <Suspense
      fallback={
        <div className="stack max-w-3xl">
          <h1 className="text-4xl">Profile</h1>
        </div>
      }
    >
      <Profile />
    </Suspense>
  );
}

async function Profile() {
  const me = await requireApi<Me>("/api/v1/me");
  return (
    <div className="stack max-w-3xl">
      <header>
        <h1 className="text-4xl">Profile</h1>
        <p className="text-[var(--muted)]">
          {me.user.name} · {me.user.email}
          {me.workspace ? ` · ${me.workspace.role}` : ""}
        </p>
      </header>
      <section className="panel p-4">
        <h2 className="font-semibold">Account</h2>
        <p className="mt-2">You are signed in as {me.user.name}.</p>
        <p className="text-sm text-[var(--muted)]">{me.user.email}</p>
      </section>
    </div>
  );
}
