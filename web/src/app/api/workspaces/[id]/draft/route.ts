import { authenticatedUser } from "@/server/auth";
import { errorResponse, readJson, requireOrigin, response } from "@/server/http";
import { saveWorkspace } from "@/server/workspaces";

export const runtime = "nodejs";
export async function PUT(request: Request, { params }: { params: Promise<{ id: string }> }) {
  try {
    requireOrigin(request);
    const owner = await authenticatedUser();
    return response({ workspace: await saveWorkspace(owner, (await params).id, await readJson(request)) });
  } catch (error) {
    return errorResponse(error);
  }
}
