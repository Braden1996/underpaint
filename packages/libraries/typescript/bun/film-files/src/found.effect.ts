/** What a check says. Every check here and `underpaint check` have these fields. */
interface Found {
  readonly severity: "error" | "warning";
  readonly rule: string;
  readonly at: number;
  readonly who: string;
  readonly message: string;
  readonly fix: string;
}

/** What a check prints for people. It looks like the answer of `underpaint check`. */
function told(found: readonly Found[]): string {
  const lines = found.flatMap(({ severity, rule, at, who, message, fix }) => [
    `${severity.padEnd(8)}${rule.padEnd(15)}${who} at ${at.toFixed(1)} s`,
    `        ${message}`,
    `        fix: ${fix}\n`,
  ]);
  const errors = found.filter(({ severity }) => severity === "error").length;
  return [...lines, `${errors} errors, ${found.length - errors} warnings`].join("\n");
}

/** Prints what is wrong. The answer is whether it can be made. */
export function passes(found: readonly Found[], json: boolean): boolean {
  console.log(json ? JSON.stringify(found, null, 2) : told(found));
  return found.every(({ severity }) => severity !== "error");
}
