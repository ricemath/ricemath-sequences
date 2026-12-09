import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/sequences.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export function display(value: number | string | boolean): string {
  if (typeof value === "number") return value.toPrecision(12);
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  return value;
}

function cell(fn: () => number | string): string {
  try {
    return display(fn());
  } catch (error: unknown) {
    if (error instanceof Error && /^#(?:NUM!|VALUE!):/u.test(error.message)) {
      return error.message;
    }
    throw error;
  }
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path)
    throw new Error("Usage: node --experimental-strip-types excel/examples/example.ts module.wasm");
  setEngine(await load(await readFile(path)));
  const rows: readonly (readonly [string, () => number | string])[] = [
    ["=SEQUENCES.FIBONACCI(10)", (): number | string => functions.fibonacci(10)],
    ["=SEQUENCES.BINOMIAL(10,3)", (): number | string => functions.binomial(10, 3)],
    ["=SEQUENCES.FACTORIAL(6)", (): number | string => functions.factorial(6)],
    ["=SEQUENCES.TOTIENT(36)", (): number | string => functions.totient(36)],
    ["=SEQUENCES.NEXT_PRIME(100)", (): number | string => functions.next_prime(100)],
    ["=SEQUENCES.TOTIENT(0)", (): number | string => functions.totient(0)],
    ["=SEQUENCES.DIVISOR_SIGMA(128,2)", (): number | string => functions.divisor_sigma(128, 2)],
  ];
  console.log("Formula | Cell (12 significant digits; errors include hover message)");
  for (const [formula, fn] of rows) console.log(`${formula} | ${cell(fn)}`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
