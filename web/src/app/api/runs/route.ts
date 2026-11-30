import { authenticatedUser } from "@/server/auth";
import { ApiError, errorResponse, exactKeys, object, readJson, requireOrigin } from "@/server/http";

export const runtime = "nodejs";
const uuid = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** The worker gate and admission controls must be qualified before jobs are accepted. */
export async function POST(request: Request) {
  try {
    requireOrigin(request);
    await authenticatedUser();
    const value = await readJson(request, 4096);
    if (!object(value)) throw new ApiError(400, "invalid_input", "Expected an object.");
    exactKeys(value, ["workspaceId", "revisionId", "action", "requestKey"]);
    if (typeof value.workspaceId !== "string" || !uuid.test(value.workspaceId) ||
        typeof value.revisionId !== "string" || !uuid.test(value.revisionId) ||
        (value.action !== "check" && value.action !== "test") ||
        typeof value.requestKey !== "string" || !uuid.test(value.requestKey)) {
      throw new ApiError(400, "invalid_input", "Invalid run request.");
    }
    // No feature flag can enable admission while worker recovery is unqualified.
    throw new ApiError(503, "execution_unavailable", "Code execution is not available yet. Your workspace is unchanged.");
  } catch (error) {
    return errorResponse(error);
  }
}
