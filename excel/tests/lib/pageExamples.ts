import * as functions from "../../src/functions.ts";

type Argument = number | number[][];

/** Split text at the commas that are outside braces. */
function splitTop(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (c === "{") depth++;
    else if (c === "}") depth--;
    else if (c === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((p: string): string => p.trim());
}

/** Read one argument: a number or an array constant such as {1,2;3,4}. */
function parseArgument(text: string): Argument {
  if (!text.startsWith("{")) return Number(text);
  return text
    .slice(1, -1)
    .split(";")
    .map((row: string): number[] => row.split(",").map((v: string): number => Number(v)));
}

/** Run a formula such as =SEQUENCES.BINOMIAL(12, 5) and return the cells, one text per cell. */
export function evaluate(formula: string): string[] {
  const found = /^=SEQUENCES\.([A-Z_0-9]+)\((.*)\)$/u.exec(formula.trim());
  if (!found?.[1]) throw new Error(`not a SEQUENCES formula: ${formula}`);
  const name = found[1].toLowerCase();
  const table = functions as unknown as Record<string, (...args: Argument[]) => unknown>;
  const fn = table[name];
  if (!fn) throw new Error(`unknown function: ${name}`);
  const args = splitTop(found[2] ?? "").map(parseArgument);
  const value = fn(...args);
  const cells = Array.isArray(value) ? (value as unknown[][]).flat() : [value];
  return cells.map((cell: unknown): string => {
    if (typeof cell === "boolean") return cell ? "TRUE" : "FALSE";
    return String(cell);
  });
}

/** Run a formula and return the error code and hover message when it fails. */
export function evaluateError(formula: string): string {
  try {
    evaluate(formula);
  } catch (error: unknown) {
    if (error instanceof Error) return error.message;
    throw error;
  }
  return "no error";
}
