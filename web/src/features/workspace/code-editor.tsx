"use client";

import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from "react";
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

// Match the layout breakpoint that makes the editor exit button visible.
const desktopQuery = "(min-width: 900px) and (pointer: fine)";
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
  const fallbackSelection = useRef<{ start: number; end: number } | null>(null);
  const fallbackViews = useRef(new Map<string, { start: number; end: number; top: number; left: number }>());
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
          const value = editor.current?.getModel()?.getValue(undefined, true);
          if (value !== undefined) callback.current(value);
        }
      });
      if (fallback.current && document.activeElement === fallback.current) {
        fallbackSelection.current = { start: fallback.current.selectionStart, end: fallback.current.selectionEnd };
      }
      setEditorGeneration((generation) => generation + 1);
      setStatus("ready");
    }).catch(() => {
      if (!cancelled) setStatus("fallback");
    });

    return () => {
      cancelled = true;
      setStatus("loading");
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
      if (model.getValue(undefined, true) !== props.text) model.setValue(props.text);
      instance.updateOptions({ readOnly: props.readOnly, ariaLabel: `Source editor, ${props.path}` });
      if (fallbackSelection.current) {
        const { start, end } = fallbackSelection.current;
        fallbackSelection.current = null;
        // The textarea normalizes newlines, and Monaco keeps a BOM outside its model text.
        const viewText = props.text.replace(/^\uFEFF/, "").replace(/\r\n?/g, "\n");
        const bomOffset = props.text.startsWith("\uFEFF") ? 1 : 0;
        const toPosition = (offset: number) => {
          const lines = viewText.slice(0, Math.max(0, offset - bomOffset)).split("\n");
          return { lineNumber: lines.length, column: lines[lines.length - 1].length + 1 };
        };
        const from = toPosition(start);
        const to = toPosition(end);
        instance.setSelection(new monaco.Range(from.lineNumber, from.column, to.lineNumber, to.column));
        instance.focus();
      }
    } finally {
      syncing.current = false;
    }
  }, [desktop, editorGeneration, props.modelKey, props.path, props.readOnly, props.text, status]);

  useEffect(() => {
    if (!props.jump) return;
    const { line, column, endLine, endColumn } = props.jump;
    if (desktop && editor.current && library.current) {
      const hasBom = props.text.startsWith("\uFEFF");
      const modelColumn = (row: number, col: number) => hasBom && row === 1 ? Math.max(1, col - 1) : col;
      editor.current.setSelection(new library.current.Range(line, modelColumn(line, column), endLine, modelColumn(endLine, endColumn)));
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
  }, [desktop, props.jump, props.text, status]);

  const useFallback = !desktop || status !== "ready";

  useLayoutEffect(() => {
    const field = fallback.current;
    if (!useFallback || !field) return;
    const view = fallbackViews.current.get(props.modelKey);
    field.setSelectionRange(view?.start ?? 0, view?.end ?? 0);
    field.scrollTop = view?.top ?? 0;
    field.scrollLeft = view?.left ?? 0;
    const numbers = field.previousElementSibling;
    if (numbers) numbers.scrollTop = field.scrollTop;
  }, [props.modelKey, useFallback]);

  function rememberFallbackView(field: HTMLTextAreaElement) {
    fallbackViews.current.set(props.modelKey, {
      start: field.selectionStart, end: field.selectionEnd,
      top: field.scrollTop, left: field.scrollLeft,
    });
  }

  return (
    <div className={styles.editorSurface}>
      {desktop && status === "fallback" && <p className={styles.editorNotice} role="status">The enhanced editor could not load. You can continue editing in the plain text editor.</p>}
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
              rememberFallbackView(event.currentTarget);
              const numbers = event.currentTarget.previousElementSibling;
              if (numbers) numbers.scrollTop = event.currentTarget.scrollTop;
            }}
            onSelect={(event) => rememberFallbackView(event.currentTarget)}
            onBlur={(event) => rememberFallbackView(event.currentTarget)}
            onChange={(event) => props.onChange(event.target.value)}
          />
        </div>
      )}
    </div>
  );
}
