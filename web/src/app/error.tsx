"use client";

import Link from "next/link";

export default function PageError({ retry }: { error: Error & { digest?: string }; retry: () => void }) {
  return <main id="main" className="account-page" tabIndex={-1}>
    <h1>We couldn’t open this page.</h1>
    <p>Try again. If you were editing, check your browser recovery copies when you return to the workspace.</p>
    <button type="button" onClick={retry}>Try again</button>{" "}
    <Link href="/challenges">Browse challenges</Link>
  </main>;
}
