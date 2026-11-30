"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { signInLink } from "@/lib/sign-in-return";
import { Download, RotateCw } from "lucide-react";
import { Button } from "@/components/ui/button";
import type { Preview } from "@/lib/catalog";
import Workspace from "./workspace";
import { api, ApiRequestError, draftPrefix, type AccountWorkspace } from "./account-draft";

function exportWorkspace(workspace: AccountWorkspace) {
  const localDrafts: Record<string, string> = {};
  try {
    for (let index = 0; index < localStorage.length; index++) {
      const key = localStorage.key(index);
      if (key?.startsWith(draftPrefix(workspace.id))) {
        const saved = localStorage.getItem(key);
        if (saved !== null) localDrafts[key] = saved;
      }
    }
  } catch { /* The account revision remains exportable without browser storage. */ }
  const url = URL.createObjectURL(new Blob([JSON.stringify({ workspace, localDrafts }, null, 2)], { type: "application/json" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = "rustforge-workspace.json";
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

type PreviewResult = { kind: "ready"; preview: Preview } | { kind: "missing" | "unavailable" };

function PinnedWorkspace({ workspace }: { workspace: AccountWorkspace }) {
  const [result, setResult] = useState<PreviewResult | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [retrying, setRetrying] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    async function load() {
      try {
        const parts = workspace.challengeId.split("/");
        if (parts.length !== 2) {
          if (!controller.signal.aborted) setResult({ kind: "missing" });
          return;
        }
        const { preview }: { preview: Preview | null } = await api(
          `/api/challenges/${parts.map(encodeURIComponent).join("/")}/workspace`,
          "GET", undefined, controller.signal,
        );
        if (controller.signal.aborted) return;
        if (!preview || preview.version !== workspace.version || preview.challenge?.id !== workspace.challengeId) {
          setResult({ kind: "missing" });
        } else {
          setResult({ kind: "ready", preview });
        }
      } catch (error) {
        if (!controller.signal.aborted) {
          setResult({ kind: error instanceof ApiRequestError && error.status === 404 ? "missing" : "unavailable" });
        }
      } finally {
        if (!controller.signal.aborted) setRetrying(false);
      }
    }
    void load();
    return () => controller.abort();
  }, [workspace.challengeId, workspace.version, attempt]);

  useEffect(() => {
    if (result?.kind === "ready" && attempt > 0) document.getElementById("main")?.focus();
  }, [result, attempt]);

  if (!result) return <main id="main" className="account-page" tabIndex={-1}><p role="status">Loading workspace editor…</p></main>;
  if (result.kind === "ready") return <Workspace preview={result.preview} account={workspace} />;

  return (
    <main id="main" className="account-page recovery-page enter-surface" tabIndex={-1}>
      <h1>{result.kind === "missing" ? "Pinned version unavailable" : "Workspace editor unavailable"}</h1>
      <p role="alert">{result.kind === "missing"
        ? "This deployment does not contain the original challenge version for your saved work."
        : "We loaded your saved work, but could not open its editor."}</p>
      <p>Export your saved files, notes, and any recovery copies stored in this browser.</p>
      <div className="recovery-actions"><Button type="button" onClick={() => exportWorkspace(workspace)}><Download aria-hidden="true" data-icon="inline-start" />Export saved files</Button>
      <Button type="button" variant="outline" aria-disabled={retrying}
        onClick={() => {
          if (retrying) return;
          setRetrying(true);
          setAttempt((current) => current + 1);
        }}><RotateCw aria-hidden="true" data-icon="inline-start" />Retry loading editor</Button></div>
      {retrying && <p role="status">Loading workspace editor…</p>}
    </main>
  );
}

function SavedRevision({ id }: { id: string }) {
  const [workspace, setWorkspace] = useState<AccountWorkspace | null>(null);
  const [failure, setFailure] = useState<{ message: string; needsSignIn: boolean } | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [retrying, setRetrying] = useState(false);

  useEffect(() => {
    const controller = new AbortController();
    async function load() {
      try {
        const { workspace }: { workspace: AccountWorkspace } = await api(
          `/api/workspaces/${encodeURIComponent(id)}`, "GET", undefined, controller.signal,
        );
        if (!controller.signal.aborted) setWorkspace(workspace);
      } catch (error) {
        if (controller.signal.aborted) return;
        const needsSignIn = error instanceof ApiRequestError && error.status === 401;
        const message = needsSignIn ? "Sign in to open this workspace."
          : error instanceof Error ? error.message : "Network error while loading workspace.";
        setFailure({ message, needsSignIn });
      } finally {
        if (!controller.signal.aborted) setRetrying(false);
      }
    }
    void load();
    return () => controller.abort();
  }, [id, attempt]);

  if (workspace) return <PinnedWorkspace workspace={workspace} />;
  if (!failure) return <main id="main" className="account-page" tabIndex={-1}><p role="status">Loading workspace…</p></main>;
  return (
    <main id="main" className="account-page" tabIndex={-1}>
      <h1>Unable to open workspace</h1>
      <p role="alert">{failure.message}</p>
      {failure.needsSignIn ? <Link href={signInLink(`/saved/${id}`)}>Sign in</Link> : (
        <Button type="button" variant="outline" aria-disabled={retrying}
          onClick={() => {
            if (retrying) return;
            setRetrying(true);
            setAttempt((current) => current + 1);
          }}>Try again</Button>
      )}
      {retrying && <p role="status">Loading workspace…</p>}
    </main>
  );
}

export default function SavedWorkspace({ id }: { id: string }) {
  return <SavedRevision key={id} id={id} />;
}
