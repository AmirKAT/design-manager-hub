export default function LoadingProject() {
  return (
    <div className="stack" aria-busy="true">
      <p className="hq-loading">Opening the project.</p>
      <div className="entry-grid" aria-hidden>
        <div className="panel p-4">Programme</div>
        <div className="panel p-4">Planning</div>
        <div className="panel p-4">Building Control</div>
        <div className="panel p-4">Actions</div>
      </div>
    </div>
  );
}
