import "server-only";
import { cookies } from "next/headers";
import { signInReturn } from "@/lib/sign-in-return";
import { appOrigin } from "./http";

const name = "rusthunt-sign-in-return";
const callback = "/api/auth/callback";

export async function rememberSignInReturn(request: Request) {
  const requested = new URL(request.url).searchParams.getAll("next");
  (await cookies()).set(name, signInReturn(requested.length === 1 ? requested[0] : null), {
    httpOnly: true, sameSite: "lax", secure: appOrigin().startsWith("https:"),
    path: callback, maxAge: 600,
  });
}

export async function consumeSignInReturn() {
  const store = await cookies();
  const target = signInReturn(store.get(name)?.value);
  store.set(name, "", { path: callback, maxAge: 0, httpOnly: true, sameSite: "lax", secure: appOrigin().startsWith("https:") });
  return target;
}
