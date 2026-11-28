"use client";

import { useState } from "react";
import { api } from "@/features/workspace/account-draft";

export default function SignInPage() {
  const [email, setEmail] = useState("");
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");
  const [failed, setFailed] = useState(false);
  async function googleSignIn() {
    setBusy(true); setMessage(""); setFailed(false);
    try {
      const result = await api("/api/auth/google", "POST", {}) as { url: string };
      window.location.assign(result.url);
    } catch (error) {
      setFailed(true); setMessage(error instanceof Error ? error.message : "Unable to connect. Please try again.");
      setBusy(false);
    }
  }
  async function submit(event: React.FormEvent) {
    event.preventDefault(); setBusy(true); setMessage(""); setFailed(false);
    try { await api("/api/auth/sign-in", "POST", { email }); setMessage("Check your email for the sign-in link. Open it in this same browser."); }
    catch (error) { setFailed(true); setMessage(error instanceof Error ? error.message : "Unable to connect. Please try again."); }
    finally { setBusy(false); }
  }
  return <main id="main" className="account-page" tabIndex={-1}><h1>Sign in</h1><p>Continue with Google, or request an email sign-in link.</p>
    <button type="button" onClick={googleSignIn} disabled={busy}>{busy ? "Please wait…" : "Continue with Google"}</button>
    <p>For email sign-in, open the link in the same browser that requested it.</p>
    <form onSubmit={submit} className="account-form"><label htmlFor="email">Email address</label><input id="email" type="email" autoComplete="email" required value={email} onChange={(e) => setEmail(e.currentTarget.value)} /><button disabled={busy}>{busy ? "Sending…" : "Send sign-in link"}</button></form>
    {message && <p role={failed ? "alert" : "status"}>{message}</p>}</main>;
}
