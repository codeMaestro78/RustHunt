import "server-only";
import { createServerClient } from "@supabase/ssr";
import { isAuthRetryableFetchError } from "@supabase/supabase-js";
import { cookies } from "next/headers";
import { ApiError, appOrigin } from "./http";

export async function authClient() {
  const url = process.env.NEXT_PUBLIC_SUPABASE_URL;
  const key = process.env.NEXT_PUBLIC_SUPABASE_ANON_KEY;
  if (!url || !key) throw new ApiError(503, "configuration_error", "Service is not configured.");
  let endpoint: URL;
  try {
    endpoint = new URL(url);
    if (endpoint.protocol !== "https:" && !(endpoint.protocol === "http:" &&
      ["localhost", "127.0.0.1", "[::1]"].includes(endpoint.hostname))) throw new Error();
  } catch {
    throw new ApiError(503, "configuration_error", "Service is not configured.");
  }
  const store = await cookies();
  const secure = appOrigin().startsWith("https:");
  return createServerClient(url, key, {
    cookieOptions: { httpOnly: true, secure, sameSite: "lax", path: "/" },
    cookies: {
      getAll: () => store.getAll(),
      setAll: (updates) => {
        for (const { name, value, options } of updates) store.set(name, value, { ...options, httpOnly: true, secure, sameSite: "lax", path: "/" });
      },
    },
  });
}

export async function authenticatedUser(): Promise<string> {
  const client = await authClient();
  const { data, error } = await client.auth.getUser();
  if (error && (isAuthRetryableFetchError(error) || (error.status !== undefined && error.status >= 500))) {
    throw new ApiError(503, "auth_unavailable", "Authentication service unavailable.");
  }
  if (error || !data.user) throw new ApiError(401, "unauthenticated", "Sign in is required.");
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(data.user.id)) {
    throw new ApiError(401, "unauthenticated", "Sign in is required.");
  }
  return data.user.id;
}
