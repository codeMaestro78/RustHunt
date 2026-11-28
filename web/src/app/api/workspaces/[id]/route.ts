import { authenticatedUser } from "@/server/auth";
import { errorResponse, response } from "@/server/http";
import { getWorkspace } from "@/server/workspaces";

export const runtime = "nodejs";
export async function GET(_request: Request, { params }: { params: Promise<{ id: string }> }) {
  try {
    const owner = await authenticatedUser();
    return response({ workspace: await getWorkspace(owner, (await params).id) });
  } catch (error) {
    return errorResponse(error);
  }
}
