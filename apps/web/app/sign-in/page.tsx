import { SignInForm } from "../../components/actions";

export default function SignInPage() {
  return (
    <main className="mx-auto grid min-h-screen max-w-md content-center gap-6 px-6">
      <div>
        <p className="text-sm text-[var(--muted)]">Design Manager Hub</p>
        <h1 className="text-3xl font-semibold">Sign in</h1>
        <p className="mt-2 text-[var(--muted)]">
          Use the email address for your workspace. The link expires after 20 minutes.
        </p>
      </div>
      <section className="panel p-5">
        <SignInForm />
      </section>
    </main>
  );
}
