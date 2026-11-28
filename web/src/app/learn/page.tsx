import type { Metadata } from "next";
import Link from "next/link";
import { getCatalog } from "@/lib/catalog";
import { levels } from "@/components/public/catalog-utils";
import "../public.css";

export const metadata: Metadata = { title: "Learning paths" };

const descriptions: Record<string, string> = {
  fundamentals: "Build a foundation in ownership, borrowing, types, and Rust's compiler.",
  beginner: "Apply core concepts to small applications and their tests.",
  intermediate: "Investigate multi-module applications, data structures, and error handling.",
  advanced: "Reason about concurrent systems, async work, and interacting components.",
  expert: "Study systems programming, memory, and performance with care.",
  "bug-hunting": "Practice focused investigations across the curriculum.",
};

export default function LearnPage() {
  const catalog = getCatalog();
  return <main className="public-page public-shell public-catalog" id="main" tabIndex={-1}>
    <header className="public-page-intro">
      <p className="public-eyebrow">Learning paths</p>
      <h1>Build your debugging practice.</h1>
      <p>Choose a level that fits your experience. Each challenge lists its own prerequisites, so you can follow the path at your pace.</p>
    </header>
    <p className="learning-note">Your saved workspaces are available under My workspaces. Challenge completion is not tracked yet.</p>
    <ol className="learning-paths">
      {levels.map(([id, label], index) => {
        const challenges = catalog.filter((challenge) => challenge.level === id);
        if (!challenges.length) return null;
        const first = challenges[0];
        return <li key={id}>
          <span className="learning-number" aria-hidden="true">{String(index + 1).padStart(2, "0")}</span>
          <div><h2>{label}</h2><p>{descriptions[id]}</p><span className="public-meta">{challenges.length} challenges</span></div>
          <div className="learning-links"><Link href={`/challenges?level=${id}`}>Explore {label.toLowerCase()}</Link><Link href={`/challenges/${first.id}`}>Start: {first.title}</Link></div>
        </li>;
      })}
    </ol>
  </main>;
}
