import Link from "next/link";
import { notFound } from "next/navigation";
import { ChallengeBrief } from "@/components/public/challenge-brief";
import { failureLabel, levelLabel } from "@/components/public/catalog-utils";
import { getCatalog, getChallenge, getPreview } from "@/lib/catalog";
import "../../../public.css";

type Params = Promise<{ level: string; slug: string }>;

export function generateStaticParams() {
  const catalog = getCatalog();
  return catalog.map((challenge) => {
    const [level, slug] = challenge.id.split("/");
    return { level, slug };
  });
}

export async function generateMetadata({ params }: { params: Params }) {
  const { level, slug } = await params;
  const challenge = getChallenge(`${level}/${slug}`);
  return challenge ? {
    title: challenge.title,
    description: `${challenge.objectives[0]} ${levelLabel(challenge.level)} Rust debugging practice · ${challenge.minutes} min.`,
    alternates: { canonical: `/challenges/${challenge.id}` },
  } : {};
}

export default async function ChallengeDetail({ params }: { params: Params }) {
  const { level, slug } = await params;
  const id = `${level}/${slug}`;
  const challenge = getChallenge(id);
  if (!challenge) notFound();
  const preview = getPreview(id);
  const catalog = getCatalog();
  const prerequisites = catalog.filter((item) => challenge.prerequisites.includes(item.id));

  return (
    <main className="public-page public-shell challenge-detail" id="main" tabIndex={-1}>
      <nav aria-label="Breadcrumb" className="challenge-breadcrumb">
        <Link href="/challenges">Challenges</Link><span aria-hidden="true">/</span><span>{levelLabel(level)}</span>
      </nav>
      <header className="public-page-intro">
        <p className="public-eyebrow">{levelLabel(level)} / Investigation</p>
        <h1>{challenge.title}</h1>
        <p className="public-meta">{challenge.minutes} min / {failureLabel(challenge.kind)}</p>
        {preview ? (
          <Link className="public-button public-button-primary challenge-open" href={`/workspaces/${challenge.id}`}>
            Open workspace <span aria-hidden="true">↗</span>
          </Link>
        ) : null}
      </header>
      <div className="challenge-detail-grid">
        <ChallengeBrief markdown={challenge.brief} />
        <aside className="challenge-workflow" aria-label="Challenge workflow">
          {preview ? (
            <>
              <h2>Practice in your browser</h2>
              <p>{preview.sample
                ? "Explore and edit the source files, then inspect recorded output from the original starter. Browser execution is not available yet."
                : "Explore and edit the source files. Browser execution is not available yet."}</p>
            </>
          ) : null}
          <h2>Practice with Cargo</h2>
          <p>From the RustForge repository, run:</p>
          <pre><code>{`cargo run --locked -p rustforge -- start ${id}\ncargo run --locked -p rustforge -- test ${id}`}</code></pre>
          {prerequisites.length > 0 ? (
            <>
              <h2>Prerequisites</h2>
              <ul>
                {prerequisites.map((item) => <li key={item.id}><Link href={`/challenges/${item.id}`}>{item.title}</Link></li>)}
              </ul>
            </>
          ) : null}
        </aside>
      </div>
    </main>
  );
}
