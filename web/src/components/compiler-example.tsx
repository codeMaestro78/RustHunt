"use client";

import { useRef, useState } from "react";
import styles from "./compiler-example.module.css";

type ExamplePreview = {
  files: readonly { path: string; content: string; editable: boolean }[];
  sample: {
    diagnostics: readonly {
      path: string;
      line: number;
      column?: number;
      endColumn?: number;
      message: string;
      code?: string | null;
    }[];
  };
};

const rustTokens = /(\b(?:pub|fn|let|for|in)\b|\bi32\b|\bquantity\b)/gu;

function renderLine(line: string) {
  return line.split(rustTokens).map((part, index) => {
    if (index % 2 === 0) return part;
    const tone = part === "quantity" ? styles.binding : styles.keyword;
    return <span className={tone} key={index}>{part}</span>;
  });
}

export function CompilerExample({ preview }: { preview: ExamplePreview }) {
  const [plays, setPlays] = useState(0);
  const sourceLine = useRef<HTMLSpanElement>(null);
  const diagnostic = preview.sample.diagnostics.find((item) =>
    preview.files.some((file) => file.path === item.path)
  );
  const source = preview.files.find((file) => file.path === diagnostic?.path);

  if (!source || !diagnostic) return null;

  const contextStart = Math.max(0, diagnostic.line - 4);
  const excerpt = source.content.split(/\r?\n/u).slice(contextStart, contextStart + 7);
  const playing = plays > 0;
  const diagnosticLabel = [diagnostic.code, diagnostic.message].filter(Boolean).join(" · ");

  return (
    <section className={styles.panel} aria-label="Sample compiler diagnostic">
      <div className={styles.header}>
        <div className={styles.file}>
          <span className={styles.fileIcon} aria-hidden="true">{'{ }'}</span>
          <span>{source.path}</span>
        </div>
        <button
          type="button"
          className={styles.playButton}
          onClick={() => setPlays((count) => count + 1)}
        >
          {playing ? "Replay example" : "Play example"}
        </button>
      </div>

      <pre className={styles.source} tabIndex={0} aria-label={`Source excerpt from ${source.path}`}>
        <code className={styles.code} key={plays}>
          {excerpt.map((line, index) => {
            const number = contextStart + index + 1;
            const target = number === diagnostic.line;
            const start = (diagnostic.column ?? 1) - 1;
            const end = (diagnostic.endColumn ?? line.length + 1) - 1;
            return (
              <span
                className={styles.sourceRow}
                data-diagnostic={target && playing ? "true" : undefined}
                key={number}
                ref={target ? sourceLine : undefined}
                tabIndex={target && playing ? -1 : undefined}
                aria-label={target && playing ? `Line ${number}: ${line.trim()}` : undefined}
              >
                <span className={styles.lineNumber} aria-hidden="true">{number}</span>
                <span className={styles.lineText}>
                  {target && playing ? (
                    <>
                      {renderLine(line.slice(0, start))}
                      <span className={styles.span}>{renderLine(line.slice(start, end))}</span>
                      {renderLine(line.slice(end))}
                    </>
                  ) : renderLine(line)}
                  {"\n"}
                </span>
              </span>
            );
          })}
        </code>
      </pre>

      <div className={styles.output}>
        <div className={styles.outputHeader}>
          <code>cargo check</code>
          <span>Sample output</span>
        </div>
        <div className={styles.result}>
          {playing ? (
            <div className={styles.revealed} key={plays}>
              <button
                type="button"
                className={styles.jump}
                onClick={() => sourceLine.current?.focus()}
                aria-label={`${diagnosticLabel}. Open ${source.path} at line ${diagnostic.line}`}
              >
                {diagnostic.code && <strong>{diagnostic.code}</strong>}
                <span>{diagnostic.message}</span>
                <span className={styles.location} aria-hidden="true">↗ {diagnostic.line}</span>
              </button>
            </div>
          ) : (
            <p className={styles.empty}>Play the example to see the compiler diagnostic.</p>
          )}
        </div>
        <p className={styles.visuallyHidden} role="status">
          {playing ? diagnosticLabel : ""}
        </p>
      </div>
    </section>
  );
}
