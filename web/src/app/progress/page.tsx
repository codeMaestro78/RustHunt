import Link from "next/link";
import { BrowserPractice } from "@/features/practice/practice-ui";
import AccountWorkspaces from "@/features/workspace/account-workspaces";
import { getCatalog } from "@/lib/catalog";

export default function ProgressPage() {
  const challenges = getCatalog().filter(({ workspaceAvailable }) => workspaceAvailable)
    .map(({ id, title, minutes, prerequisites }) => ({ id, title, minutes, prerequisites }));

  return <main id="main" className="account-page" tabIndex={-1}>
    <header className="progress-intro">
      <p className="progress-kicker">Your practice</p>
      <h1>Your workspaces</h1>
      <p>Return to your browser practice or pick up a workspace saved to your account.</p>
      <Link className="progress-browse" href="/challenges">Browse challenges <span aria-hidden="true">↗</span></Link>
    </header>
    <BrowserPractice challenges={challenges} />
    <AccountWorkspaces />
  </main>;
}
