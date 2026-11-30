import { rememberSignInReturn } from "@/server/sign-in-return";
import { authClient } from "@/server/auth";
import { ApiError, appOrigin, errorResponse, requireOrigin, response } from "@/server/http";

export const runtime = "nodejs";

export async function POST(request: Request) {
  try {
    requireOrigin(request);
    const client = await authClient();
    const { data, error } = await client.auth.signInWithOAuth({
      provider: "google",
      options: { redirectTo: `${appOrigin()}/api/auth/callback` },
    });
    if (error || !data.url) throw new ApiError(503, "auth_unavailable", "Unable to start Google sign-in. Please try again.");
    await rememberSignInReturn(request);
    return response({ url: data.url });
  } catch (error) {
    return errorResponse(error);
  }
}
