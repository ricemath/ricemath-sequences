// Exercise the compiled replay against runtime Rust results and corrupted copies.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync, mkdtempSync, existsSync, readdirSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { performance } from 'node:perf_hooks';

const binary = resolve(process.argv[2] ?? 'target/blood/replay');
const table = resolve(process.argv[3] ?? 'target/blood/table.tsv');
const lines = readFileSync(table, 'utf8').trimEnd().split('\n');
const directory = mkdtempSync(join(dirname(table), 'replay-tests-'));
let tests = 0;
function run(name, contents, success = false) {
  const file = join(directory, `${tests++}.tsv`);
  writeFileSync(file, contents);
  const start = performance.now();
  const result = spawnSync(binary, [file], { encoding: 'utf8', timeout: 55000 });
  assert.ifError(result.error);
  assert(performance.now() - start < 60000, `${name}: exceeded one minute`);
  if (success) {
    assert.equal(result.status, 0, `${name}: ${result.stderr}`);
    assert.equal(result.stdout, `Compared ${lines.length} lines\n`);
  } else {
    assert.notEqual(result.status, 0, name);
    assert.match(result.stdout, /^ERROR: the Blood functions and the table/m, name);
  }
}
assert(lines.length > 0);
const identities = new Set(lines.map(line => line.slice(0, line.lastIndexOf('\t'))));
assert.equal(identities.size, lines.length, 'Rust table duplicates a case');
// Read fixture inputs only; reference results still come exclusively from Rust at runtime.
const fixtures = resolve('tests/fixtures/values.tsv');
if (existsSync(fixtures)) {
  for (const row of readFileSync(fixtures, 'utf8').split('\n')) {
    const [name, args] = row.split('\t');
    if (['berlekamp_massey', 'guess_linear_recurrence', 'euler_transform', 'inverse_euler_transform', 'linear_recurrence_nth', 'linear_recurrence_nth_mod', 'binomial_transform', 'inverse_binomial_transform', 'mobius_transform', 'inverse_mobius_transform'].includes(name)) {
      assert(identities.has(`${name}\t${args.split(';').join('\t')}`), `missing fixture input ${args}`);
    } else if (name === 'partitions_into' || name === 'distinct_partitions_into' || name === 'fibonacci' || name === 'lucas' || name === 'fibonacci_into') {
      for (const suffix of ['', '_u128']) assert(identities.has(`${name}${suffix}\t${args}`));
    } else if (['totient', 'mobius', 'divisor_count', 'omega', 'big_omega'].includes(name)) {
      assert(identities.has(`${name}\t${args}`), `missing fixture input ${name} ${args}`);
    } else if (name === 'divisor_sigma') {
      for (const suffix of ['', '_u128']) assert(identities.has(`${name}${suffix}\t${args.split(';').join('\t')}`));
    } else if (['factorial', 'double_factorial', 'subfactorial'].includes(name)) {
      for (const suffix of ['', '_u128']) assert(identities.has(`${name}${suffix}\t${args}`), `missing fixture input ${name} ${args}`);
    } else if (name === 'polygonal' || name === 'pyramidal') {
      for (const suffix of ['', '_u128']) assert(identities.has(`${name}${suffix}\t${args.split(';').join('\t')}`), `missing fixture input ${name} ${args}`);
    } else if (name === 'polygonal_index') {
      assert(identities.has(`${name}\t${args.split(';').join('\t')}`), `missing fixture input ${name} ${args}`);
    } else if (['binomial', 'stirling1', 'stirling2', 'catalan', 'bell'].includes(name)) {
      for (const suffix of ['', '_u128']) assert(identities.has(`${name}${suffix}\t${args.split(';').join('\t')}`), `missing fixture input ${name} ${args}`);
    } else if (name === 'fibonacci_index') {
      assert(identities.has(`${name}\t${args}`));
    }
  }
}
for (const name of ['berlekamp_massey', 'partitions_into', 'distinct_partitions_into', 'partitions_into_u128', 'distinct_partitions_into_u128', 'fibonacci', 'fibonacci_u128', 'lucas', 'lucas_u128', 'fibonacci_into', 'fibonacci_into_u128', 'fibonacci_index', 'guess_linear_recurrence', 'binomial', 'binomial_u128', 'catalan', 'catalan_u128', 'bell', 'bell_u128', 'stirling2', 'stirling2_u128', 'stirling1', 'stirling1_u128', 'motzkin', 'motzkin_u128', 'schroeder_large', 'schroeder_large_u128', 'schroeder_small', 'schroeder_small_u128', 'zigzag_work_len', 'zigzag', 'zigzag_u128', 'bernoulli', 'genocchi']) {
  assert(lines.filter(line => line.startsWith(`${name}\t`)).length >= 3, name);
}
// Given each public native function, require runtime cases; a new function cannot
// silently escape comparison when the manually maintained identities omit it.
for (const file of readdirSync('blood/sequences')) {
  if (!file.endsWith('.blood') || file.endsWith('_tests.blood')) continue;
  const source = readFileSync(join('blood/sequences', file), 'utf8');
  for (const match of source.matchAll(/^pub fn (\w+)\(/gm)) {
    const name = match[1] === 'error_message' ? 'error' : match[1];
    assert(lines.filter(line => line.startsWith(`${name}\t`)).length >= 3, `public function lacks cases: ${name}`);
  }
}
run('exact runtime table', `${lines.join('\n')}\n`, true);
run('reordered complete table', [...lines].reverse().join('\n'), true);
// Every fifth line, and the first line of each function, keeps the run under one minute.
const firstOfName = new Set();
for (let i = 0; i < lines.length; i++) {
  const name = lines[i].split('\t')[0];
  const first = !firstOfName.has(name);
  firstOfName.add(name);
  if (!first && i % 5 !== 0) continue;
  run(`missing individual line ${i}`, lines.filter((_, j) => j !== i).join('\n'));
}
run('duplicate individual line', [...lines, lines[0]].join('\n'));
const changed = [...lines];
changed[0] = changed[0].replace(/0;\[\]$/, '1;[]');
assert.notEqual(changed[0], lines[0]);
run('changed result bit', changed.join('\n'));
const changedInput = [...lines];
changedInput[0] = changedInput[0].replace('1000000007', '1000000009');
assert.notEqual(changedInput[0], lines[0]);
run('changed input', changedInput.join('\n'));
run('unknown function', `${lines.join('\n')}\nunknown\t0\t0`);
for (const name of new Set(lines.map(line => line.split('\t')[0]))) {
  run(`missing function ${name}`, lines.filter(line => !line.startsWith(`${name}\t`)).join('\n'));
}
run('changed error reason', lines.map(line => line.startsWith('error\tOverflow\t') ? `${line} altered` : line).join('\n'));
run('malformed row', `${lines.join('\n')}\nmalformed`);
run('empty table', '');
run('blank interior row', `${lines[0]}\n\n${lines.slice(1).join('\n')}`);
console.log(`Blood replay: ${tests} checks passed; ${lines.length} runtime cases compared`);
