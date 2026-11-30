"use client";

import { useSyncExternalStore } from "react";

type Activity = "opened" | "bookmarked" | "practiced";
type Entry = Partial<Record<Activity, number>>;
type Snapshot = { entries: Record<string, Entry>; storage: "checking" | "available" | "unavailable" };

const prefix = "rusthunt:practice:v1:";
const changed = "rusthunt:practice-change";
const challengeId = /^[a-z0-9-]+\/[a-z0-9-]+$/;
const initial: Snapshot = { entries: {}, storage: "checking" };
const unavailable: Snapshot = { entries: {}, storage: "unavailable" };

let cached: Snapshot = initial;
let cachedKeys: string | undefined;

function subscribe(onChange: () => void) {
  const external = (event: StorageEvent) => {
    if (event.key === null || event.key.startsWith(prefix)) onChange();
  };
  window.addEventListener("storage", external);
  window.addEventListener(changed, onChange);
  return () => {
    window.removeEventListener("storage", external);
    window.removeEventListener(changed, onChange);
  };
}

function getSnapshot(): Snapshot {
  try {
    const storage = window.localStorage;
    const rows = Object.keys(storage)
      .filter((key) => key.startsWith(prefix))
      .sort()
      .map((key) => [key, storage.getItem(key)] as const);
    const signature = JSON.stringify(rows);
    if (signature === cachedKeys) return cached;
    const entries: Record<string, Entry> = {};
    for (const [key, saved] of rows) {
      const [kind, id, extra] = key.slice(prefix.length).split(":");
      const time = Number(saved);
      if ((kind === "opened" || kind === "bookmarked" || kind === "practiced") &&
          id && extra === undefined && challengeId.test(id) && Number.isSafeInteger(time) && time > 0) {
        (entries[id] ??= {})[kind] = time;
      }
    }
    cachedKeys = signature;
    cached = { entries, storage: "available" };
    return cached;
  } catch {
    return unavailable;
  }
}

export function usePractice() {
  return useSyncExternalStore(subscribe, getSnapshot, () => initial);
}

export function setPractice(id: string, kind: Activity, active = true): boolean {
  if (!challengeId.test(id)) return false;
  const key = `${prefix}${kind}:${id}`;
  try {
    if (active) window.localStorage.setItem(key, String(Date.now()));
    else window.localStorage.removeItem(key);
    window.dispatchEvent(new Event(changed));
    return true;
  } catch {
    return false;
  }
}

export function recentFirst(entries: Snapshot["entries"], ids: readonly string[], activity: Activity) {
  return ids.filter((id) => entries[id]?.[activity]).sort((a, b) => entries[b][activity]! - entries[a][activity]!);
}
