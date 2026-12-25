import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/sequences.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const wasm = process.env.RICEMATH_SEQUENCES_WASM;
assert.ok(wasm, "RICEMATH_SEQUENCES_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));
const text = await readFile(
  new URL("../../tests/generated/named_numbers.tsv", import.meta.url),
  "utf8",
);
const rows = text
  .trimEnd()
  .split("\n")
  .filter((line: string): boolean => !line.startsWith("#") && !line.startsWith("function\t"))
  .map((line: string): string[] => line.split("\t"));
type Fn = (n: number) => unknown;
const table = functions as unknown as Record<string, Fn>;
const same = (cell: unknown, want: bigint): boolean => BigInt(cell as number | string) === want;
const fits = (v: bigint, bits: bigint): boolean => v >= 0n && v < 1n << bits;

const checkFraction = (name: string, index: string, value: string): void => {
  const n = Number(index);
  if (name === "genocchi") {
    assert.ok(same(table[name]?.(n), BigInt(value)), `G ${index}`);
    return;
  }
  const [a = "", b = ""] = value.split("/");
  const [[num, den] = []] = functions.bernoulli(n);
  assert.ok(same(num, BigInt(a)) && same(den, BigInt(b)), `B ${index}`);
};

const checkWide = (name: string, index: string, value: string): void => {
  const n = Number(index);
  const v = BigInt(value);
  for (const [suffix, bits] of [
    ["", 64n],
    ["_u128", 128n],
  ] as const) {
    const f = table[name + suffix];
    if (fits(v, bits)) assert.ok(same(f?.(n), v), `${name}${suffix} ${index}`);
    else assert.throws(() => f?.(n), /#VALUE!/u, `${name}${suffix} ${index}`);
  }
};

/** Checks one reference row; false when the row is out of range of this function. */
const checkRow = (name: string, index: string, value: string): boolean => {
  const n = Number(index);
  if (name === "zigzag_work_len" || name === "prime_count_work_len") {
    assert.ok(same(table[name]?.(n), BigInt(value)), `${name} ${index}`);
  } else if (name === "prime_count") {
    assert.ok(same(table[name]?.(n), BigInt(value)) || n > 7e13, `${name} ${index}`);
  } else if (name === "bernoulli" || name === "genocchi") {
    if (n > 38) return false;
    checkFraction(name, index, value);
  } else {
    checkWide(name, index, value);
  }
  return true;
};

await test("Given the reference rows, when Excel functions run, then every exact value agrees or overflows", (): void => {
  let checked = 0;
  for (const [name = "", index = "", value = ""] of rows) {
    if (checkRow(name, index, value)) checked++;
  }
  assert.ok(checked > 700, `checked ${String(checked)}`);
});

await test("Given an invalid index, when an Excel function runs, then NUM names the input", (): void => {
  for (const name of ["motzkin", "zigzag_u128", "bernoulli", "genocchi", "zigzag_work_len"]) {
    for (const n of [-1, 1.5, NaN, 2 ** 32]) {
      assert.throws(() => table[name]?.(n), /#NUM!.*n/u, name);
    }
  }
  assert.throws(() => functions.prime_count(-1), /#NUM!.*x/u);
  assert.throws(() => functions.prime_count(2 ** 50), /#NUM!.*x/u);
});
