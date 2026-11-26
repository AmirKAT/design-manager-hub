import { connection } from "next/server";
import { Suspense } from "react";

type Health =
  | { state: "ok"; status: string }
  | { state: "down"; detail: string };

async function loadHealth(): Promise<Health> {
  await connection();
  const base = process.env.API_URL
    ?? (process.env.VERCEL_URL
      ? `https://${process.env.VERCEL_URL}`
      : "http://127.0.0.1:8080");

  try {
    const response = await fetch(new URL("/api/v1/health", base), {
      signal: AbortSignal.timeout(8000),
    });
    if (!response.ok) {
      return {
        state: "down",
        detail: `The API responded with status ${response.status}.`,
      };
    }

    const body: unknown = await response.json();
    if (
      typeof body === "object" &&
      body !== null &&
      "status" in body &&
      typeof body.status === "string"
    ) {
      return { state: "ok", status: body.status };
    }

    return { state: "down", detail: "The API returned an unexpected payload." };
  } catch {
    return {
      state: "down",
      detail: "The API is not reachable from this app.",
    };
  }
}

async function ApiStatus() {
  const health = await loadHealth();

  if (health.state === "ok") {
    return (
      <section aria-live="polite" className="flex flex-col gap-1 border-t border-zinc-200 pt-6 dark:border-zinc-800">
        <h2 className="text-sm font-medium text-zinc-500">API</h2>
        <p className="text-lg">Reachable. Status: {health.status}.</p>
      </section>
    );
  }

  return (
    <section aria-live="polite" className="flex flex-col gap-1 border-t border-zinc-200 pt-6 dark:border-zinc-800">
      <h2 className="text-sm font-medium text-zinc-500">API</h2>
      <p className="text-lg">Unreachable.</p>
      <p className="text-zinc-600 dark:text-zinc-400">{health.detail}</p>
    </section>
  );
}

export default function Home() {
  return (
    <main className="mx-auto flex w-full max-w-3xl flex-1 flex-col gap-8 px-6 py-16">
      <header className="flex flex-col gap-3">
        <p className="text-sm text-zinc-500">Design Manager Hub</p>
        <h1 className="text-3xl font-semibold tracking-tight">Portfolio</h1>
        <p className="max-w-xl text-lg leading-8 text-zinc-600 dark:text-zinc-400">
          Project records, programme dates, and planning conditions will live
          here. This screen reports whether the API is up.
        </p>
      </header>
      <Suspense fallback={<p className="text-zinc-500">Checking the API.</p>}>
        <ApiStatus />
      </Suspense>
    </main>
  );
}
