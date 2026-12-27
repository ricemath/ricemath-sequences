import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { display } from "../examples/example.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string): string {
  const marked = document.indexOf(marker);
  assert.ok(marked >= 0, "Excel example output marker is missing");
  const opening = `\`\`\`${language}\n`;
  const start = document.indexOf(opening, marked);
  assert.ok(start >= 0, `Excel example ${language} block is missing`);
  const end = document.indexOf("\n```", start + opening.length);
  assert.ok(end >= 0, `Excel example ${language} block is not closed`);
  const content = document.slice(start + opening.length, end);
  assert.ok(content.trim(), `Excel example ${language} block is empty`);
  return `${content}\n`;
}

function compareOutput(document: string, actual: string): void {
  const expected = block(document, "text");
  const expectedLines = expected.split("\n");
  const actualLines = actual.split("\n");
  const start = document.indexOf("```text\n", document.indexOf(marker)) + "```text\n".length;
  const firstLine = document.slice(0, start).split("\n").length;
  for (let i = 0; i < Math.max(expectedLines.length, actualLines.length); i++) {
    assert.equal(actualLines[i], expectedLines[i], `docs/excel.md:${String(firstLine + i)}`);
  }
}

await test("Given the document, when the Node example runs, then its output matches every line", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const wasm = process.env.RICEMATH_SEQUENCES_WASM;
  assert.ok(wasm, "RICEMATH_SEQUENCES_WASM must name the wasm module");
  const checked = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("../examples/example.ts", import.meta.url)),
      wasm,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(checked.status, 0, checked.stderr);
  compareOutput(document, checked.stdout);
});

await test("Given one changed output line, when compared, then the diagnostic names that line", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const expected = block(document, "text");
  const lines = expected.trimEnd().split("\n");
  for (const [index, line] of lines.entries()) {
    const changed = document.replace(expected, expected.replace(line, `changed ${line}`));
    const start = changed.indexOf(`changed ${line}`);
    const lineNumber = changed.slice(0, start).split("\n").length;
    assert.throws(
      (): void => {
        compareOutput(changed, expected);
      },
      (error: unknown): boolean =>
        error instanceof Error && error.message.includes(`docs/excel.md:${String(lineNumber)}`),
      `changed output line ${String(index + 1)}`,
    );
  }
});

await test("Given the example source, when the ts block is read, then it is an exact copy", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const source = await readFile(new URL("../examples/example.ts", import.meta.url), "utf8");
  assert.equal(block(document, "ts"), source);
});

await test("Given metadata, when the guide is read, then every id and required section is documented", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const metadata = JSON.parse(
    await readFile(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`| \`SEQUENCES.${id}\` |`), `missing function table row: ${id}`);
  }
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(` ${section}\n`), `missing section: ${section}`);
  }
  assert.match(document, /by hand on your computer/i);
  assert.doesNotMatch(document, /owner steps/i);
  assert.doesNotMatch(document, /TODO/);
});

await test("Given the README, when Languages is read, then it links to the Excel guide once", async (): Promise<void> => {
  const readme = await readFile(new URL("../../README.md", import.meta.url), "utf8");
  assert.equal(
    readme
      .split("\n")
      .filter(
        (line: string): boolean =>
          line.startsWith("**Languages:** ") &&
          line.includes(
            "[Excel](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md)",
          ),
      ).length,
    1,
  );
});

await test("Given numeric and text cells, when displayed, then precision and exact text are preserved", (): void => {
  assert.equal(display(1234567890123), "1.23456789012e+12");
  assert.equal(display("12345678901234567890"), "12345678901234567890");
  assert.equal(display(true), "TRUE");
  assert.equal(display(false), "FALSE");
});

await test("Given the user page, when read, then each function has a complete user contract", async (): Promise<void> => {
  const document = await readFile(documentUrl, "utf8");
  const sections = [
    ...document.matchAll(/^### `([a-z_0-9]+)`\n([\s\S]*?)(?=^### |^## |$(?![\s\S]))/gmu),
  ];
  assert.equal(sections.length, 51);
  for (const section of sections) {
    for (const field of [
      "In plain words",
      "Call",
      "Inputs",
      "Result",
      "Errors",
      "Example",
      "Method",
    ]) {
      assert.ok(section[2]?.includes(`**${field}:**`), `${section[1] ?? "unknown"}: ${field}`);
    }
  }
  assert.ok(document.includes("## Number types\n\nExcel"));
  assert.ok(document.trimEnd().endsWith("<!-- user-page -->"));
});
