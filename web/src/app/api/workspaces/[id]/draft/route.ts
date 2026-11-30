import { authenticatedUser } from "@/server/auth";
import { errorResponse, readJson, requireOrigin, response } from "@/server/http";
import { saveWorkspace } from "@/server/workspaces";

export const runtime = "nodejs";

// Escaping can expand each decoded byte of the 256 KiB overlay and 64 KiB
// journal to six JSON bytes. Include space for the surrounding object.
const draftRequestLimit = 2 * 1024 * 1024;
export async function PUT(request: Request, { params }: { params: Promise<{ id: string }> }) {
  try {
    requireOrigin(request);
    const owner = await authenticatedUser();
    return response({ workspace: await saveWorkspace(owner, (await params).id, await readJson(request, draftRequestLimit)) });
  } catch (error) {
    return errorResponse(error);
  }
}
