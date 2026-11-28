import { authenticatedUser } from "@/server/auth";
import { errorResponse, requireOrigin } from "@/server/http";
import { startInterview } from "@/server/interviews";

export const runtime = "nodejs";
export async function POST(request: Request, { params }: { params: Promise<{ id: string }> }) {
  try {
    requireOrigin(request);
    const owner = await authenticatedUser();
    await startInterview(owner, (await params).id);
  } catch (error) { return errorResponse(error); }
}
