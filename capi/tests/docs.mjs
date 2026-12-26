// Given the C page, when its programs run, then every captured output is exact.
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { readFile, mkdir, writeFile } from 'node:fs/promises';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const run = promisify(execFile);
const root = new URL('../../', import.meta.url);
const page = await readFile(new URL('docs/c-api.md', root), 'utf8');
const header = await readFile(new URL('capi/include/ricemath_sequences.h', root), 'utf8');

export function checkPage(text, names) {
  const sections = ['Install', 'Quick start', 'Functions', 'Errors', 'Number types', 'Accuracy', 'Release notes', 'Help', 'Technical notes'];
  let previous = -1;
  for (const section of sections) {
    const at = text.indexOf(`\n## ${section}\n`);
    assert(at > previous, `missing or misplaced ${section}`);
    previous = at;
  }
  assert(text.indexOf('**Languages:**') >= 0);
  assert(text.indexOf('**Languages:**') < text.indexOf('\n## Install\n'));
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
  assert(!text.includes('ricemath-sequences-rust'));
  assert(text.trimEnd().endsWith('<!-- user-page -->'));
}

test('Given the C page, when compared with the header, then every declaration and function section exists', () => {
  const declarations = [...header.matchAll(/^.* (rm_sequences_(\w+))\([^\n]*;/gmu)];
  assert.equal(declarations.length, 59);
  checkPage(page, declarations.map(([, , name]) => name));
  for (const [declaration, symbol, name] of declarations) {
    assert(page.includes(declaration), symbol);
    assert(page.includes(`### \`${name}\``), symbol);
    const section = page.split(`### \`${name}\``)[1]?.split('\n### ')[0];
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert(section?.includes(`**${label}:**`), `${symbol}: missing ${label}`);
    }
    assert(section?.includes('| Name | Type | Unit | Meaning | Limits |'), symbol);
    assert(page.includes(`](#${name})`), symbol);
  }
});

test('Given every C example, when compiled and run, then its output equals the following block', { timeout: 59000 }, async () => {
  const examples = [...page.matchAll(/```c\n([\s\S]*?)```\n\n```text\n([\s\S]*?)```/gu)];
  assert.equal(examples.length, 61);
  assert.equal(examples.length, [...page.matchAll(/```c\n/gu)].length);
  const dir = new URL('target/capi/docs/', root);
  await mkdir(dir, { recursive: true });
  const source = examples.map(([, code], i) => code.replace('int main(void)', `int example_${i}(void);\nint example_${i}(void)`)).join('\n');
  const dispatch = examples.map((_, i) => `case ${i}: return example_${i}();`).join('\n');
  await writeFile(new URL('examples.c', dir), `${source}\nint main(int argc, char **argv) {\nif (argc != 2) return 1;\nswitch (atoi(argv[1])) {\n${dispatch}\ndefault: return 1;\n}\n}\n`);
  const executable = fileURLToPath(new URL('examples', dir));
  await run('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I', 'capi/include',
    fileURLToPath(new URL('examples.c', dir)), 'target/release/libricemath_sequences_capi.a',
    '-ldl', '-lpthread', '-lm', '-o', executable], { cwd: fileURLToPath(root), timeout: 20000 });
  for (const [i, [, code, expected]] of examples.entries()) {
    const { stdout, stderr } = await run(executable, [String(i)], { timeout: 1000 });
    assert.equal(stderr, '', code);
    assert.equal(stdout, expected, code);
  }
});
