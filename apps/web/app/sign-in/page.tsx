import { MagicLinkForm, SignInForm } from "../../components/actions";

export default function SignInPage() {
  return (
    <main className="sign-in">
      <section className="sign-in-aside">
        <p className="wordmark">Design Manager Hub</p>
        <p>A quiet register for the projects a design manager is responsible for.</p>
      </section>
      <section className="sign-in-panel">
        <div>
          <h1 className="text-4xl">Sign in</h1>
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
      </section>
    </main>
  );
}
