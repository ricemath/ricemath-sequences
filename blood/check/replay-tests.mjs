// Exercise the compiled replay against runtime Rust results and corrupted copies.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs';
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
run('exact runtime table', `${lines.join('\n')}\n`, true);
run('reordered complete table', [...lines].reverse().join('\n'), true);
for (let i = 0; i < lines.length; i++) {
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
