import { authenticatedUser } from "@/server/auth";
import { errorResponse, requireOrigin, response } from "@/server/http";
import { cancelRun } from "@/server/run-queries";

export const runtime = "nodejs";
export async function POST(request: Request, { params }: { params: Promise<{ id: string }> }) {
  try {
    requireOrigin(request);
    const owner = await authenticatedUser();
    return response(await cancelRun(owner, (await params).id));
  } catch (error) { return errorResponse(error); }
}
