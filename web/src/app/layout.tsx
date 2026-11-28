import type { Metadata } from "next";
import Link from "next/link";
import { AccountNavigation, SessionProvider } from "@/features/auth/session";
import "@fontsource-variable/instrument-sans";
import "@fontsource/ibm-plex-mono/400.css";
import "@fontsource/ibm-plex-mono/500.css";
import "./globals.css";

export const metadata: Metadata = {
  title: { default: "RustForge — Learn Rust by debugging it", template: "%s | RustForge" },
  description: "Read, reproduce, and debug real Rust projects.",
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en">
      <body>
        <SessionProvider>
          <a href="#main" className="skip-link">Skip to content</a>
          <header className="site-header">
          <div className="site-frame header-inner">
            <Link href="/" className="wordmark">
              <span className="forge-mark" aria-hidden="true"><i /><i /><i /></span>
              RustForge
            </Link>
            <nav aria-label="Main navigation">
              <Link href="/challenges">Challenges</Link>
              <Link href="/workspaces/fundamentals/01-variables-and-mutability">Workspace</Link>
              <Link href="/progress">My workspaces</Link>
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
