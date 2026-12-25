// Given native R records, every numbered wasm call must return identical bits.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../js/sequences.js';

const module = await WebAssembly.compile(await readFile(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
const m = await load(module);
const abi = (name, ...args) => m.exports[`rm_sequences_wasm_${name}`](...args);
const memory = m.exports.memory;
const seen = new Set();
let count = 0;
let end;
let differences = 0;
const difference = message => { if (++differences <= 20) console.error(message); };
const words = text => text === '-' ? [] : text.split(',');
for (const line of (await readFile(process.argv[3], 'utf8')).trimEnd().split('\n')) {
  if (line.startsWith('END ')) {
    assert.equal(end, undefined, 'duplicate END');
    end = Number(line.slice(4));
    continue;
  }
  assert.equal(end, undefined, 'record after END');
  const [tag, type, id, name, caseId, args, results, status, field, ...extra] = line.split('\t');
  assert.equal(tag, 'R');
  assert.equal(type, 'f64');
  assert.equal(extra.length, 0);
  assert.equal(m.functionNames[Number(id)], name, 'function number/name');
  assert.equal(Number(caseId), count + 1, 'case order');
  const input = words(args);
  const ptr = abi('args', input.length);
  assert(ptr, 'argument allocation');
  let view = new DataView(memory.buffer);
  input.forEach((word, i) => {
    assert.match(word, /^[0-9a-f]{16}$/u);
    view.setBigUint64(ptr + i * 8, BigInt(`0x${word}`), true);
  });
  const got = abi('call', Number(id));
  const resultPtr = abi('result_ptr');
  const length = abi('result_len');
  const errorPtr = abi('error_ptr');
  view = new DataView(memory.buffer);
  const bits = Array.from({ length }, (_, i) =>
    view.getBigUint64(resultPtr + i * 8, true).toString(16).padStart(16, '0'));
  const bytes = new Uint8Array(memory.buffer, errorPtr + 48, 32);
  const stop = bytes.indexOf(0);
  const detail = new TextDecoder().decode(bytes.subarray(0, stop < 0 ? 32 : stop)) || '-';
  if (got !== Number(status) || bits.join(',') !== words(results).join(',') || detail !== field)
    difference(`${name} case ${caseId}: status ${got}/${status}, field ${detail}/${field}, result bits equal: ${bits.join(',') === words(results).join(',')}`);
  seen.add(Number(id));
  count++;
}
assert.equal(count, end, 'END count');
assert(count > 0, 'empty replay');
// values.tsv covers the first 38 functions; wasm/tests/named.mjs replays the others.
assert.equal(seen.size, 38, 'every fixture function needs a record');
for (const [member, name, args] of [
  ['fibonacci', 'fibonacci', [10]],
  ['divisorSigma', 'divisor_sigma', [2, 12n]],
  ['binomialTransform', 'binomial_transform', [[1n, -2n, 3n], 3]],
]) assert.deepEqual(m.f64[member](...args), m.f64.call(name, args), member);
if (differences) throw new Error(`${differences} replay differences`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
// SVERIF D5.8 to D5.11 and D5.21 (wasm): fresh oracle points, names, statuses, wide arguments.
const { freshReplay } = await import('./fresh-replay.mjs');
console.log(await freshReplay(m));
