import { Suspense } from "react";
import { CompleteSignIn } from "../../../components/actions";

export default function CompletePage({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  return (
    <main className="mx-auto grid min-h-screen max-w-md content-center gap-3 px-6">
      <h1 className="text-2xl font-semibold">Sign in</h1>
      <Suspense fallback={<p>Checking the sign-in link.</p>}>
        <Token searchParams={searchParams} />
      </Suspense>
    </main>
  );
}

async function Token({
  searchParams,
}: {
  searchParams: Promise<Record<string, string | string[] | undefined>>;
}) {
  const params = await searchParams;
  const token = Array.isArray(params.token) ? params.token[0] : params.token;
  return token ? <CompleteSignIn token={token} /> : <p role="alert">That sign-in link is incomplete.</p>;
}
