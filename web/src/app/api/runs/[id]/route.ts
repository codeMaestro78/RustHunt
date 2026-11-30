import { authenticatedUser } from "@/server/auth";
import { errorResponse, response } from "@/server/http";
import { getRun, runCursor } from "@/server/run-queries";

export const runtime = "nodejs";
export async function GET(request: Request, { params }: { params: Promise<{ id: string }> }) {
  try {
    const owner = await authenticatedUser();
    return response(await getRun(owner, (await params).id, runCursor(new URL(request.url))));
  } catch (error) { return errorResponse(error); }
}
