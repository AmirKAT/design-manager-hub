import { cache } from "react";
import { cookies } from "next/headers";
import { connection } from "next/server";
import { redirect } from "next/navigation";

export type ApiFailure = { ok: false; status: number; message: string };
export type ApiSuccess<T> = { ok: true; data: T };

export async function api<T>(path: string, init?: RequestInit): Promise<ApiSuccess<T> | ApiFailure> {
  await connection();
  const session = (await cookies()).get("dmh_session")?.value;
  const base = process.env.API_URL ?? "http://127.0.0.1:8080";
  const headers = new Headers(init?.headers);
  if (session) headers.set("cookie", `dmh_session=${session}`);
  if (init?.body && !headers.has("content-type")) {
    headers.set("content-type", "application/json");
  }

  try {
    const response = await fetch(new URL(path, base), {
      ...init,
      headers,
      cache: "no-store",
    });
    if (!response.ok) {
      const payload = (await response.json().catch(() => null)) as
        | { error?: { message?: string } }
        | null;
      return {
        ok: false,
        status: response.status,
        message: payload?.error?.message ?? "The request failed.",
      };
    }
    if (response.status === 204) {
      return { ok: true, data: undefined as T };
    }
    return { ok: true, data: (await response.json()) as T };
  } catch {
    return { ok: false, status: 0, message: "The API is not reachable." };
  }
}

const loadGet = cache((path: string) => api<unknown>(path));

export async function requireApi<T>(path: string): Promise<T> {
  const result = await loadGet(path);
  if (!result.ok && result.status === 401) redirect("/sign-in");
  if (!result.ok) throw new Error(result.message);
  return result.data as T;
}
