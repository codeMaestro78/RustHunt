import { authenticatedUser } from "@/server/auth";
import { errorResponse, response } from "@/server/http";
import { recoverRun } from "@/server/run-queries";

export const runtime = "nodejs";
export async function GET(_request: Request, { params }: { params: Promise<{ id: string }> }) {
  try {
    const owner = await authenticatedUser();
    return response({ run: await recoverRun(owner, (await params).id) });
  } catch (error) { return errorResponse(error); }
}
