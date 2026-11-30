import type { Metadata } from "next";
import { publicOrigin } from "@/lib/public-origin";
import Link from "next/link";
import { SiteNavLink } from "@/components/public/site-nav-link";
import { AccountNavigation, SessionProvider } from "@/features/auth/session";
import { PracticeWorkspaceLink } from "@/features/practice/practice-ui";
import { getCatalog } from "@/lib/catalog";
import "@fontsource-variable/instrument-sans";
import "@fontsource/ibm-plex-mono/400.css";
import "@fontsource/ibm-plex-mono/500.css";
import "./globals.css";

export const metadata: Metadata = {
  metadataBase: new URL(publicOrigin),
  title: { default: "Rust Hunt — Learn Rust by debugging it", template: "%s | Rust Hunt" },
  description: "Read, reproduce, and debug real Rust projects.",
};

const workspaceIds = getCatalog().filter(({ workspaceAvailable }) => workspaceAvailable).map(({ id }) => id);

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>
        <SessionProvider>
          <a href="#main" className="skip-link">Skip to content</a>
          <header className="site-header">
          <div className="site-frame header-inner">
            <Link href="/" className="wordmark">
              <svg className="hunt-mark" aria-hidden="true" width="30" height="30" viewBox="0 0 32 32" fill="none">
                <circle cx="13" cy="13" r="9" stroke="currentColor" strokeWidth="2" />
                <path d="m20 20 7 7M10 10l3 3-3 3m5 0h3" stroke="currentColor" strokeWidth="2" strokeLinecap="square" strokeLinejoin="miter" />
              </svg>
              Rust Hunt
            </Link>
            <nav aria-label="Main navigation">
              <SiteNavLink href="/learn">Learn</SiteNavLink>
              <SiteNavLink href="/challenges">Challenges</SiteNavLink>
              <PracticeWorkspaceLink fallback="/workspaces/fundamentals/01-variables-and-mutability" challengeIds={workspaceIds} />
              <SiteNavLink href="/progress">My workspaces</SiteNavLink>
              <AccountNavigation />
            </nav>
          </div>
          </header>
          {children}
        </SessionProvider>
      </body>
    </html>
  );
}
