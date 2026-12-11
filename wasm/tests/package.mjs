// Given the npm package folder filled by wasm/build-npm.sh, when it is packed and installed from the
// tarball, then load() with no argument and load(bytes) both work and the tarball holds only "files".
// Run: wasm/build-npm.sh && node --test wasm/tests/package.mjs
import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const run = promisify(execFile);
const root = fileURLToPath(new URL('../../', import.meta.url));
const pkgDir = join(root, 'wasm/js');
const pkg = JSON.parse(await readFile(join(pkgDir, 'package.json'), 'utf8'));
const EXPECTED = ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'package.json',
  'sequences.d.ts', 'sequences.js', 'sequences.wasm'];

test('package.json: public, version of the root Cargo.toml, files list', async () => {
  assert.equal('private' in pkg, false);
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const version = /^\[package\][^[]*?^version\s*=\s*"([^"]+)"/msu.exec(cargo)?.[1];
  assert.equal(pkg.version, version);
  assert.equal(pkg.name, '@ricemath/sequences');
  assert.deepEqual([...pkg.files].sort(), EXPECTED.filter(f => f !== 'package.json'));
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
  assert.match(cargo, new RegExp(`^repository\\s*=\\s*"${pkg.repository.url.replace(/^git\+|\.git$/gu, '')}"`, 'mu'));
});

test('package.json: repository, homepage, bugs and version agree with the root Cargo.toml', async () => {
  const cargo = await readFile(join(root, 'Cargo.toml'), 'utf8');
  const repository = /^repository\s*=\s*"([^"]+)"/mu.exec(cargo)?.[1];
  assert(repository, 'root Cargo.toml: repository field is missing');
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'package.json field repository.url');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'package.json field repository.directory');
  assert(String(pkg.homepage ?? '').startsWith(repository), 'package.json field homepage');
  assert(String(pkg.bugs?.url ?? '').startsWith(repository), 'package.json field bugs.url');
  assert(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'package.json field keywords');
  const version = /^\[package\][^[]*?^version\s*=\s*"([^"]+)"/msu.exec(cargo)?.[1];
  assert.equal(pkg.version, version, 'package.json field version');
});

test('npm tarball contents do not name the old repository', async () => {
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-npm-old-'));
  try {
    const { stdout } = await run('npm', ['pack', '--json', '--pack-destination', tmp], { cwd: pkgDir });
    const [packed] = JSON.parse(stdout);
    await run('tar', ['-xzf', join(tmp, packed.filename), '-C', tmp]);
    for (const f of packed.files) {
      const text = await readFile(join(tmp, 'package', f.path)).catch(() => Buffer.alloc(0));
      assert(!text.includes('ricemath-sequences-rust'), `tarball file ${f.path} names ricemath-sequences-rust`);
    }
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});

test('build-npm.sh output: the wasm module and the licence files are in wasm/js/', async () => {
  const wasm = await readFile(join(pkgDir, 'sequences.wasm')).catch(() => null);
  assert(wasm, 'wasm/js/sequences.wasm is missing: run wasm/build-npm.sh first');
  assert.deepEqual([...wasm.subarray(0, 4)], [0, 0x61, 0x73, 0x6d], 'wasm magic');
  for (const name of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'])
    assert.equal(await readFile(join(pkgDir, name), 'utf8'), await readFile(join(root, name), 'utf8'), name);
});

test('build-npm.sh copies are git-ignored', async () => {
  for (const name of ['sequences.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'])
    await run('git', ['check-ignore', '--quiet', join('wasm/js', name)], { cwd: root });
});

test('npm.yml: tag npm-v*, OIDC only, npm publish --access public, actions pinned by sha', async () => {
  const yml = await readFile(join(root, '.github/workflows/npm.yml'), 'utf8');
  assert.match(yml, /^ {4}tags: \['npm-v\*'\]$/mu);
  assert.match(yml, /^ {2,6}id-token: write$/mu);
  assert.match(yml, /^ {6}- run: npm publish (--provenance )?--access public$/mu);
  assert.doesNotMatch(yml, /secrets\.|NPM_TOKEN|NODE_AUTH_TOKEN/u);
  const uses = [...yml.matchAll(/uses: (\S+)(.*)$/gmu)];
  assert(uses.length >= 2);
  for (const [, action, comment] of uses) {
    assert.match(action ?? '', /^[\w.-]+\/[\w./-]+@[0-9a-f]{40}$/u, `${action} pinned`);
    assert.match(comment ?? '', /^ # v\d/u, `${action} version comment`);
  }
});

test('npm pack tarball installs; load() and load(bytes) give the fixture value', async () => {
  const tmp = await mkdtemp(join(tmpdir(), 'ricemath-npm-'));
  try {
    const { stdout } = await run('npm', ['pack', '--json', '--pack-destination', tmp], { cwd: pkgDir });
    const [packed] = JSON.parse(stdout);
    assert.deepEqual(packed.files.map((/** @type {{path: string}} */ f) => f.path).sort(), EXPECTED);
    const app = join(tmp, 'app');
    await run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
      '--prefix', app, join(tmp, packed.filename)]);
    // Fixture columns: function, args, error, value of route O, value of route X. Take the
    // fibonacci row with no error and the largest n that fits u64 (n <= 93).
    const rows = (await readFile(join(root, 'tests/fixtures/values.tsv'), 'utf8')).split('\n')
      .map(line => line.split('\t'))
      .filter(([name, n, error]) => name === 'fibonacci' && error === '-' && Number(n) <= 93)
      .sort((p, q) => Number(p[1]) - Number(q[1]));
    const [, n, , value] = rows.at(-1) ?? [];
    assert(n !== undefined && value !== undefined, 'fixture fibonacci row');
    const probe = join(app, 'probe.mjs');
    await writeFile(probe, `import { readFile } from 'node:fs/promises';
import { load } from '@ricemath/sequences';
const wasm = new URL('./node_modules/@ricemath/sequences/sequences.wasm', import.meta.url);
const a = await load();
const b = await load(await readFile(wasm));
console.log(JSON.stringify([String(a.f64.fibonacci(${Number(n)})), String(b.f64.fibonacci(${Number(n)})),
  a.version, a.functionNames.length]));
`);
    const out = JSON.parse((await run(process.execPath, [probe], { cwd: app })).stdout);
    assert.equal(out[0], value, 'load() with no argument');
    assert.equal(out[1], value, 'load(bytes)');
    assert.equal(out[2], pkg.version, 'module version');
    assert(out[3] > 0);
  } finally {
    await rm(tmp, { recursive: true, force: true });
  }
});
