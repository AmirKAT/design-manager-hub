import { Suspense } from "react";
import { InviteForm, WorkspaceForm } from "../../../components/actions";
import { requireApi } from "../../../lib/api";
import { formatWhen } from "../../../lib/labels";
import type { Workspace } from "../../../lib/types";

export default function SettingsPage() {
  return (
    <Suspense fallback={<p>Loading settings.</p>}>
      <Settings />
    </Suspense>
  );
}

async function Settings() {
  const workspace = await requireApi<Workspace>("/api/v1/workspace");

  return (
    <div className="stack max-w-3xl">
      <header>
        <h1 className="text-3xl font-semibold">Settings</h1>
        <p className="text-[var(--muted)]">
          {workspace.name} · {workspace.timezone} · you are {workspace.role}
        </p>
      </header>
      {workspace.role === "owner" ? (
        <section className="panel p-4">
          <h2 className="mb-3 font-semibold">Workspace</h2>
          <WorkspaceForm name={workspace.name} timezone={workspace.timezone} />
        </section>
      ) : null}
      <section className="panel p-4">
        <h2 className="font-semibold">Members</h2>
        <ul className="mt-2">
          {workspace.members.map((member) => (
            <li key={member.user_id}>
              {member.name} · {member.email} · {member.role}
            </li>
          ))}
        </ul>
      </section>
      {workspace.role === "owner" ? (
        <section className="panel p-4">
          <h2 className="mb-3 font-semibold">Invite</h2>
          {workspace.email_delivery === "not_configured" ? (
            <p className="mb-3 text-sm text-[var(--muted)]">
              Email delivery is not configured, so the invitation is stored but the link is not sent. Set RESEND_API_KEY and EMAIL_FROM on the API.
            </p>
          ) : null}
          <InviteForm />
          <ul className="mt-4 text-sm">
            {workspace.invitations.map((invite) => (
              <li key={invite.email}>
                {invite.email} · expires {formatWhen(invite.expires_at)}
              </li>
            ))}
          </ul>
        </section>
      ) : null}
    </div>
  );
}
