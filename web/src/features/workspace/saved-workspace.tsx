"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import type { Preview } from "@/lib/catalog";
import Workspace from "./workspace";
import { api, draftPrefix, type AccountWorkspace } from "./account-draft";

export default function SavedWorkspace({ id }: { id: string }) {
  const [workspace, setWorkspace] = useState<AccountWorkspace | null>(null);
  const [preview, setPreview] = useState<Preview | null>(null);
  const [loaded, setLoaded] = useState(false);
  const [error, setError] = useState("");
  const [needsSignIn, setNeedsSignIn] = useState(false);
  useEffect(() => {
    let active = true;
    async function load() {
      try {
        const { workspace }: { workspace: AccountWorkspace } = await api(`/api/workspaces/${encodeURIComponent(id)}`);
        const parts = workspace.challengeId.split("/");
        if (parts.length !== 2) throw new Error("Workspace challenge identifier is invalid.");
        let candidate: Preview | null = null;
        try {
          candidate = (await api(`/api/challenges/${encodeURIComponent(parts[0])}/${encodeURIComponent(parts[1])}/workspace`)).preview;
        } catch (error) {
          if ((error as { status?: number }).status !== 404) throw error;
        }
        if (active) {
          setWorkspace(workspace);
          setPreview(candidate?.version === workspace.version && candidate.challenge.id === workspace.challengeId ? candidate : null);
          setLoaded(true);
        }
      } catch (error) {
        if (active) {
          const unauthorized = (error as { status?: number }).status === 401;
          setNeedsSignIn(unauthorized);
          setError(unauthorized ? "Sign in to open this workspace." : error instanceof Error ? error.message : "Network error while loading workspace.");
        }
      }
    }
    void load();
    return () => { active = false; };
  }, [id]);
  if (error) return <main id="main" className="account-page" tabIndex={-1}><h1>Unable to open workspace</h1><p role="alert">{error}</p>{needsSignIn ? <Link href="/sign-in">Sign in</Link> : <button onClick={() => window.location.reload()}>Try again</button>}</main>;
  if (!loaded || !workspace) return <main id="main" className="account-page" tabIndex={-1}><p role="status">Loading workspace…</p></main>;
  if (!preview) return <main id="main" className="account-page" tabIndex={-1}><h1>Pinned version unavailable</h1><p>This workspace’s original challenge version is not available in this deployment. Its files have not been changed. Export includes any local recovery copies available in this browser.</p><button onClick={() => {
    const localDrafts: Record<string, string> = {};
    try {
      for (let i = 0; i < localStorage.length; i++) {
        const key = localStorage.key(i);
        if (key?.startsWith(draftPrefix(workspace.id))) localDrafts[key] = localStorage.getItem(key) || "";
      }
    } catch { /* Saved files remain exportable if browser storage is unavailable. */ }
    const url = URL.createObjectURL(new Blob([JSON.stringify({ workspace, localDrafts }, null, 2)], { type: "application/json" }));
    const link = document.createElement("a"); link.href = url; link.download = "rustforge-workspace.json"; link.click(); setTimeout(() => URL.revokeObjectURL(url), 1000);
  }}>Export saved files</button></main>;
  return <Workspace key={workspace.id} preview={preview} account={workspace} />;
}
