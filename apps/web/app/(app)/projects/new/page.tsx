import { ProjectForm } from "../../../../components/actions";

export default function NewProjectPage() {
  return (
    <div className="stack max-w-3xl">
      <h1 className="text-3xl font-semibold">New project</h1>
      <p className="text-[var(--muted)]">
        A project starts as Proposed, with health not assessed, and one empty programme.
      </p>
      <section className="panel p-5">
        <ProjectForm />
      </section>
    </div>
  );
}
