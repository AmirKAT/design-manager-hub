"use client";

export default function AppError({ error }: { error: Error }) {
  return (
    <div className="stack">
      <h1 className="text-2xl font-semibold">This page is not available</h1>
      <p role="alert">{error.message}</p>
    </div>
  );
}
