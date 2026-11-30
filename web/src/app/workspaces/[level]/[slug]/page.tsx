import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { getCatalog, getPreview } from "@/lib/catalog";
import { PracticeWorkspaceActions, PracticeWorkspaceVisit } from "@/features/practice/practice-ui";
import Workspace from "@/features/workspace/workspace";

type Props = { params: Promise<{ level: string; slug: string }> };

export function generateStaticParams() {
  return getCatalog().filter(({ id }) => getPreview(id)).map(({ id }) => {
    const [level, slug] = id.split("/");
    return { level, slug };
  });
}

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { level, slug } = await params;
  return { title: getPreview(`${level}/${slug}`)?.challenge.title ?? "Workspace",
    robots: { index: false, follow: true }, alternates: { canonical: `/challenges/${level}/${slug}` } };
}

export default async function WorkspacePage({ params }: Props) {
  const { level, slug } = await params;
  const preview = getPreview(`${level}/${slug}`);
  if (!preview) notFound();
  const { id } = preview.challenge;
  return <>
    <PracticeWorkspaceVisit challengeId={id} />
    <Workspace key={preview.version} preview={preview} practiceActions={<PracticeWorkspaceActions challengeId={id} />} />
  </>;
}
