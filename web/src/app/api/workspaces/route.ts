import { authenticatedUser } from "@/server/auth";
import { ApiError, errorResponse, readJson, requireOrigin, response } from "@/server/http";
import { createWorkspace, listWorkspaces } from "@/server/workspaces";

export const runtime = "nodejs";
export async function GET(request: Request) {
  try {
    const owner = await authenticatedUser();
    const params = new URL(request.url).searchParams;
    if ([...params.keys()].some((key) => key !== "cursor") || params.getAll("cursor").length > 1) {
      throw new ApiError(400, "invalid_input", "Invalid workspace cursor.");
    }
    return response(await listWorkspaces(owner, params.get("cursor")));
  } catch (error) {
    return errorResponse(error);
  }
}

export async function POST(request: Request) {
  try {
    requireOrigin(request);
    const owner = await authenticatedUser();
    return response({ workspace: await createWorkspace(owner, await readJson(request)) }, 201);
  } catch (error) {
    return errorResponse(error);
  }
}
