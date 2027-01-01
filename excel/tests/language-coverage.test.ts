import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sequences.js";
import * as functions from "../src/functions.ts";

await test("Given the wasm interface, when unsupported factor operations are checked, then coverage records the boundary", async (): Promise<void> => {
  const coverage = await readFile(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
  const guide = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
  const types = await readFile(new URL("../../wasm/js/sequences.d.ts", import.meta.url), "utf8");
  assert.equal(typeof load, "function");
  for (const [name, member] of [
    ["abc_quality", "abcQuality"],
    ["factor_u128", "factorU128"],
    ["is_prime_u128", "isPrimeU128"],
    ["radical", "radical"],
  ]) {
    assert.ok(name && member);
    assert.equal(Reflect.has(functions, name), false, name);
    assert.ok(!types.includes(`${member}(`), member);
    const row = coverage.split("\n").find((line): boolean => line.startsWith(`| excel | ${name} |`));
    assert.ok(row?.includes("WebAssembly"), `technical boundary for ${name}`);
    assert.ok(guide.includes(`\`${name}\``), `guide for ${name}`);
  }
});
