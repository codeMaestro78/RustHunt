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

  useEffect(() => {
    const controller = new AbortController();
    fetch("/api/workspaces", { cache: "no-store", signal: controller.signal })
      .then(async (response) => {
        const data = await response.json();
        if (!response.ok) {
          setNeedsSignIn(response.status === 401);
          throw new Error(data.error?.message || `Request failed (${response.status}).`);
        }
        return data as Page;
      })
      .then((page) => {
        setWorkspaces(page.workspaces);
        setCursor(page.nextCursor);
      })
      .catch((failure) => {
        if (!controller.signal.aborted) setError(failure instanceof Error ? failure.message : "Unable to load workspaces.");
      })
      .finally(() => { if (!controller.signal.aborted) setLoading(false); });
    return () => controller.abort();
  }, []);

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
      <h1>Your workspaces</h1>
      <p>Resume your account-saved practice. Browser-only drafts remain on the device where you edited them.</p>
      {error && <p role="alert">{error} {needsSignIn && <Link href="/sign-in">Sign in</Link>}</p>}
      {!loading && !error && workspaces.length === 0 && <p>No account workspaces yet. <Link href="/challenges">Browse challenges</Link> to create one.</p>}
      {workspaces.length > 0 && <ul className="workspace-list">
        {workspaces.map((workspace) => (
          <li key={workspace.id}>
            <Link href={`/saved/${workspace.id}`}>{workspace.title}</Link>
            <span>{workspace.challengeId}</span>
            <time dateTime={workspace.updatedAt}>Last saved {new Date(workspace.updatedAt).toLocaleDateString()}</time>
          </li>
        ))}
      </ul>}
      {loading && <p role="status">Loading workspaces...</p>}
      {cursor && <button type="button" disabled={loading} onClick={loadMore}>Load more</button>}
    </main>
  );
}
