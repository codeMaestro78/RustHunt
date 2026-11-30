import { createHmac } from "node:crypto";
import { database } from "@/server/db";
import { rememberSignInReturn } from "@/server/sign-in-return";
import { authClient } from "@/server/auth";
import { ApiError, appOrigin, errorResponse, exactKeys, object, readJson, requireOrigin, response } from "@/server/http";

export const runtime = "nodejs";
export async function POST(request: Request) {
  try {
    requireOrigin(request);
    const body = await readJson(request, 4096);
    if (!object(body)) throw new ApiError(400, "invalid_input", "Expected an object.");
    exactKeys(body, ["email"]);
    if (typeof body.email !== "string" || body.email.length > 254 ||
      !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(body.email)) {
      throw new ApiError(400, "invalid_input", "Invalid email address.");
    }
    const secret = process.env.RUSTFORGE_OTP_RATE_SECRET;
    if (!secret || !/^[a-f0-9]{64}$/.test(secret)) {
      throw new ApiError(503, "auth_unavailable", "Unable to send sign-in link.");
    }
    const client = await authClient();
    const digest = createHmac("sha256", Buffer.from(secret, "hex")).update(body.email.toLowerCase()).digest("hex");
    const slots = await database().query<{ allowed: boolean }>(
      "SELECT rustforge_private.take_otp_slot($1) AS allowed", [digest],
    );
    if (!slots.rows[0]?.allowed) {
      throw new ApiError(429, "sign_in_limit", "Too many sign-in requests. Try again in 15 minutes.");
    }
    const { error } = await client.auth.signInWithOtp({
      email: body.email,
      options: { emailRedirectTo: `${appOrigin()}/api/auth/callback` },
    });
    if (error?.status === 429) {
      throw new ApiError(429, "sign_in_provider_limit", "The sign-in provider is limiting requests. Wait before requesting another link.");
    }
    if (error) throw new ApiError(503, "auth_unavailable", "Unable to send sign-in link.");
    await rememberSignInReturn(request);
    return response({ ok: true });
  } catch (error) {
    return errorResponse(error);
  }
}
