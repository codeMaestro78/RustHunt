import { authClient } from "@/server/auth";
import { ApiError, errorResponse, requireOrigin, response } from "@/server/http";

export const runtime = "nodejs";
export async function POST(request: Request) {
  try {
    requireOrigin(request);
    const client = await authClient();
    const { error } = await client.auth.signOut();
    if (error) throw new ApiError(503, "auth_unavailable", "Unable to sign out.");
    return response({ ok: true });
  } catch (error) {
    return errorResponse(error);
  }
}
