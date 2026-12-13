import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sequences.js";
import { setEngine } from "../src/engine.ts";
import { evaluate, evaluateError } from "./lib/pageExamples.ts";

const wasm = process.env.RICEMATH_SEQUENCES_WASM;
assert.ok(wasm, "RICEMATH_SEQUENCES_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));
const document = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");

function checkExamples(page: string): void {
  const pairs = [
    ...page.matchAll(
      /```text\n(=SEQUENCES\.[^\n]+)\n```\n\nPrinted result[^\n]*:\n\n```text\n([^`]+)```/gu,
    ),
  ];
  assert.equal(pairs.length, 40, "every function and quick start needs a checked example");
  for (const pair of pairs) {
    const formula = pair[1] ?? "";
    const expected = pair[2]?.trimEnd();
    const actual = expected?.startsWith("#")
      ? evaluateError(formula)
      : evaluate(formula).join("\n");
    assert.equal(actual, expected, formula);
  }
}

await test("Given every cell example, when replayed through the binding, then all shown cells agree", (): void => {
  checkExamples(document);
});

await test("Given a changed cell output, when replayed, then the page check rejects it", (): void => {
  const changed = document.replace(/(Printed result[^\n]*:\n\n```text\n)[^\n]+/u, "$1changed");
  assert.notEqual(changed, document);
  assert.throws((): void => {
    checkExamples(changed);
  }, /SEQUENCES/u);
});
