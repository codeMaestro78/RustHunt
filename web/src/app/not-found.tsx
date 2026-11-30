import Link from "next/link";
import { Button } from "@/components/ui/button";

export default function NotFound() {
  return <main id="main" className="account-page" tabIndex={-1}>
    <h1>Page not found</h1>
    <p>Find a challenge in the catalog or pick up a learning path.</p>
    <div className="recovery-actions">
      <Button asChild><Link href="/challenges">Browse challenges</Link></Button>
      <Button asChild variant="outline"><Link href="/learn">Learning paths</Link></Button>
    </div>
  </main>;
}
