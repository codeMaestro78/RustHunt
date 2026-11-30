"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { useEffect, useState } from "react";
import { recentFirst, setPractice, usePractice } from "./local-practice";
import styles from "./practice.module.css";

export type PracticeChallenge = {
  id: string;
  title: string;
  minutes: number;
  prerequisites: string[];
};

type Track = {
  id: string;
  label: string;
  description: string;
  challenges: PracticeChallenge[];
};

function workspace(id: string) {
  return `/workspaces/${id}`;
}

export function PracticeWorkspaceLink({ fallback, challengeIds }: { fallback: string; challengeIds: string[] }) {
  const { entries } = usePractice();
  const latest = recentFirst(entries, challengeIds, "opened")[0];
  const href = latest ? workspace(latest) : fallback;
  const currentPath = usePathname();
  return <Link href={href} aria-current={currentPath === href ? "page" : undefined}>Workspace</Link>;
}

export function PracticeWorkspaceVisit({ challengeId }: { challengeId: string }) {
  useEffect(() => { setPractice(challengeId, "opened"); }, [challengeId]);
  return null;
}

export function PracticeWorkspaceActions({ challengeId }: { challengeId: string }) {
  const { entries, storage } = usePractice();
  const [feedback, setFeedback] = useState("");
  const entry = entries[challengeId];
  const bookmarked = Boolean(entry?.bookmarked);
  const practiced = Boolean(entry?.practiced);

  function update(activity: "bookmarked" | "practiced", active: boolean) {
    const success = setPractice(challengeId, activity, active);
    setFeedback(!success ? "Your browser could not save this change."
      : activity === "bookmarked" ? (active ? "Saved for later." : "Removed from saved challenges.")
      : active ? "Marked as practiced on this device." : "Practice mark removed.");
  }

  return <section className={styles.actions} aria-label="Practice progress">
    <div>
      <button type="button" aria-pressed={bookmarked} onClick={() => update("bookmarked", !bookmarked)}><span aria-hidden="true">{bookmarked ? "✓ " : ""}</span>Save for later</button>
      <button type="button" aria-pressed={practiced} onClick={() => update("practiced", !practiced)}><span aria-hidden="true">{practiced ? "✓ " : ""}</span>Mark practiced</button>
    </div>
    <p>{storage === "unavailable" ? "Browser storage is unavailable."
      : "Practice marks are self-reported and stay in this browser."}</p>
    <span aria-live="polite">{feedback}</span>
  </section>;
}

export function LearningPaths({ tracks }: { tracks: Track[] }) {
  const { entries, storage } = usePractice();
  const titles = new Map(tracks.flatMap((track) => track.challenges.map(({ id, title }) => [id, title] as const)));
  const missingPrerequisites = (challenge: PracticeChallenge) =>
    challenge.prerequisites.filter((id) => !entries[id]?.practiced);
  return <>
    <p className={styles.note}>{storage === "unavailable"
      ? "Browser storage is unavailable. You can still open every challenge."
      : "When you finish an investigation, mark it as practiced in its workspace. Progress stays in this browser."}</p>
    <ol className={styles.tracks}>
      {tracks.map(({ id, label, description, challenges }) => {
        const finished = challenges.filter((challenge) => entries[challenge.id]?.practiced).length;
        const incomplete = challenges.filter((challenge) => !entries[challenge.id]?.practiced);
        const resume = recentFirst(entries, incomplete.map((challenge) => challenge.id), "opened")[0];
        const resumed = incomplete.find((challenge) => challenge.id === resume);
        const next = incomplete.find((challenge) => missingPrerequisites(challenge).length === 0);
        const target = resumed ?? next ?? incomplete[0];
        const blocked = Boolean(target && !resumed && !next);
        return <li key={id}>
          <div>
            <h2>{label}</h2>
            <p>{description}</p>
            <span>{challenges.length} challenges · {finished} practiced</span>
            <progress value={finished} max={challenges.length} aria-label={`${label} practice progress`} />
          </div>
          <div>
            <Link href={`/challenges?level=${id}`}>Explore {label.toLowerCase()}</Link>
            {target && <Link href={blocked || (!resumed && finished === 0) ? `/challenges/${target.id}` : workspace(target.id)}>
              {resumed ? "Resume" : blocked ? "Review prerequisites" : finished === 0 ? "Start" : "Next"}: {target.title}
            </Link>}
            {!target && <span>Path practiced</span>}
          </div>
          <details>
            <summary>View path challenges</summary>
            <ol>
              {challenges.map((challenge) => {
                const missing = missingPrerequisites(challenge);
                const status = entries[challenge.id]?.practiced ? "Practiced"
                  : missing.length ? `Prerequisites: ${missing.map((id) => titles.get(id) ?? id).join(", ")}`
                  : entries[challenge.id]?.opened ? "Opened" : "Ready";
                return <li key={challenge.id}><Link href={`/challenges/${challenge.id}`}>{challenge.title}</Link>
                  <span>{status}</span></li>;
              })}
            </ol>
          </details>
        </li>;
      })}
    </ol>
  </>;
}

export function BrowserPractice({ challenges }: { challenges: PracticeChallenge[] }) {
  const { entries, storage } = usePractice();
  const ids = challenges.map((challenge) => challenge.id);
  const byId = new Map(challenges.map((challenge) => [challenge.id, challenge]));
  const groups = [
    { label: "Recently opened", ids: recentFirst(entries, ids, "opened").slice(0, 6) },
    { label: "Saved for later", ids: recentFirst(entries, ids, "bookmarked") },
    { label: "Marked practiced", ids: recentFirst(entries, ids, "practiced") },
  ];

  return <section className={styles.history} aria-labelledby="browser-practice-heading">
    <h2 id="browser-practice-heading">Browser practice</h2>
    <p>Find recent challenges, bookmarks, and self-reported practice on this device.</p>
    {storage === "checking" ? <p>Loading browser practice…</p>
      : storage === "unavailable" ? <p>Browser storage is unavailable.</p>
      : groups.every(({ ids }) => !ids.length) ? <p><Link href="/learn">Choose a learning path</Link> to start an investigation.</p>
      : groups.filter(({ ids }) => ids.length).map(({ label, ids }) => <div key={label}>
        <h3>{label}</h3>
        <ul>
          {ids.map((id) => <li key={id}><Link href={workspace(id)}>{byId.get(id)!.title}</Link><span>{byId.get(id)!.minutes} min</span></li>)}
        </ul>
      </div>)}
  </section>;
}
