"use client";

import { useState } from "react";
import { api } from "@/features/workspace/account-draft";

function signInEndpoint(method: "google" | "sign-in") {
  const next = new URLSearchParams(window.location.search).getAll("next");
  return `/api/auth/${method}${next.length === 1 ? `?next=${encodeURIComponent(next[0])}` : ""}`;
}

export default function SignInPage() {
  const [email, setEmail] = useState("");
  const [pending, setPending] = useState<"google" | "email" | null>(null);
  const busy = pending !== null;
  const [message, setMessage] = useState("");
  const [failed, setFailed] = useState(false);
  async function googleSignIn() {
    setPending("google"); setMessage(""); setFailed(false);
    try {
      const result = await api(signInEndpoint("google"), "POST", {}) as { url?: unknown };
      if (typeof result.url !== "string") throw new Error("Unable to start Google sign-in. Please try again.");
      const target = new URL(result.url);
      const allowedOrigin = process.env.NEXT_PUBLIC_SUPABASE_URL;
      if (!allowedOrigin || target.origin !== new URL(allowedOrigin).origin || target.pathname !== "/auth/v1/authorize") {
        throw new Error("Unable to start Google sign-in. Please try again.");
      }
      window.location.assign(target.href);
    } catch (error) {
      setFailed(true); setMessage(error instanceof Error ? error.message : "Unable to connect. Please try again.");
      setPending(null);
    }
  }
  async function submit(event: React.FormEvent) {
    event.preventDefault(); setPending("email"); setMessage(""); setFailed(false);
    try { await api(signInEndpoint("sign-in"), "POST", { email }); setMessage("Check your email for the sign-in link. Open it in this same browser."); }
    catch (error) { setFailed(true); setMessage(error instanceof Error ? error.message : "Unable to connect. Please try again."); }
    finally { setPending(null); }
  }
  return <main id="main" className="account-page auth-page" tabIndex={-1}>
    <div className="auth-layout">
      <header className="auth-intro">
        <p className="auth-eyebrow">Your workspace</p>
        <h1>Sign in to Rust Hunt</h1>
        <p>Pick up where you left off. Your saved workspaces stay connected to your account.</p>
      </header>
      <section className="auth-panel" aria-label="Sign-in options">
        <h2>Continue your investigation</h2>
        <p>Sign in or create an account to save your work.</p>
        <button className="auth-google-button" type="button" onClick={googleSignIn} disabled={busy}>{pending === "google" ? "Connecting to Google…" : "Continue with Google"}</button>
        <div className="auth-divider"><span>Or use email</span></div>
        <form onSubmit={submit} className="account-form">
          <label htmlFor="email">Email address</label>
          <input id="email" type="email" autoComplete="email" required value={email} onChange={(e) => setEmail(e.currentTarget.value)} aria-describedby="email-help" />
          <p id="email-help" className="auth-help">Open the sign-in link in the same browser that requested it.</p>
          <button className="auth-submit-button" disabled={busy}>{pending === "email" ? "Sending…" : "Send sign-in link"}</button>
        </form>
        {message && <p className="auth-message" role={failed ? "alert" : "status"}>{message}</p>}
      </section>
    </div>
  </main>;
}
