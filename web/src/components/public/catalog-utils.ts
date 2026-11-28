export const levels = [
  ["fundamentals", "Fundamentals"],
  ["beginner", "Beginner"],
  ["intermediate", "Intermediate"],
  ["advanced", "Advanced"],
  ["expert", "Expert"],
  ["bug-hunting", "Lab"],
] as const;

export function levelLabel(level: string) {
  return levels.find(([id]) => id === level)?.[1] ?? level;
}

export function failureLabel(kind: string) {
  return kind === "compiler" ? "Compiler error" : "Failing tests";
}
