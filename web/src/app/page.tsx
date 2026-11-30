import Link from "next/link";
import { ArrowUpRight, BookOpen, TerminalSquare, Bookmark } from "lucide-react";
import { Button } from "@/components/ui/button";
import styles from "./home.module.css";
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
      <div className={styles.mast}><section className={`public-shell public-hero ${styles.hero}`}>
        <div className="public-hero-copy enter-surface">
          <p className="hero-eyebrow">A hands-on Rust debugging lab</p>
          <h1>Find the bug. <span>Understand the Rust.</span></h1>
          <p>Explore broken Rust projects, trace failures, and learn from the code. Start with a compiler error or investigate a multi-file project.</p>
          <div className="public-actions">
            <Button asChild size="lg"><Link href="/challenges">Browse challenges <ArrowUpRight aria-hidden="true" data-icon="inline-end" /></Link></Button>
            <Button asChild size="lg" variant="outline"><Link href="#practice">Try a starter</Link></Button>
          </div>
        </div>
        <div className={`public-hero-example enter-surface ${styles.example}`}>
          <p className={styles.exampleLabel}>From the diagnostics bench</p>
          {preview?.sample ? <CompilerExample preview={{
            files: preview.files.filter((file) => file.path === "src/lib.rs"),
            sample: { diagnostics: preview.sample.diagnostics },
          }} /> : null}
        </div>
      </section></div>
      <div className={styles.routebar}>
        <nav className={`public-shell ${styles.routes}`} aria-label="Practice entry points">
          <Link className={styles.route} href="/learn"><BookOpen size={19} aria-hidden="true" /><span><strong>Learning paths</strong><small>Build on what you know.</small></span></Link>
          <Link className={styles.route} href="/challenges?availability=preview"><TerminalSquare size={19} aria-hidden="true" /><span><strong>Recorded starters</strong><small>Read real Cargo diagnostics.</small></span></Link>
          <Link className={styles.route} href="/progress"><Bookmark size={19} aria-hidden="true" /><span><strong>My workspaces</strong><small>Pick up from your recent work.</small></span></Link>
        </nav>
      </div>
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
