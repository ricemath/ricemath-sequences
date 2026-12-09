// Given wasm/js/README.md, when this test runs, then the first Node example prints the output of its
// comments, the sections are in order, every link starts with https:// and no line names the old repository.
// Run: node --test wasm/tests/readme.mjs [built wasm file]
// The wasm file is the argument, else wasm/js/sequences.wasm, else target/wasm/ricemath_sequences_wasm.wasm.
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { copyFile, mkdir, mkdtemp, readFile, rm, stat, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const run = promisify(execFile);
const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const readme = await readFile(join(pkgDir, 'README.md'), 'utf8');
const SECTIONS = ['# @ricemath/sequences', '## Install', '## Example (Node)', '## Example (browser)',
  '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

/** @param {string} text @returns {string[]} */
function oldNameLines(text) {
  return text.split('\n').map((line, i) => (line.includes('ricemath-sequences-rust') ? `line ${i + 1}: ${line}` : ''))
    .filter(Boolean);
}

/** @param {string} text @returns {string[]} */
function badLinks(text) {
  const found = [...text.matchAll(/\]\(([^)\s]*)\)/gu)].map(m => m[1] ?? '');
  found.push(...[...text.matchAll(/<(?:a\s[^>]*href=")([^"]*)"/gu)].map(m => m[1] ?? ''));
  return found.filter(link => !link.startsWith('https://'));
}

/** @param {string} text @returns {string} */
function firstNodeExample(text) {
  const start = text.indexOf('## Example (Node)');
  const m = /```js\n([\s\S]*?)```/u.exec(text.slice(start));
  assert(m && start >= 0, 'README has no js block in the section Example (Node)');
  return m[1] ?? '';
}

/** @param {string} path @returns {Promise<boolean>} */
const exists = path => stat(path).then(() => true, () => false);

test('sections are in the order of the row', () => {
  const headings = readme.split('\n').filter(line => /^#{1,2} /u.test(line));
  assert.deepEqual(headings, SECTIONS);
});

test('every link starts with https:// and no line names ricemath-sequences-rust', () => {
  assert.deepEqual(badLinks(readme), []);
  assert.deepEqual(oldNameLines(readme), []);
});

test('the checks fail on a bad line and name it', () => {
  assert.deepEqual(oldNameLines('a\nsee ricemath-sequences-rust here'), ['line 2: see ricemath-sequences-rust here']);
  assert.deepEqual(badLinks('[x](docs/wasm.md) [y](https://example.com/a)'), ['docs/wasm.md']);
});

test('the first Node example prints the output of its comments', async () => {
  const wasmArg = process.argv.slice(2).find(a => a.endsWith('.wasm'));
  const candidates = [wasmArg, join(pkgDir, 'sequences.wasm'), join(root, 'target/wasm/ricemath_sequences_wasm.wasm')];
  let wasm;
  for (const c of candidates) if (c && await exists(c)) { wasm = c; break; }
  assert(wasm, 'no built wasm file: run wasm/build-npm.sh or the gate WebAssembly step first');
  const code = firstNodeExample(readme);
  const expected = code.split('\n').filter(line => line.includes('console.log('))
    .map(line => /\/\/ (.*)$/u.exec(line)?.[1]?.trim());
  assert(expected.length >= 2 && expected.every(Boolean), 'each console.log line needs an expected-output comment');
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-readme-'));
  try {
    const dir = join(tmp, 'node_modules/@ricemath/sequences');
    await mkdir(dir, { recursive: true });
    for (const f of ['package.json', 'sequences.js', 'sequences.d.ts']) await copyFile(join(pkgDir, f), join(dir, f));
    await copyFile(wasm, join(dir, 'sequences.wasm'));
    await writeFile(join(tmp, 'example.mjs'), code);
    const { stdout } = await run(process.execPath, [join(tmp, 'example.mjs')], { cwd: tmp });
    assert.deepEqual(stdout.trimEnd().split('\n'), expected);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});
