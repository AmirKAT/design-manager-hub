import { MagicLinkForm, SignInForm } from "../../components/actions";

export default function SignInPage() {
  return (
    <main className="mx-auto grid min-h-screen max-w-md content-center gap-6 px-6">
      <div>
        <p className="text-sm text-[var(--muted)]">Design Manager Hub</p>
        <h1 className="text-3xl font-semibold">Sign in</h1>
        <p className="mt-2 text-[var(--muted)]">Use the email and password for your workspace.</p>
      </div>
      <section className="panel p-5">
        <SignInForm />
      </section>
      <details className="text-sm">
        <summary>Email me a link instead</summary>
        <div className="panel mt-3 p-5">
          <MagicLinkForm />
        </div>
      </details>
    </main>
  );
}
