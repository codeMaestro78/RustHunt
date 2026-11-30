"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import type { ReactNode } from "react";

export function SiteNavLink({ href, children }: { href: string; children: ReactNode }) {
  const pathname = usePathname();
  const current = pathname === href;
  const inSection = current || pathname.startsWith(`${href}/`);
  return <Link href={href} aria-current={current ? "page" : inSection ? "location" : undefined}>{children}</Link>;
}
