"use client";

import { createContext, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { signInLink } from "@/lib/sign-in-return";

type Status = "checking" | "signed-in" | "signed-out" | "unavailable";
const SessionContext = createContext<Status>("checking");

export function SessionProvider({ children }: { children: ReactNode }) {
  const [status, setStatus] = useState<Status>("checking");
  const [generation, setGeneration] = useState(0);
  const lastChecked = useRef(0);

  useEffect(() => {
    const refresh = () => setGeneration((value) => value + 1);
    const refreshOnFocus = () => {
      if (Date.now() - lastChecked.current >= 30000) refresh();
    };
    window.addEventListener("rustforge-auth-changed", refresh);
    window.addEventListener("focus", refreshOnFocus);
    return () => {
      window.removeEventListener("rustforge-auth-changed", refresh);
      window.removeEventListener("focus", refreshOnFocus);
    };
  }, []);

  useEffect(() => {
    const controller = new AbortController();
    fetch("/api/auth/session", { cache: "no-store", signal: controller.signal })
      .then(async (response) => {
        if (!response.ok) throw new Error("Session check failed.");
        const data = await response.json();
        if (typeof data.signedIn !== "boolean") throw new Error("Invalid session response.");
        if (controller.signal.aborted) return;
        lastChecked.current = Date.now();
        setStatus(data.signedIn ? "signed-in" : "signed-out");
      })
      .catch(() => { if (!controller.signal.aborted) setStatus("unavailable"); });
    return () => controller.abort();
  }, [generation]);

  return <SessionContext.Provider value={status}>{children}</SessionContext.Provider>;
}

export function useSessionStatus() {
  return useContext(SessionContext);
}

export function AccountNavigation() {
  const status = useSessionStatus();
  const path = usePathname();
  if (status === "checking") return <span className="account-status">Checking sign-in...</span>;
  if (status === "signed-in") return <><span className="account-status">Signed in</span><Link href="/sign-out">Sign out</Link></>;
  return <>{status === "unavailable" && <span className="account-status">Sign-in status unavailable</span>}<Link href={signInLink(path)}>Sign in</Link></>;
}
