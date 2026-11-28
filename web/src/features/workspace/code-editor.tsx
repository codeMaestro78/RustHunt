"use client";

import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import type * as Monaco from "monaco-editor";
import styles from "./workspace.module.css";

export type SourceJump = { line: number; column: number; endLine: number; endColumn: number };
type Props = {
  path: string;
  modelKey: string;
  text: string;
  readOnly: boolean;
  jump: SourceJump | null;
  onChange: (text: string) => void;
};

const desktopQuery = "(min-width: 800px) and (pointer: fine)";
const subscribeHydration = () => () => {};
function subscribe(notify: () => void) {
  const query = window.matchMedia(desktopQuery);
  query.addEventListener("change", notify);
  return () => query.removeEventListener("change", notify);
}

export default function CodeEditor(props: Props) {
  const desktop = useSyncExternalStore(subscribe, () => window.matchMedia(desktopQuery).matches, () => false);
  const hydrated = useSyncExternalStore(subscribeHydration, () => true, () => false);
  const [status, setStatus] = useState<"loading" | "ready" | "fallback">("loading");
  const [editorGeneration, setEditorGeneration] = useState(0);
  const host = useRef<HTMLDivElement>(null);
  const fallback = useRef<HTMLTextAreaElement>(null);
  const editor = useRef<Monaco.editor.IStandaloneCodeEditor | null>(null);
  const library = useRef<typeof import("monaco-editor/editor.js") | null>(null);
  const models = useRef(new Map<string, Monaco.editor.ITextModel>());
  const positions = useRef(new Map<string, Monaco.editor.ICodeEditorViewState>());
  const active = useRef("");
  const syncing = useRef(false);
  const callback = useRef(props.onChange);

  useEffect(() => {
    callback.current = props.onChange;
  }, [props.onChange]);

  useEffect(() => {
    if (!desktop) return;
    let cancelled = false;
    let listener: Monaco.IDisposable | undefined;
    const cached = models.current;
    const savedPositions = positions.current;

    window.MonacoEnvironment = {
      getWorker: () => new Worker(
        new URL("monaco-editor/editor/editor.worker.js", import.meta.url),
        { type: "module", name: "rustforge-editor" },
      ),
    };

    Promise.all([
      import("monaco-editor/editor.js"),
      import("monaco-editor/languages/definitions/rust/register.js"),
    ]).then(([monaco]) => {
      if (cancelled || !host.current) return;
      library.current = monaco;
      monaco.editor.defineTheme("rustforge", {
        base: "vs-dark",
        inherit: true,
        rules: [{ token: "comment", foreground: "A4B7CF" }],
        colors: {
          "editor.background": "#121b2b",
          "editor.foreground": "#e7edf7",
          "editorLineNumber.foreground": "#a5b3c9",
          "editorLineNumber.dimmedForeground": "#a5b3c9",
          "editor.lineHighlightBackground": "#1c2c45",
          "editor.selectionBackground": "#365484",
        },
      });
      editor.current = monaco.editor.create(host.current, {
        model: null,
        automaticLayout: true,
        theme: "rustforge",
        ariaLabel: "Source editor",
        fontFamily: '"IBM Plex Mono", monospace',
        fontSize: 13,
        lineHeight: 23,
        minimap: { enabled: false },
        wordWrap: "off",
        padding: { top: 14, bottom: 14 },
        scrollBeyondLastLine: false,
        tabSize: 4,
      });
      listener = editor.current.onDidChangeModelContent(() => {
        if (!syncing.current) {
          const value = editor.current?.getModel()?.getValue();
          if (value !== undefined) callback.current(value);
        }
      });
      setEditorGeneration((generation) => generation + 1);
      setStatus("ready");
    }).catch(() => {
      if (!cancelled) setStatus("fallback");
    });

    return () => {
      cancelled = true;
      listener?.dispose();
      editor.current?.dispose();
      editor.current = null;
      for (const model of cached.values()) model.dispose();
      cached.clear();
      savedPositions.clear();
      active.current = "";
    };
  }, [desktop]);

  useEffect(() => {
    const instance = editor.current;
    const monaco = library.current;
    if (!desktop || !instance || !monaco) return;

    const key = props.modelKey;
    let model = models.current.get(key);
    if (!model) {
      model = monaco.editor.createModel(props.text, props.path.endsWith(".rs") ? "rust" : "plaintext");
      models.current.set(key, model);
    }
    syncing.current = true;
    try {
      if (active.current !== key) {
        const previous = instance.saveViewState();
        if (previous && active.current) positions.current.set(active.current, previous);
        instance.setModel(model);
        active.current = key;
        const savedPosition = positions.current.get(key);
        if (savedPosition) instance.restoreViewState(savedPosition);
      }
      if (model.getValue() !== props.text) model.setValue(props.text);
      instance.updateOptions({ readOnly: props.readOnly, ariaLabel: `Source editor, ${props.path}` });
    } finally {
      syncing.current = false;
    }
  }, [desktop, editorGeneration, props.modelKey, props.path, props.readOnly, props.text, status]);

  useEffect(() => {
    if (!props.jump) return;
    const { line, column, endLine, endColumn } = props.jump;
    if (desktop && editor.current && library.current) {
      editor.current.setSelection(new library.current.Range(line, column, endLine, endColumn));
      editor.current.revealLineInCenter(line);
      editor.current.focus();
    } else if (fallback.current) {
      const field = fallback.current;
      const lines = field.value.split("\n");
      const offset = (row: number, col: number) =>
        lines.slice(0, row - 1).reduce((sum, text) => sum + text.length + 1, 0) + col - 1;
      field.focus();
      field.setSelectionRange(offset(line, column), offset(endLine, endColumn));
      field.scrollTop = (line - 1) * 23;
    }
  }, [desktop, props.jump, status]);

  const useFallback = !desktop || status !== "ready";
  return (
    <div className={styles.editorSurface}>
      {desktop && (
        <div
          ref={host}
          className={styles.monaco}
          hidden={useFallback}
          onKeyDownCapture={(event) => {
            if (event.key === "Escape") {
              event.preventDefault();
              event.stopPropagation();
              document.getElementById("editor-exit")?.focus();
            }
          }}
        />
      )}
      {useFallback && (
        <div className={styles.plainEditor}>
          <pre aria-hidden="true">{props.text.split("\n").map((_, index) => index + 1).join("\n")}</pre>
          <textarea
            ref={fallback}
            aria-label={`Source editor, ${props.path}`}
            spellCheck={false}
            autoCapitalize="off"
            autoComplete="off"
            wrap="off"
            value={props.text}
            disabled={!hydrated}
            readOnly={props.readOnly}
            onScroll={(event) => {
              const numbers = event.currentTarget.previousElementSibling;
              if (numbers) numbers.scrollTop = event.currentTarget.scrollTop;
            }}
            onChange={(event) => props.onChange(event.target.value)}
          />
        </div>
      )}
    </div>
  );
}
