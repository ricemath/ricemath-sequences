import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
const sandbox = mkdtempSync(join(tmpdir(), "sequences-addin-"));
process.once("exit", (): void => {
  rmSync(sandbox, { recursive: true, force: true });
});
cpSync(new URL("../", import.meta.url), join(sandbox, "excel"), { recursive: true });
function run(...args: string[]): SpawnSyncReturns<string> {
  return spawnSync(process.execPath, [join(sandbox, "excel/tools/addin.mjs"), ...args], {
    cwd: sandbox,
    encoding: "utf8",
  });
}
const source = join(sandbox, "excel/src/functions.ts");
const manifest = join(sandbox, "excel/manifest.xml");
await test("Given JSDoc, when generated and checked, then 38 typed functions match", (): void => {
  assert.equal(run("functions-json").status, 0);
  assert.equal(run("functions-json", "--check").status, 0);
  const metadata = JSON.parse(
    readFileSync(join(sandbox, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: {
      id: string;
      parameters: { type: string; dimensionality: string }[];
      result: { type: string; dimensionality: string };
    }[];
  };
  assert.equal(metadata.functions.length, 38);
  assert.equal(metadata.functions.find((fn) => fn.id === "IS_PRIME")?.result.type, "boolean");
  assert.equal(
    metadata.functions.find((fn) => fn.id === "BINOMIAL_TRANSFORM")?.parameters[0]?.dimensionality,
    "matrix",
  );
  assert.equal(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
    readFileSync(join(sandbox, "excel/generated/functions.json"), "utf8"),
  );
});
await test("Given changed or missing parameter text, when checked, then function is named without writes", (): void => {
  const original = readFileSync(source, "utf8");
  const generated = join(sandbox, "excel/generated/functions.json");
  const before = readFileSync(generated, "utf8");
  for (const replacement of ["@param n Changed text.", "@param n"]) {
    writeFileSync(source, original.replace(/@param n[^\n]*/, replacement));
    const checked = run("functions-json", "--check");
    assert.notEqual(checked.status, 0);
    assert.match(checked.stderr, /TOTIENT/);
    assert.equal(readFileSync(generated, "utf8"), before);
  }
  writeFileSync(
    source,
    original.replace("Count the integers from 1 through n that are coprime to n.", ""),
  );
  assert.match(run("functions-json", "--check").stderr, /TOTIENT/);
  writeFileSync(source, original);
});
await test("Given a manifest, when checked, then invalid XML, namespace, version and resources fail", (): void => {
  const original = readFileSync(manifest, "utf8");
  assert.equal(run("check-manifest").status, 0);
  for (const broken of [
    original.replace("SEQUENCES", "WRONG"),
    original.replace("functions.html", "missing.html"),
    original.replace("0.1.1.0", "9.0.0.0"),
    original.replace("</OfficeApp>", "</Broken>"),
  ]) {
    writeFileSync(manifest, broken);
    assert.notEqual(run("check-manifest").status, 0);
  }
  writeFileSync(manifest, original);
});
await test("Given registration, when ids are read, then each metadata id occurs exactly once", (): void => {
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  const register = readFileSync(new URL("../src/register.ts", import.meta.url), "utf8");
  const ids = [...register.matchAll(/^  ([A-Z_0-9]+): functions\./gm)].map((match) => match[1]);
  assert.deepEqual(ids.sort(), metadata.functions.map((fn) => fn.id).sort());
});
await test("Given a wasm build, when assembled, then the runtime loads and registers working functions", (): void => {
  const root = new URL("../../", import.meta.url);
  cpSync(new URL("wasm/js", root), join(sandbox, "wasm/js"), { recursive: true });
  const wasm = "target/wasm/ricemath_sequences_wasm.wasm";
  mkdirSync(join(sandbox, "target/wasm"), { recursive: true });
  cpSync(new URL(wasm, root), join(sandbox, wasm));
  const built = run("build", "dist");
  assert.equal(built.status, 0, built.stderr);
  for (const path of [
    "excel/src/register.js",
    "excel/src/engine.js",
    "excel/src/functions.js",
    "wasm/js/sequences.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(readFileSync(join(sandbox, "dist", path)).length, path);
  }
  assert.deepEqual(
    readFileSync(join(sandbox, "dist/excel/src/ricemath_sequences_wasm.wasm")),
    readFileSync(join(sandbox, wasm)),
  );
  const checked = spawnSync(
    process.execPath,
    [
      "--input-type=module",
      "-e",
      `
    import assert from "node:assert/strict";
    import { readFileSync } from "node:fs";
    let ready; const associated = new Map();
    globalThis.Office = { onReady: (callback) => { ready = callback(); } };
    globalThis.CustomFunctions = { associate: (id, fn) => associated.set(id, fn),
      Error: class extends Error { constructor(code, message) { super(message); this.code = code; } }, ErrorCode: { invalidNumber: "NUM", notAvailable: "NA", invalidValue: "VALUE" } };
    globalThis.fetch = async (url) => ({ ok: true, arrayBuffer: async () => readFileSync(url) });
    await import("./dist/excel/src/register.js"); await ready;
    assert.equal(associated.size, 38); assert.equal(associated.get("FIBONACCI")(10), 55);
    assert.throws(() => associated.get("TOTIENT")(0), (error) => error.code === "NUM");
    assert.throws(() => associated.get("DIVISOR_SIGMA")(128, 2), (error) => error.code === "VALUE");
  `,
    ],
    { cwd: sandbox, encoding: "utf8" },
  );
  assert.equal(checked.status, 0, checked.stderr);
});
