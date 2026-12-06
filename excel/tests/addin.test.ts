import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const root = new URL("../../", import.meta.url);
const sandbox = mkdtempSync(join(tmpdir(), "sequences-addin-"));
cpSync(new URL("../", import.meta.url), join(sandbox, "excel"), { recursive: true });
function run(...args: string[]): ReturnType<typeof spawnSync<string>> {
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
    original.replace("0.1.0.0", "9.0.0.0"),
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
  assert.ok(root);
});
