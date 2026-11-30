import { consumeSignInReturn } from "@/server/sign-in-return";
import { authClient } from "@/server/auth";
import { ApiError, appOrigin, errorResponse } from "@/server/http";

export const runtime = "nodejs";
export async function GET(request: Request) {
  try {
    const url = new URL(request.url);
    const codes = url.searchParams.getAll("code");
    if (codes.length !== 1 || !codes[0] || codes[0].length > 4096) {
      throw new ApiError(400, "invalid_input", "Invalid sign-in callback.");
    }
    const client = await authClient();
    const { error } = await client.auth.exchangeCodeForSession(codes[0]);
    if (error) throw new ApiError(401, "invalid_session", "Sign-in link is invalid or expired.");
    const target = await consumeSignInReturn();
    return new Response(null, {
      status: 303,
      headers: { Location: `${appOrigin()}${target}`, "Cache-Control": "private, no-store", "Referrer-Policy": "no-referrer" },
    });
  } catch (error) {
    return errorResponse(error);
  }
}
