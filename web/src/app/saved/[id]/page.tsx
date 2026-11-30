import type { Metadata } from "next";

export const metadata: Metadata = { title: "Saved workspace", robots: { index: false, follow: false } };

import SavedWorkspace from "@/features/workspace/saved-workspace";

export default async function SavedPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  return <SavedWorkspace key={id} id={id} />;
}
