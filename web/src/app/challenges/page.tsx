import Link from "next/link";
import { failureLabel, levelLabel, levels } from "@/components/public/catalog-utils";
import { getCatalog } from "@/lib/catalog";
import "../public.css";

type SearchParams = Record<string, string | string[] | undefined>;

function first(value: SearchParams[string]) {
  return (Array.isArray(value) ? value[0] : value) ?? "";
}

export default async function Catalog({ searchParams }: { searchParams: Promise<SearchParams> }) {
  const params = await searchParams;
  const query = first(params.q).trim().slice(0, 160);
  const level = first(params.level);
  const kind = first(params.kind);
  const time = first(params.time);
  const availability = first(params.availability);
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const catalog = getCatalog();
  const challenges = catalog.filter((challenge) => {
    const search = [challenge.title, challenge.id, ...challenge.concepts, ...challenge.objectives].join(" ").toLowerCase();
    return words.every((word) => search.includes(word))
      && (!level || challenge.level === level)
      && (!kind || challenge.kind === kind)
      && (!time || (time === "30" && challenge.minutes <= 30)
        || (time === "60" && challenge.minutes > 30 && challenge.minutes <= 60)
        || (time === "over-60" && challenge.minutes > 60))
      && (!availability || (availability === "preview" && challenge.available)
        || (availability === "local" && !challenge.available));
  });

  return (
    <main className="public-page public-shell public-catalog" id="main" tabIndex={-1}>
      <header className="public-page-intro">
        <p className="public-eyebrow">The challenge index</p>
        <h1>Find your next bug.</h1>
        <p>Choose an investigation across Rust fundamentals, multi-file projects, and debugging labs.</p>
      </header>
      <form className="catalog-filter" action="/challenges">
        <label className="catalog-search">Search<input name="q" type="search" defaultValue={query} placeholder="Try borrowing or Cargo" maxLength={160} /></label>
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
          <option value="preview">Recorded starter</option>
          <option value="local">Without recording</option>
        </select></label>
        <button className="public-button public-button-primary" type="submit">Apply filters</button>
      </form>
      <div className="catalog-results" id="challenge-results">
        <p>{challenges.length} {challenges.length === 1 ? "challenge" : "challenges"}</p>
        {query || level || kind || time || availability ? <Link className="public-text-link" href="/challenges">Clear filters</Link> : null}
      </div>
      {challenges.length > 0 ? (
        <ul className="catalog-index" aria-label="Challenges">
          {challenges.map((challenge) => (
            <li key={challenge.id}>
              <Link href={`/challenges/${challenge.id}`}>
                <div className="catalog-index-title">
                  <strong>{challenge.title}</strong>
                  <span>{challenge.concepts.slice(0, 3).join(" / ")}</span>
                </div>
                <span className="catalog-level">{levelLabel(challenge.level)}</span>
                <span className="catalog-kind">{failureLabel(challenge.kind)}</span>
                <span className="public-meta">{challenge.minutes} min</span>
                <span className={challenge.available ? "catalog-availability available" : "catalog-availability"}>
                  {challenge.executionAvailable ? "Live execution" : challenge.available ? "Recorded starter" : challenge.workspaceAvailable ? "Editor only" : "Local Cargo"}
                </span>
                <span className="catalog-arrow" aria-hidden="true">↗</span>
              </Link>
            </li>
          ))}
        </ul>
      ) : <p className="catalog-empty">No challenges match these filters. Try a broader search or clear the filters.</p>}
    </main>
  );
}
