import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, SequencesError, STATUS } from "../../wasm/js/sequences.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { totient, mobius, divisor_count, divisor_sigma } from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization fails", (): void => {
  assert.throws(() => engine(), /engine.*initialized/i);
});

const path = process.env.RICEMATH_SEQUENCES_WASM;
assert.ok(path, "RICEMATH_SEQUENCES_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

await test("Given valid integers, when dispatched, then wrapper results agree exactly", (): void => {
  assert.equal(engine(), wrapper);
  for (const n of [1, 2, 6, 12, 97, 65536]) {
    assert.equal(BigInt(totient(n)), wrapper.f64.totient(BigInt(n)));
    assert.equal(mobius(n), wrapper.f64.mobius(BigInt(n)));
    assert.equal(BigInt(divisor_count(n)), wrapper.f64.divisorCount(BigInt(n)));
    for (const k of [0, 1, 2]) {
      assert.equal(BigInt(divisor_sigma(k, n)), wrapper.f64.divisorSigma(k, BigInt(n)));
    }
  }
  assert.equal(totient(2 ** 54), 2 ** 53);
  assert.equal(typeof totient(2 ** 55), "string");
  assert.equal(BigInt(totient(2 ** 63)), wrapper.f64.totient(2n ** 63n));
  assert.equal(typeof divisor_sigma(60, 2), "string");
  assert.equal(BigInt(divisor_sigma(60, 2)), wrapper.f64.divisorSigma(60, 2n));
});

await test("Given invalid integers, when dispatched, then NUM names the input", (): void => {
  for (const n of [0, -1, 1.5, NaN, Infinity, 2 ** 64]) {
    for (const fn of [totient, mobius, divisor_count]) {
      assert.throws(() => fn(n), /#NUM!.*n/);
    }
    assert.throws(() => divisor_sigma(1, n), /#NUM!.*n/);
  }
  for (const k of [-1, 0.5, NaN, Infinity, 2 ** 32]) {
    assert.throws(() => divisor_sigma(k, 1), /#NUM!.*k/);
  }
  assert.equal(divisor_sigma(2 ** 32 - 1, 1), 1);
  assert.throws(() => divisor_sigma(128, 2), /#VALUE!/);
});

await test("Given wrapper faults, when mapped, then Excel codes and factory are used", (): void => {
  const cases: readonly (readonly [number, string])[] = [
    [STATUS.INVALID_INPUT, "#NUM!"],
    [STATUS.NO_VALUE, "#NUM!"],
    [STATUS.OVERFLOW, "#VALUE!"],
    [STATUS.BAD_CALL, "#VALUE!"],
    [STATUS.PANIC, "#VALUE!"],
  ];
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  try {
    for (const [status, code] of cases) {
      assert.throws(
        (): never =>
          call((): never => {
            throw new SequencesError(status, "fault", "n", "reason");
          }),
        (error: unknown): boolean => error instanceof Error && error.message.includes(`${code}: n`),
      );
    }
    const original = new TypeError("unrelated");
    assert.throws(
      (): never =>
        call((): never => {
          throw original;
        }),
      (error: unknown): boolean => error === original,
    );
    assert.equal(
      call((): number => 7),
      7,
    );
  } finally {
    setErrorFactory();
  }
});

await test("Given required tools, when Excel gate runs, then checks execute and failures stop it", async (): Promise<void> => {
  const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const block = gate.slice(
    gate.lastIndexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:'),
    gate.indexOf("# End the Excel block"),
  );
  assert.ok(block.includes('step "Excel: add-in build"'));
  assert.ok(
    block.includes(
      "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests",
    ),
  );
  const lint = await readFile(new URL("../../tools/lint.sh", import.meta.url), "utf8");
  const lintExcel = /lint_excel\(\) \{[\s\S]*?\n\}/.exec(lint)?.[0];
  assert.ok(lintExcel, "the standalone script must define the Excel lint checks");
  const files = [
    "package.json",
    "tsconfig.json",
    "eslint.config.mjs",
    "src/engine.ts",
    "src/functions.ts",
    "tests/dispatch.test.ts",
  ];
  const before = await Promise.all(
    files.map((file: string): Promise<string> =>
      readFile(new URL(`../${file}`, import.meta.url), "utf8"),
    ),
  );
  const tools = ["tsc", "eslint", "prettier", "node"];
  for (const failed of [undefined, ...tools]) {
    const checked: SpawnSyncReturns<string> = spawnSync(
      "bash",
      [
        "-euo",
        "pipefail",
        "-c",
        `
    step() { printf '\\n== %s\\n' "$*"; }
    require_tool() { command -v "$1" >/dev/null; }
    tsc() { printf 'CHECK: tsc\\n'; return ${failed === "tsc" ? "73" : "0"}; }
    eslint() { printf 'CHECK: eslint\\n'; return ${failed === "eslint" ? "73" : "0"}; }
    prettier() { printf 'CHECK: prettier\\n'; return ${failed === "prettier" ? "73" : "0"}; }
    node() { printf 'CHECK: node\\n'; return ${failed === "node" ? "73" : "0"}; }
    JS=unused
    ${lintExcel}
    lint_excel || exit $?
    ${block}
    printf 'GATE GREEN\\n'
  `,
      ],
      {
        cwd: new URL("../../", import.meta.url),
        encoding: "utf8",
      },
    );
    const status = failed === undefined ? 0 : failed === "tsc" || failed === "eslint" ? 1 : 73;
    assert.equal(checked.status, status, checked.stderr);
    assert.ok(checked.stdout.includes("CHECK: tsc"));
    assert.doesNotMatch(checked.stdout, /SKIPPED/);
    if (status === 0) {
      for (const tool of ["eslint", "prettier", "node"]) {
        assert.ok(checked.stdout.includes(`CHECK: ${tool}`), tool);
      }
      assert.ok(checked.stdout.endsWith("GATE GREEN\n"));
    } else {
      assert.doesNotMatch(checked.stdout, /GATE GREEN/);
      assert.ok(failed);
      assert.ok(checked.stdout.includes(`CHECK: ${failed}`));
      for (const later of tools.slice(tools.indexOf(failed) + 1)) {
        assert.ok(!checked.stdout.includes(`CHECK: ${later}`), later);
      }
    }
  }
  const after = await Promise.all(
    files.map((file: string): Promise<string> =>
      readFile(new URL(`../${file}`, import.meta.url), "utf8"),
    ),
  );
  assert.deepEqual(after, before);
});

await test("Given malformed lint suppression, when gate scans, then file and line fail", async (): Promise<void> => {
  const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const scanner = gate.split("<<'PY_EXCEL'\n")[1]?.split("\nPY_EXCEL")[0];
  assert.ok(scanner);
  const directive = ["eslint", "disable"].join("-");
  for (const [comment, status] of [
    [`// ${directive}`, 1],
    [`// ${directive}-next-line rule`, 1],
    [`// ${directive}-next-line rule -- justified`, 0],
  ] as const) {
    const script = `
class Sample:
    suffix = '.ts'
    def read_text(self): return ${JSON.stringify(comment)}
    def __str__(self): return 'excel/tests/sample.ts'
${scanner.replace("pathlib.Path('excel').rglob('*')", "[Sample()]")}`;
    const checked: SpawnSyncReturns<string> = spawnSync("python3", ["-I", "-c", script], {
      encoding: "utf8",
    });
    assert.equal(checked.status, status, checked.stderr);
    if (status !== 0) assert.match(checked.stderr, /excel\/tests\/sample.ts:1:/);
  }
});
