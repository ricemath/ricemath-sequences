import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { test } from "node:test";
import * as functions from "../src/functions.ts";

await test("Given the wasm interface, when unsupported factor operations are checked, then coverage records the boundary", async (): Promise<void> => {
  const coverage = await readFile(
    new URL("../../docs/language-coverage.md", import.meta.url),
    "utf8",
  );
  const guide = await readFile(new URL("../../docs/excel.md", import.meta.url), "utf8");
  const types = await readFile(new URL("../../wasm/js/sequences.d.ts", import.meta.url), "utf8");
  for (const [name, member] of [
    ["abc_quality", "abcQuality"],
    ["factor_u128", "factorU128"],
    ["is_prime_u128", "isPrimeU128"],
    ["radical", "radical"],
  ]) {
    assert.ok(name && member);
    assert.equal(Reflect.has(functions, name), false, name);
    assert.ok(!types.includes(`${member}(`), member);
    const row = coverage
      .split("\n")
      .find((line): boolean => line.startsWith(`| excel | ${name} |`));
    assert.ok(row?.includes("WebAssembly"), `technical boundary for ${name}`);
    assert.ok(guide.includes(`\`${name}\``), `guide for ${name}`);
  }
});

await test("Given the fifteen requested functions, when language gap lists are read, then none remains", async (): Promise<void> => {
  const folder = new URL("../../tools/language_gaps/", import.meta.url);
  const files = await readdir(folder);
  const targets = {
    ada: ["motzkin_u128", "schroeder_large_u128", "schroeder_small_u128", "zigzag_u128"],
    cobol: ["version"],
    excel: ["abc_quality", "factor_u128", "is_prime_u128", "radical"],
    go: ["motzkin_u128", "schroeder_large_u128", "schroeder_small_u128"],
    matlab: ["factor", "factor_u128", "prime_count"],
  };
  for (const [language, names] of Object.entries(targets)) {
    const file = `${language}.txt`;
    const lines = files.includes(file)
      ? (await readFile(new URL(file, folder), "utf8")).split("\n")
      : [];
    for (const name of names) assert.ok(!lines.includes(name), `${language}: ${name}`);
  }
});
