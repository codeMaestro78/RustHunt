import type { Metadata } from "next";
import { getCatalog } from "@/lib/catalog";
import { levels } from "@/components/public/catalog-utils";
import { LearningPaths } from "@/features/practice/practice-ui";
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
  const tracks = levels.flatMap(([id, label]) => {
    const challenges = catalog.filter((challenge) => challenge.level === id && challenge.workspaceAvailable)
      .map(({ id, title, minutes, prerequisites }) => ({ id, title, minutes, prerequisites }));
    return challenges.length ? [{ id, label, description: descriptions[id], challenges }] : [];
  });

  return <main className="public-page public-shell public-catalog" id="main" tabIndex={-1}>
    <header className="public-page-intro enter-surface">
      <p className="public-eyebrow">Learning paths</p>
      <h1>Build your debugging practice.</h1>
      <p>Choose a level. Each path suggests a challenge based on what you have practiced and its prerequisites.</p>
    </header>
    <LearningPaths tracks={tracks} />
  </main>;
}
