"use client";

import { useRef, useState } from "react";
import type { Draft } from "./use-draft";

export type AccountWorkspace = { id: string; challengeId: string; version: string; head: string; files: Record<string, string>; journal: string; hintsRevealed: number; createdAt: string };
type RecordDraft = { draft: Draft; head: string; version: string };
export const draftPrefix = (id: string) => `rustforge:account-draft:${id}:`;
const currentDraftKey = (id: string) => `rustforge:account-current:${id}`;

export class ApiRequestError extends Error {
  constructor(message: string, public readonly status?: number) {
    super(message);
    this.name = "ApiRequestError";
  }
}

// Only explicitly authored service errors may be shown for server failures.
const safeServiceMessages = new Set([
  "Service is not configured.",
  "Database connection must use verified TLS.",
  "Authentication service unavailable.",
  "Unable to send sign-in link.",
  "Unable to start Google sign-in. Please try again.",
  "Unable to sign out.",
  "Workspace could not be created.",
  "Evaluation admission is unavailable; interview was not started.",
  "Service unavailable.",
  "Code execution is not available yet. Your workspace is unchanged.",
]);

export async function api(url: string, method = "GET", body?: unknown, signal?: AbortSignal) {
  let response: Response;
  try {
    response = await fetch(url, { method, signal, cache: "no-store", ...(body === undefined ? {} : { headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) }) });
  } catch {
    throw new ApiRequestError("Unable to reach the service. Check your connection and try again.");
  }
  let data;
  try {
    data = await response.json();
  } catch {
    if (response.status === 401) window.dispatchEvent(new Event("rustforge-auth-changed"));
    throw new ApiRequestError(response.ok
      ? "The service returned an invalid response. Please try again."
      : `The service could not complete the request (${response.status}). Please try again.`, response.status);
  }
  if (response.status === 401) window.dispatchEvent(new Event("rustforge-auth-changed"));
  if (!response.ok) {
    const candidate = typeof data === "object" && data !== null && "error" in data ? data.error : null;
    const message = typeof candidate === "object" && candidate !== null && "message" in candidate ? candidate.message : null;
    // The app's error contract contains short, single-line messages, not traces or HTML.
    const safeMessage = typeof message === "string" && message.length > 0 && message.length <= 300 &&
      !/[\u0000-\u001f\u007f<>]/.test(message) &&
      (response.status < 500 || safeServiceMessages.has(message)) ? message : null;
    throw new ApiRequestError(safeMessage ?? `The service could not complete the request (${response.status}). Please try again.`, response.status);
  }
  if (typeof data !== "object" || data === null || Array.isArray(data)) {
    throw new ApiRequestError("The service returned an invalid response. Please try again.", response.status);
  }
  return data;
}

export function useAccountDraft(workspace: AccountWorkspace) {
  const [initial] = useState(() => {
    const candidates: { key: string; value: RecordDraft }[] = [];
    try {
      for (let i = 0; i < localStorage.length; i++) {
        const k = localStorage.key(i);
        if (!k?.startsWith(draftPrefix(workspace.id))) continue;
        try {
          const value = JSON.parse(localStorage.getItem(k) || "null") as RecordDraft;
          if (value?.version === workspace.version && typeof value.head === "string" && value.draft?.files && typeof value.draft.files === "object" && typeof value.draft.journal === "string" && Number.isSafeInteger(value.draft.hintsRevealed)) candidates.push({ key: k, value });
        } catch { /* Leave unrecognized records untouched. */ }
      }
    } catch { /* Local storage may be unavailable. */ }
    return candidates;
  });
  const [preferredKey] = useState(() => {
    try { return sessionStorage.getItem(currentDraftKey(workspace.id)); }
    catch { return null; }
  });
  const preferred = initial.find((item) => item.key === preferredKey);
  const candidate = preferred ?? (initial.length === 1 ? initial[0] : null);
  const automaticRecovery = candidate?.value.head === workspace.head ? candidate : null;
  const keyRef = useRef<string | null>(null);
  const [draft, setDraft] = useState<Draft>(automaticRecovery?.value.draft ?? { files: workspace.files, journal: workspace.journal ?? "", hintsRevealed: workspace.hintsRevealed ?? 0 });
  const current = useRef(draft);
  const head = useRef(workspace.head);
  const [base, setBase] = useState(workspace.head);
  const [remoteFiles, setRemoteFiles] = useState(workspace.files);
  const [remoteNotes, setRemoteNotes] = useState({ journal: workspace.journal ?? "", hintsRevealed: workspace.hintsRevealed ?? 0 });
  const [saved, setSaved] = useState(true);
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState(automaticRecovery ? "Local draft restored. Save files to your account when ready." : "");
  const [conflict, setConflict] = useState<AccountWorkspace | null>(null);

  function persist(next: Draft, nextHead: string) {
    try {
      keyRef.current ??= draftPrefix(workspace.id) + crypto.randomUUID();
      localStorage.setItem(keyRef.current, JSON.stringify({ draft: next, head: nextHead, version: workspace.version }));
      try { sessionStorage.setItem(currentDraftKey(workspace.id), keyRef.current); } catch { /* Local recovery remains available. */ }
      setSaved(true);
    }
    catch { setSaved(false); }
  }
  function update(apply: (previous: Draft) => Draft) {
    const next = apply(current.current);
    current.current = next;
    setDraft(next);
    persist(next, head.current);
  }
  function recover(value: RecordDraft) {
    keyRef.current = draftPrefix(workspace.id) + crypto.randomUUID();
    current.current = value.draft;
    setDraft(value.draft);
    head.current = value.head;
    setBase(value.head);
    persist(value.draft, value.head);
    setMessage(value.head === workspace.head ? "Local draft recovered. Save files to your account when ready." : "This local draft is based on an older revision. Compare and merge before saving.");
    if (value.head !== workspace.head) setConflict(workspace);
  }
  async function save() {
    setBusy(true); setMessage("");
    const submitted = current.current;
    try {
      const { workspace: result } = await api(`/api/workspaces/${workspace.id}/draft`, "PUT", { expectedHead: head.current, ...submitted });
      head.current = result.head; setBase(result.head); setRemoteFiles(result.files);
      setRemoteNotes({ journal: result.journal ?? submitted.journal, hintsRevealed: result.hintsRevealed ?? submitted.hintsRevealed });
      persist(current.current, result.head);
      setMessage(current.current === submitted ? "Workspace saved to your account." : "Earlier workspace saved; newer edits remain unsynced.");
    } catch (error) {
      if ((error as { status?: number }).status === 409) {
        try { const latest = (await api(`/api/workspaces/${workspace.id}`)).workspace as AccountWorkspace; setConflict(latest); setMessage("Conflict: your local draft was preserved. Compare it with the latest files and merge before saving."); }
        catch { setMessage("Conflict: your local draft was preserved, but the latest revision could not be loaded. Try again online."); }
      } else setMessage(`${error instanceof Error ? error.message : "Network error."} Your local draft is unchanged.`);
    } finally { setBusy(false); }
  }
  function merged() {
    if (!conflict) return;
    head.current = conflict.head; setBase(conflict.head); setRemoteFiles(conflict.files);
    setRemoteNotes({ journal: conflict.journal ?? "", hintsRevealed: conflict.hintsRevealed ?? 0 });
    persist(current.current, conflict.head); setConflict(null);
    setMessage("Merge acknowledged. Your files are still local; save when ready.");
  }
  const dirty = JSON.stringify(draft.files) !== JSON.stringify(remoteFiles) || draft.journal !== remoteNotes.journal || draft.hintsRevealed !== remoteNotes.hintsRevealed;
  return { draft, update, saved, busy, message, conflict, initial, recover, save, merged, dirty, base };
}
