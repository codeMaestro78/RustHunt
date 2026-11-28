"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { api } from "@/features/workspace/account-draft";

type WorkspaceSummary = {
  id: string;
  title: string;
  challengeId: string;
  createdAt: string;
  updatedAt: string;
};
type Page = { workspaces: WorkspaceSummary[]; nextCursor: string | null };

export default function ProgressPage() {
  const [workspaces, setWorkspaces] = useState<WorkspaceSummary[]>([]);
  const [cursor, setCursor] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");
  const [needsSignIn, setNeedsSignIn] = useState(false);
  const [retry, setRetry] = useState(0);

  useEffect(() => {
    const controller = new AbortController();
    api("/api/workspaces", "GET", undefined, controller.signal)
      .then((page: Page) => {
        if (controller.signal.aborted) return;
        setWorkspaces(page.workspaces);
        setCursor(page.nextCursor);
      })
      .catch((failure) => {
        if (!controller.signal.aborted) {
          setNeedsSignIn((failure as { status?: number }).status === 401);
          setError(failure instanceof Error ? failure.message : "Unable to load workspaces.");
        }
      })
      .finally(() => { if (!controller.signal.aborted) setLoading(false); });
    return () => controller.abort();
  }, [retry]);

  async function loadMore() {
    if (!cursor || loading) return;
    setLoading(true);
    setError("");
    try {
      const page: Page = await api(`/api/workspaces?cursor=${encodeURIComponent(cursor)}`);
      setWorkspaces((previous) => [...previous, ...page.workspaces]);
      setCursor(page.nextCursor);
    } catch (failure) {
      setNeedsSignIn((failure as { status?: number }).status === 401);
      setError(failure instanceof Error ? failure.message : "Unable to load workspaces.");
    } finally {
      setLoading(false);
    }
  }

  return (
    <main id="main" className="account-page" tabIndex={-1}>
      <header className="progress-intro">
        <p className="progress-kicker">Your practice</p>
        <h1>Your workspaces</h1>
        <p>Pick up an investigation where you left off. Account workspaces travel with you; browser-only drafts stay on this device.</p>
        <Link className="progress-browse" href="/challenges">Browse challenges <span aria-hidden="true">↗</span></Link>
      </header>
      {error && <div className="progress-error" role="alert"><p>{error} {needsSignIn && <Link href="/sign-in">Sign in</Link>}</p>
        {!needsSignIn && <button type="button" onClick={() => { if (cursor) void loadMore(); else { setLoading(true); setError(""); setNeedsSignIn(false); setRetry((value) => value + 1); } }}>Try again</button>}</div>}
      {!loading && !error && workspaces.length === 0 && <p>No account workspaces yet. <Link href="/challenges">Browse challenges</Link> to create one.</p>}
      {workspaces.length > 0 && <section aria-labelledby="saved-workspaces-heading" className="progress-saved">
        <div className="progress-section-heading"><h2 id="saved-workspaces-heading">Continue investigating</h2><span>{workspaces.length} {cursor ? "loaded" : "saved"}</span></div>
        <ul className="workspace-list">
        {workspaces.map((workspace) => (
          <li key={workspace.id}>
            <Link href={`/saved/${workspace.id}`}>{workspace.title}</Link>
            <span>{workspace.challengeId}</span>
            <time dateTime={workspace.updatedAt}>Last saved {new Date(workspace.updatedAt).toLocaleDateString()}</time>
          </li>
        ))}
      </ul></section>}
      {loading && <p role="status">Loading workspaces...</p>}
      {cursor && <button type="button" disabled={loading} onClick={loadMore}>Load more</button>}
    </main>
  );
}
