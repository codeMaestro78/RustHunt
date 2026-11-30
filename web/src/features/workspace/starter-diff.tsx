"use client";

import { useState } from "react";
import type { WorkspaceFile } from "@/lib/catalog";
import styles from "./workspace.module.css";

type DiffLine = { kind: "same" | "removed" | "added"; text: string };
const maxCells = 250_000;

function compareLines(before: string, after: string): DiffLine[] | null {
  const left = before.split("\n");
  const right = after.split("\n");
  if (left.length + right.length > 4_000) return null;
  let start = 0;
  while (start < left.length && start < right.length && left[start] === right[start]) start++;
  let leftEnd = left.length;
  let rightEnd = right.length;
  while (leftEnd > start && rightEnd > start && left[leftEnd - 1] === right[rightEnd - 1]) {
    leftEnd--;
    rightEnd--;
  }
  const a = left.slice(start, leftEnd);
  const b = right.slice(start, rightEnd);
  if ((a.length + 1) * (b.length + 1) > maxCells) return null;

  const rows = Array.from({ length: a.length + 1 }, () => new Uint32Array(b.length + 1));
  for (let i = a.length - 1; i >= 0; i--) {
    for (let j = b.length - 1; j >= 0; j--) {
      rows[i][j] = a[i] === b[j] ? rows[i + 1][j + 1] + 1 : Math.max(rows[i + 1][j], rows[i][j + 1]);
    }
  }
  const result: DiffLine[] = left.slice(0, start).map((text) => ({ kind: "same", text }));
  let i = 0;
  let j = 0;
  while (i < a.length || j < b.length) {
    if (i < a.length && j < b.length && a[i] === b[j]) {
      result.push({ kind: "same", text: a[i++] });
      j++;
    } else if (i < a.length && (j === b.length || rows[i + 1][j] >= rows[i][j + 1])) {
      result.push({ kind: "removed", text: a[i++] });
    } else {
      result.push({ kind: "added", text: b[j++] });
    }
  }
  result.push(...left.slice(leftEnd).map((text) => ({ kind: "same" as const, text })));
  return result;
}

export default function StarterDiff({ files, edits, summary = "Compare with starter" }: { files: WorkspaceFile[]; edits: Record<string, string>; summary?: string }) {
  const [open, setOpen] = useState(false);
  const changed = files.filter((file) => file.editable && edits[file.path] !== undefined && edits[file.path] !== file.content);

  return (
    <details className={styles.diff} onToggle={(event) => setOpen(event.currentTarget.open)}>
      <summary>{summary}</summary>
      {open && (changed.length === 0 ? <p>No source changes yet.</p> : changed.map((file) => {
        const lines = compareLines(file.content, edits[file.path]);
        return (
          <section key={file.path} aria-label={`Changes in ${file.path}`}>
            <h3>{file.path}</h3>
            {lines ? <pre>{lines.map((line, index) => (
              <span key={index} data-change={line.kind}>{line.kind === "added" ? "+" : line.kind === "removed" ? "-" : " "}{line.text}</span>
            ))}</pre> : <p>This file is too large to compare in the browser. Export your draft to compare it locally.</p>}
          </section>
        );
      }))}
    </details>
  );
}
