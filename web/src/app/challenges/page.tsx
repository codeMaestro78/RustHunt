import type { Metadata } from "next";
import Link from "next/link";
import { ArrowUpRight, Search, SlidersHorizontal } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { failureLabel, levelLabel, levels } from "@/components/public/catalog-utils";
import { getCatalog } from "@/lib/catalog";
import "../public.css";
import styles from "./catalog.module.css";

export const metadata: Metadata = {
  title: "Rust debugging challenges",
  description: "Find Rust debugging exercises by level, topic, and starter behavior.",
  alternates: { canonical: "/challenges" },
};

type SearchParams = Record<string, string | string[] | undefined>;

function first(value: SearchParams[string]) {
  return (Array.isArray(value) ? value[0] : value) ?? "";
}

function known(value: SearchParams[string], options: readonly string[]) {
  const candidate = first(value);
  return options.includes(candidate) ? candidate : "";
}

const availabilityOptions = {
  browser: "Browser editor",
  preview: "Recorded starter",
  live: "Live execution",
  cargo: "Local Cargo only",
  local: "Without recording",
};

export default async function Catalog({ searchParams }: { searchParams: Promise<SearchParams> }) {
  const params = await searchParams;
  const query = first(params.q).trim().slice(0, 160);
  const catalog = getCatalog();
  const topics = new Map(catalog.flatMap(({ concepts }) => concepts.map((concept) => [concept.toLowerCase(), concept] as const)));
  const topic = first(params.topic).trim().toLowerCase();
  const filters = {
    q: query,
    level: known(params.level, levels.map(([id]) => id)),
    kind: known(params.kind, ["compiler", "tests"]),
    time: known(params.time, ["30", "60", "over-60"]),
    availability: known(params.availability, Object.keys(availabilityOptions)),
    topic: topics.has(topic) ? topic : "",
  };
  const { level, kind, time, availability } = filters;
  const hasFilters = Object.values(filters).some(Boolean);
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const challenges = catalog.filter((challenge) => {
    const search = [challenge.title, challenge.id, ...challenge.concepts, ...challenge.objectives].join(" ").toLowerCase();
    return words.every((word) => search.includes(word))
      && (!level || challenge.level === level)
      && (!kind || challenge.kind === kind)
      && (!filters.topic || challenge.concepts.some((concept) => concept.toLowerCase() === filters.topic))
      && (!time || (time === "30" && challenge.minutes <= 30)
        || (time === "60" && challenge.minutes > 30 && challenge.minutes <= 60)
        || (time === "over-60" && challenge.minutes > 60))
      && (!availability || (availability === "browser" && challenge.workspaceAvailable)
        || (availability === "preview" && challenge.available)
        || (availability === "live" && challenge.executionAvailable)
        || (availability === "cargo" && !challenge.workspaceAvailable)
        || (availability === "local" && !challenge.available));
  });

  function topicHref(concept: string) {
    const search = new URLSearchParams(Object.entries({ ...filters, topic: concept.toLowerCase() }).filter(([, value]) => value));
    return `/challenges?${search}`;
  }

  return (
    <main className="public-page public-shell public-catalog" id="main" tabIndex={-1}>
      <header className="public-page-intro enter-surface">
        <p className="public-eyebrow">The challenge index</p>
        <h1>Find your next bug.</h1>
        <p>Choose an investigation across Rust fundamentals, multi-file projects, and debugging labs.</p>
      </header>
      <form className={`catalog-filter ${styles.filters}`} action="/challenges">
        <label className="catalog-search">Search<span className={styles.searchControl}><Search size={17} aria-hidden="true" />
          <Input name="q" type="search" defaultValue={query} placeholder="Try borrowing or Cargo" maxLength={160} /></span></label>
        <label className={styles.topicFilter}>Topic<select name="topic" defaultValue={filters.topic}>
          <option value="">Any topic</option>
          {[...topics].sort(([, a], [, b]) => a.localeCompare(b)).map(([value, label]) => <option key={value} value={value}>{label}</option>)}
        </select></label>
        <label>Level<select name="level" defaultValue={level}>
          <option value="">Any level</option>
          {levels.map(([id, name]) => <option key={id} value={id}>{name}</option>)}
        </select></label>
        <label>Starter<select name="kind" defaultValue={kind}>
          <option value="">Any outcome</option>
          <option value="compiler">Compiler error</option>
          <option value="tests">Failing tests</option>
        </select></label>
        <label>Duration<select name="time" defaultValue={time}>
          <option value="">Any duration</option>
          <option value="30">Up to 30 min</option>
          <option value="60">31–60 min</option>
          <option value="over-60">Over 60 min</option>
        </select></label>
        <label>Availability<select name="availability" defaultValue={availability}>
          <option value="">Any availability</option>
          {Object.entries(availabilityOptions).filter(([value]) => value !== "local" || availability === "local").map(([value, label]) => <option key={value} value={value}>{label}</option>)}
        </select></label>
        <Button size="lg" type="submit"><SlidersHorizontal aria-hidden="true" data-icon="inline-start" />Apply filters</Button>
      </form>
      <div className="catalog-results" id="challenge-results">
        <p aria-live="polite">{challenges.length} {challenges.length === 1 ? "challenge" : "challenges"}{hasFilters ? " found" : ""}</p>
        {hasFilters ? <Link className="public-text-link" href="/challenges">Clear filters</Link> : null}
      </div>
      {challenges.length > 0 ? (
        <ul className={`catalog-index ${styles.results}`} aria-label="Challenges">
          {challenges.map((challenge) => (
            <li key={challenge.id}>
              <Link href={`/challenges/${challenge.id}`}>
                <div className="catalog-index-title">
                  <strong>{challenge.title}</strong>
                </div>
                <Badge className="catalog-level" variant="secondary">{levelLabel(challenge.level)}</Badge>
                <span className="catalog-kind">{failureLabel(challenge.kind)}</span>
                <span className="public-meta">{challenge.minutes} min</span>
                <span className={challenge.available ? "catalog-availability available" : "catalog-availability"}>
                  {challenge.executionAvailable ? "Live execution" : challenge.available ? "Recorded starter" : challenge.workspaceAvailable ? "Browser editor" : "Local Cargo"}
                </span>
                <span className="catalog-arrow" aria-hidden="true"><ArrowUpRight size={17} /></span>
              </Link>
              {challenge.concepts.length > 0 && <div className={styles.topics}>
                {challenge.concepts.slice(0, 3).map((concept) => (
                  <Link key={concept} className={styles.topic} href={topicHref(concept)} prefetch={false}
                    aria-current={filters.topic === concept.toLowerCase() ? "true" : undefined}>{concept}</Link>
                ))}
              </div>}
            </li>
          ))}
        </ul>
      ) : <p className="catalog-empty">{availability === "live" && !catalog.some((challenge) => challenge.executionAvailable)
        ? <>Live execution is unavailable. <Link className="public-text-link" href="/challenges?availability=browser">Browse challenges with a browser editor</Link>.</>
        : "No challenges match these filters. Try a broader search or clear the filters."}</p>}
    </main>
  );
}
