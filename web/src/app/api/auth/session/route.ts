import { authenticatedUser } from "@/server/auth";
import { ApiError, errorResponse, response } from "@/server/http";

export const runtime = "nodejs";

export async function GET() {
  try {
    await authenticatedUser();
    return response({ signedIn: true });
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) return response({ signedIn: false });
    return errorResponse(error);
  }
}
