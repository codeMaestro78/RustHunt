import Link from "next/link";
import { CompilerExample } from "@/components/compiler-example";
import { failureLabel, levelLabel } from "@/components/public/catalog-utils";
import { getCatalog, getPreview } from "@/lib/catalog";
import "./public.css";

export default function Home() {
  const catalog = getCatalog();
  const preview = getPreview("fundamentals/01-variables-and-mutability");
  const starters = catalog.filter((challenge) => challenge.available);

  return (
    <main className="public-page" id="main" tabIndex={-1}>
      <section className="public-shell public-hero">
        <div className="public-hero-copy">
          <p className="hero-eyebrow">A hands-on Rust debugging lab</p>
          <h1>Find the bug. Understand the Rust.</h1>
          <p>Explore broken Rust projects, trace failures, and learn from the code. Start with a compiler error or investigate a multi-file project.</p>
          <div className="public-actions">
            <Link className="public-button public-button-primary" href="/challenges">Browse challenges <span aria-hidden="true">↗</span></Link>
            <Link className="public-button" href="#practice">Try a starter</Link>
          </div>
        </div>
        <div className="public-hero-example">
          {preview?.sample ? <CompilerExample preview={{
            files: preview.files.filter((file) => file.path === "src/lib.rs"),
            sample: { diagnostics: preview.sample.diagnostics },
          }} /> : null}
        </div>
      </section>
      <section className="public-practice" id="practice">
        <div className="public-shell public-practice-grid">
          <div>
            <h2>Your first investigation</h2>
            <p>Choose a challenge, read the brief, and investigate its starter code. Run your fixes locally with Cargo; browser output is recorded for now.</p>
            <Link className="public-text-link" href="/challenges">Browse all {catalog.length} challenges <span aria-hidden="true">→</span></Link>
          </div>
          <ul className="public-starters">
            {starters.map((challenge) => (
              <li key={challenge.id}>
                <Link href={`/challenges/${challenge.id}`}>
                  <div>
                    <span className="public-meta">{levelLabel(challenge.level)} / {challenge.minutes} min</span>
                    <strong>{challenge.title}</strong>
                    <span className="public-starter-kind">{failureLabel(challenge.kind)}</span>
                  </div>
                  <span className="public-starter-link" aria-hidden="true">↗</span>
                </Link>
              </li>
            ))}
          </ul>
        </div>
      </section>
    </main>
  );
}
