import { getPreview } from "@/lib/catalog";

export async function GET(_request: Request, { params }: { params: Promise<{ level: string; slug: string }> }) {
  const { level, slug } = await params;
  const preview = getPreview(`${level}/${slug}`);
  if (!preview) return Response.json({ error: { message: "Challenge workspace not found." } }, { status: 404 });
  return Response.json({ preview }, { headers: { "Cache-Control": "no-store" } });
}
