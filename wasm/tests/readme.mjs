// Given wasm/js/README.md, when this test runs, then every link is absolute or a # link inside the page, both Node programs of the quick start print the output of
// their comments, each function example prints the text block after it, the sections are in order, every link
// starts with https:// and no line names the old repository. The browser program needs a page and a server: its
// call (`totient(36n)`) is the example of the function `totient`, which this test runs.
// Run: node --test wasm/tests/readme.mjs [built wasm file]
// The wasm file is the argument, else wasm/js/sequences.wasm, else target/wasm/ricemath_sequences_wasm.wasm.
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { copyFile, mkdir, mkdtemp, readFile, rm, stat, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { format, promisify } from 'node:util';

const run = promisify(execFile);
const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const readme = await readFile(join(pkgDir, 'README.md'), 'utf8');
const SECTIONS = ['# @ricemath/sequences, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Functions', '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

/** @param {string} text @returns {string[]} */
function oldNameLines(text) {
  return text.split('\n').map((line, i) => (line.includes('ricemath-sequences-rust') ? `line ${i + 1}: ${line}` : ''))
    .filter(Boolean);
}

/** @param {string} text @returns {string[]} */
function badLinks(text) {
  const found = [...text.matchAll(/\]\(([^)\s]*)\)/gu)].map(m => m[1] ?? '');
  found.push(...[...text.matchAll(/<(?:a\s[^>]*href=")([^"]*)"/gu)].map(m => m[1] ?? ''));
  return found.filter(link => !link.startsWith('https://') && !link.startsWith('#'));
}

/** @param {string} text @returns {string[]} the js blocks of the Node programs of the quick start */
function nodePrograms(text) {
  const start = text.indexOf('## Quick start');
  const end = text.indexOf('\n## Functions');
  assert(start >= 0 && end > start, 'README has no Quick start section');
  const blocks = [...text.slice(start, end).matchAll(/```js\n([\s\S]*?)```/gu)].map(m => m[1] ?? '');
  assert(blocks.length === 3, 'Quick start needs 3 js blocks: a result, an error and the browser');
  return blocks.slice(0, 2);
}

/** @param {string} text @returns {{name: string, code: string, want: string}[]} the function examples */
function functionExamples(text) {
  const start = text.indexOf('\n## Functions');
  const end = text.indexOf('\n## Errors');
  const body = text.slice(start, end);
  return [...body.matchAll(/\n### `(\w+)`\n[\s\S]*?\*\*Example:\*\*\n\n```js\n([\s\S]*?)```\n\n```text\n([\s\S]*?)```/gu)]
    .map(m => ({ name: m[1] ?? '', code: m[2] ?? '', want: (m[3] ?? '').trimEnd() }));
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

/** @returns {Promise<string>} the path of the built wasm file */
async function findWasm() {
  const wasmArg = process.argv.slice(2).find(a => a.endsWith('.wasm'));
  const candidates = [wasmArg, join(pkgDir, 'sequences.wasm'), join(root, 'target/wasm/ricemath_sequences_wasm.wasm')];
  for (const c of candidates) if (c && await exists(c)) return c;
  throw new Error('no built wasm file: run wasm/build-npm.sh or the gate WebAssembly step first');
}

test('the Node programs of the quick start print the output of their comments', async () => {
  const wasm = await findWasm();
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-readme-'));
  try {
    const dir = join(tmp, 'node_modules/@ricemath/sequences');
    await mkdir(dir, { recursive: true });
    for (const f of ['package.json', 'sequences.js', 'sequences.d.ts']) await copyFile(join(pkgDir, f), join(dir, f));
    await copyFile(wasm, join(dir, 'sequences.wasm'));
    for (const [i, code] of nodePrograms(readme).entries()) {
      const expected = code.split('\n').filter(line => line.includes('console.log('))
        .map(line => /\/\/ (.*)$/u.exec(line)?.[1]?.trim());
      assert(expected.length >= 2 && expected.every(Boolean), 'each console.log line needs an expected-output comment');
      await writeFile(join(tmp, `example${i}.mjs`), code);
      const { stdout } = await run(process.execPath, [join(tmp, `example${i}.mjs`)], { cwd: tmp });
      assert.deepEqual(stdout.trimEnd().split('\n'), expected);
    }
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});

test('each function has a section and its example prints the text block after it', async () => {
  const { load, SequencesError } = await import(join(pkgDir, 'sequences.js'));
  const m = await load(await readFile(await findWasm()));
  const examples = functionExamples(readme);
  assert.deepEqual(examples.map(e => e.name).sort(), [...m.functionNames].map(n => n.replace(/_(\w)/gu, (_, c) => c.toUpperCase())).sort());
  const AsyncFunction = (async () => {}).constructor;
  for (const { name, code, want } of examples) {
    /** @type {string[]} */
    const lines = [];
    const fake = { log: (/** @type {unknown[]} */ ...a) => lines.push(format(...a)) };
    await new AsyncFunction('m', 'console', 'SequencesError', code)(m, fake, SequencesError);
    assert.equal(lines.join('\n'), want, name);
  }
});

test('each function section has the parts of the row', () => {
  const body = readme.slice(readme.indexOf('\n## Functions'), readme.indexOf('\n## Errors'));
  const sections = body.split('\n### ').slice(1);
  assert.equal(sections.length, 38);
  for (const sec of sections) {
    for (const part of ['**In plain words:**', '**Call:**', '**Inputs:**', '| Name | Type | Unit | Meaning | Limits |',
      '**Result:**', '**Errors:**', '**Example:**', '**Method:**']) assert(sec.includes(part), `${sec.split('\n')[0]}: no ${part}`);
  }
});
