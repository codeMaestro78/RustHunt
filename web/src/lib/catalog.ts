import "server-only";

import generated from "../generated/catalog.json";

export type Challenge = {
  id: string;
  title: string;
  level: string;
  minutes: number;
  concepts: string[];
  objectives: string[];
  prerequisites: string[];
  kind: "compiler" | "tests";
  available: boolean;
  workspaceAvailable: boolean;
  executionAvailable: boolean;
  brief: string;
};

export type Action = "check" | "run" | "test";

export type WorkspaceFile = {
  path: string;
  content: string;
  editable: boolean;
};

export type Diagnostic = {
  path: string;
  line: number;
  column: number;
  endLine: number;
  endColumn: number;
  message: string;
  code?: string;
};

export type Sample = {
  action: Action;
  status: "passed" | "compile_error" | "test_failure";
  output: string;
  diagnostics: Diagnostic[];
  tests: { name: string; status: "passed" | "failed" | "ignored" }[];
};

export type Preview = {
  challenge: Challenge;
  version: string;
  files: WorkspaceFile[];
  sample: Sample | null;
  samples?: Partial<Record<Action, Sample>>;
  hints: string[];
};

const catalog = generated as unknown as {
  challenges: Challenge[];
  previews: Record<string, Omit<Preview, "challenge">>;
};

export function getCatalog(): Challenge[] {
  return catalog.challenges;
}

export function getChallenge(id: string): Challenge | undefined {
  return catalog.challenges.find((challenge) => challenge.id === id);
}

export function getPreview(id: string): Preview | undefined {
  const challenge = getChallenge(id);
  const preview = catalog.previews[id];
  return challenge && preview ? { challenge, ...preview } : undefined;
}
