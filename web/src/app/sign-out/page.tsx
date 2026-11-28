"use client";

import { useEffect, useState } from "react";
import { api } from "@/features/workspace/account-draft";

const prefix = "rustforge:account-draft:";
function records() {
  const entries: Record<string, string> = {};
  for (let i = 0; i < localStorage.length; i++) {
    const key = localStorage.key(i);
    if (key?.startsWith(prefix)) entries[key] = localStorage.getItem(key) || "";
  }
  return entries;
}
export default function SignOutPage() {
  const [snapshot, setSnapshot] = useState<Record<string, string> | null>(null);
  const [exported, setExported] = useState(false);
  const [message, setMessage] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    Promise.resolve().then(() => {
      try { setSnapshot(records()); } catch { setMessage("Browser storage is unavailable; local drafts cannot be cleared safely."); }
    });
  }, []);
  function download() {
    try {
      const current = records(); setSnapshot(current);
      const url = URL.createObjectURL(new Blob([JSON.stringify(current, null, 2)], { type: "application/json" }));
      const link = document.createElement("a"); link.href = url; link.download = "rustforge-local-account-drafts.json"; link.click(); setTimeout(() => URL.revokeObjectURL(url), 1000); setExported(true);
    } catch { setMessage("Could not export local drafts. Sign-out is blocked to protect them."); }
  }
  async function signOut() {
    if (!snapshot) return;
    try {
      if (JSON.stringify(records()) !== JSON.stringify(snapshot)) { setExported(false); setSnapshot(records()); setMessage("Local drafts changed. Export them again before signing out."); return; }
      setBusy(true);
      await api("/api/auth/sign-out", "POST");
      window.dispatchEvent(new Event("rustforge-auth-changed"));
      try {
        const now = records();
        for (const [key, value] of Object.entries(snapshot)) if (now[key] === value) localStorage.removeItem(key);
        setMessage(Object.keys(records()).length ? "Signed out. Some local drafts changed during sign-out and were retained; export and clear them on this device." : "Signed out. Local account recovery drafts were cleared; anonymous preview drafts remain.");
      } catch {
        setMessage("Signed out. Browser storage could not be cleared; local drafts may remain on this device.");
      }
    } catch (error) { setMessage(error instanceof Error ? error.message : "Unable to sign out. Local drafts were retained."); }
    finally { setBusy(false); }
  }
  const count = snapshot ? Object.keys(snapshot).length : 0;
  return <main id="main" className="account-page auth-page" tabIndex={-1}>
    <div className="auth-layout">
      <header className="auth-intro">
        <p className="auth-eyebrow">Your workspace</p>
        <h1>Sign out</h1>
        <p>Review your local recovery drafts before you leave.</p>
      </header>
      <section className="auth-panel" aria-labelledby="sign-out-heading">
        <h2 id="sign-out-heading">Protect your work</h2>
        <p>Close other workspace tabs before signing out; they can create new local drafts afterward. Signing out clears all local account recovery drafts in this browser, including those from other accounts and unsynced files, journal notes and hints. Anonymous preview drafts are not cleared.</p>
        {count > 0 && <><p>{count} local account draft(s) found. Export them before clearing; keep the export private.</p><button type="button" onClick={download}>Export local account drafts</button></>}
        <p><button type="button" className="auth-submit-button" onClick={signOut} disabled={!snapshot || busy || (count > 0 && !exported)}>{busy ? "Signing out…" : "Sign out and clear account drafts"}</button></p>
        {message && <p className="auth-message" role="status">{message}</p>}
      </section>
    </div>
  </main>;
}
