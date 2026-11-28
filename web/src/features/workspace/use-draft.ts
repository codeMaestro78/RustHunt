"use client";

import { useCallback, useRef, useState, useSyncExternalStore } from "react";

export type Draft = { files: Record<string, string>; journal: string; hintsRevealed: number };
const empty: Draft = { files: {}, journal: "", hintsRevealed: 0 };
const localChange = "rustforge-draft-change";

function subscribe(notify: () => void) {
  window.addEventListener("storage", notify);
  window.addEventListener(localChange, notify);
  return () => {
    window.removeEventListener("storage", notify);
    window.removeEventListener(localChange, notify);
  };
}

function decode(raw: string | null): Draft {
  if (!raw) return empty;
  try {
    const data = JSON.parse(raw);
    const files = data?.files;
    if (!files || typeof files !== "object" || Array.isArray(files)) return empty;
    return {
      files: Object.fromEntries(Object.entries(files).filter(([, text]) => typeof text === "string")) as Record<string, string>,
      journal: typeof data.journal === "string" ? data.journal : "",
      hintsRevealed: Number.isSafeInteger(data.hintsRevealed) && data.hintsRevealed >= 0
        ? data.hintsRevealed : 0,
    };
  } catch {
    return empty;
  }
}

export function useDraft(id: string, version: string) {
  const key = `rustforge:preview:${id}:${version}`;
  const recoveryPrefix = `rustforge:preview-recovery:${id}:${version}:`;
  const lastWritten = useRef<string | null>(null);
  const [unsaved, setUnsaved] = useState<Draft | null>(null);
  const snapshot = useCallback(() => {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  }, [key]);
  const raw = useSyncExternalStore(subscribe, snapshot, () => null);
  const recoverySnapshot = useCallback(() => {
    try {
      return JSON.stringify(Object.keys(localStorage).filter((entry) => entry.startsWith(recoveryPrefix)).sort());
    } catch { return "[]"; }
  }, [recoveryPrefix]);
  const recoveryRaw = useSyncExternalStore(subscribe, recoverySnapshot, () => "[]");
  const recoveries = JSON.parse(recoveryRaw) as string[];
  const draft = unsaved ?? decode(raw);

  function update(apply: (previous: Draft) => Draft) {
    const next = apply(unsaved ?? decode(snapshot()));
    try {
      const previous = snapshot();
      if (previous && previous !== lastWritten.current) {
        localStorage.setItem(recoveryPrefix + crypto.randomUUID(), previous);
      }
      const value = JSON.stringify(next);
      localStorage.setItem(key, value);
      lastWritten.current = value;
      setUnsaved(null);
      window.dispatchEvent(new Event(localChange));
    } catch {
      setUnsaved(next);
    }
  }

  function recover(recoveryKey: string) {
    if (!recoveryKey.startsWith(recoveryPrefix)) return;
    try {
      const value = localStorage.getItem(recoveryKey);
      if (value) {
        lastWritten.current = null;
        update(() => decode(value));
      }
    } catch { /* Leave the current draft unchanged. */ }
  }

  return { draft, update, saved: unsaved === null, recoveries, recover };
}
