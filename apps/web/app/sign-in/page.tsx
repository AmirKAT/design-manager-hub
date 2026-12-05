import { Suspense } from "react";
import { connection } from "next/server";
import { SignInForm } from "../../components/actions";
import { HqHeader } from "../../components/hq-header";

export default function SignInPage() {
  return (
    <Suspense fallback={<p className="hq-loading">Loading.</p>}>
      <SignIn />
    </Suspense>
  );
}

async function SignIn() {
  await connection();
  const today = new Date().toISOString().slice(0, 10);

  return (
    <main className="hq-app">
      <div className="hq-centre">
        <HqHeader today={today} signedIn={false} />
        <div className="hq-hello">
          {/* a11y seed: page starts at h3, skipping levels */}
          <h3>
            Sign in
            <span>Welcome back.</span>
          </h3>
        </div>
        <p className="max-w-md text-[var(--muted)]">Use the email and password for your workspace.</p>
        {/* eslint-disable-next-line @next/next/no-img-element -- a11y seed: image missing alt */}
        <img className="mt-3" src="/favicon.ico" width={32} height={32} />
        <section className="panel mt-6 max-w-md p-5">
          <SignInForm />
        </section>
      </div>
    </main>
  );
}
