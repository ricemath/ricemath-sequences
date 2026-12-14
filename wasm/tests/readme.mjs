// Given both user pages, when the gate runs, then their sections and executable examples agree.
import assert from 'node:assert/strict';
import { copyFile, mkdir, readFile, writeFile } from 'node:fs/promises';
import { execFile } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { test } from 'node:test';
import '../../capi/tests/docs.mjs';

const root = new URL('../../', import.meta.url);
const page = await readFile(new URL('wasm/js/README.md', root), 'utf8');
const declarations = await readFile(new URL('wasm/js/sequences.d.ts', root), 'utf8');
const methods = [...declarations.split('export interface Functions {')[1].split('\n}')[0].matchAll(/^  (\w+)\([^\n]+;/gmu)].map(m => m[1]).filter(n => n !== 'call');
const sections = ['Install', 'Quick start', 'Functions', 'Errors', 'Number types', 'Accuracy', 'Release notes', 'Help', 'Technical notes'];

export function checkPage(text, names) {
  let previous = -1;
  for (const section of sections) {
    const at = text.indexOf(`\n## ${section}\n`);
    assert(at > previous, `missing or misplaced ${section}`);
    previous = at;
  }
  for (const name of names) {
    const section = text.split(`\n### \`${name}\``)[1]?.split('\n### ')[0];
    assert(section, `missing ${name}`);
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert(section.includes(`**${label}:**`), `${name}: missing ${label}`);
    }
    assert(section.includes('| Name | Type | Unit | Meaning | Limits |'), `${name}: no input table`);
    assert(text.includes(`](#${name.toLowerCase()})`), `${name}: missing index link`);
  }
  for (const [, link] of text.matchAll(/\]\(([^)]+)\)/gu)) {
    assert(link.startsWith('https://') || link.startsWith('#'), `relative link ${link}`);
  }
  assert(text.trimEnd().endsWith('<!-- user-page -->'));
}

test('Given the JavaScript page, when read, then all functions have the required user sections', () => {
  checkPage(page, methods);
});

test('Given a broken page, when checked, then missing sections and relative links fail', () => {
  assert.throws(() => checkPage(page.replace('**Method:**', '**Other:**'), methods));
  assert.throws(() => checkPage(`${page}\n[x](relative.md)`, methods));
});

test('Given every JavaScript example, when run, then its output equals the following block', async () => {
  const examples = [...page.matchAll(/```js\n([\s\S]*?)```\n\n```text\n([\s\S]*?)```/gu)];
  assert.equal(examples.length, methods.length + 3);
  assert.equal(examples.length, [...page.matchAll(/```js\n/gu)].length);
  const dir = new URL('target/wasm/docs/', root);
  const pkg = new URL('node_modules/@ricemath/sequences/', dir);
  await mkdir(pkg, { recursive: true });
  for (const name of ['package.json', 'sequences.js', 'sequences.d.ts']) {
    await copyFile(new URL(`wasm/js/${name}`, root), new URL(name, pkg));
  }
  const wasm = new URL('target/wasm/ricemath_sequences_wasm.wasm', root);
  await copyFile(wasm, new URL('sequences.wasm', pkg));
  const run = promisify(execFile);
  for (const [i, [, source, expected]] of examples.entries()) {
    // The browser has no gate runtime; replay fetch with the same local module bytes.
    const shim = source.includes('fetch(') ? `
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
globalThis.fetch = async url => {
  assert.equal(url, '/assets/sequences.wasm');
  const bytes = await readFile(new URL('./node_modules/@ricemath/sequences/sequences.wasm', import.meta.url));
  return { arrayBuffer: async () => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) };
};
` : '';
    const file = new URL(`example-${i}.mjs`, dir);
    await writeFile(file, shim + source);
    const { stdout, stderr } = await run(process.execPath, [fileURLToPath(file)], { timeout: 1000 });
    assert.equal(stderr, '', source);
    assert.equal(stdout, expected, source);
  }
});
