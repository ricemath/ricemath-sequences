import {
  readFileSync,
  writeFileSync,
  mkdirSync,
  readdirSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { resolve, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const excel = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const root = resolve(excel, "..");
const read = (path) => readFileSync(join(excel, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: /Cell|\|/.test(type) ? "any" : type.replace(/\[\]/g, "").trim(),
  dimensionality: type.includes("[][]") ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(excel, "src"))
    .filter((name) => name.endsWith(".ts"))
    .sort()) {
    const source = read(`src/${file}`);
    const blocks = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\):\s*([^\{]+)\{/g;
    for (const [, block, name, signature, returns] of source.matchAll(blocks)) {
      const lines = block.split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const id = lines.join("\n").match(/@customfunction\s+(\w+)/)?.[1];
      if (!id) continue;
      const description = lines
        .slice(
          0,
          lines.findIndex((line) => line.startsWith("@")),
        )
        .join(" ")
        .trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = signature
        .split(",")
        .map((part) => part.trim())
        .filter(Boolean)
        .map((part) => {
          const [param, type] = part.split(":").map((text) => text.trim());
          const text = lines
            .find((line) => line.startsWith(`@param ${param} `))
            ?.slice(`@param ${param} `.length)
            .trim();
          if (!text) fail(`${id}: missing @param ${param} text`);
          return { name: param, description: text, ...shape(type) };
        });
      if (functions.some((fn) => fn.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(returns) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = `${JSON.stringify(data, null, 2)}\n`;
  if (check) {
    const actual = read("generated/functions.json");
    if (actual !== expected) {
      const lines = actual.split("\n");
      const expectedLines = expected.split("\n");
      const difference = expectedLines.findIndex((line, i) => line !== lines[i]);
      const index = difference < 0 ? expectedLines.length : difference;
      const offset = expected
        .split("\n")
        .slice(0, index + 1)
        .join("\n");
      const id = [...offset.matchAll(/"id": "([^"]+)"/g)].at(-1)?.[1] ?? "metadata";
      fail(`${id}: functions.json differs at line ${index + 1}`);
    }
  } else {
    mkdirSync(join(excel, "generated"), { recursive: true });
    writeFileSync(join(excel, "generated/functions.json"), expected);
  }
}
// Validate the manifest's XML subset without a parser dependency; reject DTDs and entities.
function xmlTree(xml) {
  const stack = [];
  const nodes = [];
  const tokens = xml.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== xml) fail("invalid XML token");
  for (const token of tokens) {
    if (token.startsWith("<!--") || token.startsWith("<?")) continue;
    if (!token.startsWith("<")) {
      if (token.includes("&") || (!stack.length && token.trim())) fail("invalid XML text");
      if (stack.length) stack.at(-1).text += token;
      continue;
    }
    const closing = token.match(/^<\/([\w:.-]+)\s*>$/);
    if (closing) {
      if (stack.pop()?.name !== closing[1]) fail("invalid XML closing tag");
      continue;
    }
    const open = token.match(/^<([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*"[^"<&]*")*)\s*(\/?)>$/);
    if (!open) fail("invalid XML tag");
    const attrs = [...open[2].matchAll(/([\w:.-]+)\s*=\s*"([^"]*)"/g)];
    if (new Set(attrs.map((attr) => attr[1])).size !== attrs.length)
      fail("duplicate XML attribute");
    const node = {
      name: open[1],
      attrs: Object.fromEntries(attrs.map((attr) => [attr[1], attr[2]])),
      text: "",
    };
    if (!stack.length && nodes.length) fail("multiple XML roots");
    nodes.push(node);
    if (!open[3]) stack.push(node);
  }
  if (stack.length || nodes[0]?.name !== "OfficeApp") fail("invalid XML root");
  return nodes;
}
const resources = new Map([
  ["excel/src/functions.html", "src/functions.html"],
  ["excel/src/register.js", "src/register.ts"],
  ["excel/generated/functions.json", "generated/functions.json"],
]);
function checkManifest() {
  const nodes = xmlTree(read("manifest.xml"));
  const text = (name) => nodes.find((node) => node.name === name)?.text.trim();
  if (!/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(text("Id") ?? ""))
    fail("invalid Id GUID");
  if (text("Version") !== `${JSON.parse(read("package.json")).version}.0`) fail("Version mismatch");
  if (
    !nodes.some(
      (node) =>
        node.name === "bt:String" &&
        node.attrs.id === "Namespace" &&
        node.attrs.DefaultValue === "SEQUENCES",
    )
  )
    fail("namespace must be SEQUENCES");
  const ids = new Set(nodes.map((node) => node.attrs.id).filter(Boolean));
  for (const node of nodes) {
    if (node.attrs.resid && !ids.has(node.attrs.resid))
      fail(`missing resource ${node.attrs.resid}`);
    const url = node.attrs.DefaultValue ?? node.attrs.Default;
    if (node.name !== "bt:Url" && node.name !== "SourceLocation") continue;
    if (!url?.startsWith("https://localhost:3000/")) fail(`invalid resource URL ${url}`);
    const path = url.replace("https://localhost:3000/", "");
    const source = resources.get(path);
    if (!source || !existsSync(join(excel, source))) fail(`missing build resource ${url}`);
  }
}
function build(out) {
  if (!out) fail("build requires an output directory");
  checkManifest();
  functionsJson(true);
  const output = resolve(out);
  const compiled = spawnSync(
    "tsc",
    ["-p", join(excel, "tsconfig.json"), "--rootDir", root, "--outDir", output],
    { stdio: "inherit" },
  );
  if (compiled.error || compiled.status !== 0) fail(compiled.error?.message ?? "tsc failed");
  const copy = (from, to) => {
    const dest = join(output, to);
    mkdirSync(dirname(dest), { recursive: true });
    copyFileSync(join(root, from), dest);
  };
  for (const path of [
    "wasm/js/sequences.js",
    "wasm/js/package.json",
    "excel/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    copy(path, path);
  const wasm = "target/wasm/ricemath_sequences_wasm.wasm";
  if (!existsSync(join(root, wasm))) fail(`required wasm module missing: ${wasm}`);
  copy(wasm, "excel/src/ricemath_sequences_wasm.wasm");
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json") functionsJson(argument === "--check");
  else if (command === "check-manifest") checkManifest();
  else if (command === "build") build(argument);
  else fail("expected functions-json [--check], check-manifest, or build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
