// Given tests/generated/named_numbers.tsv (read in place), every row must match the module exactly.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load } from '../js/sequences.js';

const m = await load(await readFile(process.argv[2]));
const text = await readFile(new URL('../../tests/generated/named_numbers.tsv', import.meta.url), 'utf8');
const rows = text.trimEnd().split('\n').filter(l => !l.startsWith('#') && !l.startsWith('function\t'))
  .map(l => l.split('\t'));
const fits = (v, bits) => v >= 0n && v < (1n << BigInt(bits));
const work = 400;
let checked = 0;
/** @param {string} what @param {() => unknown} f @param {unknown} want */
const same = (what, f, want) => {
  if (want === undefined) assert.throws(f, error => error.code === 'overflow', `${what} overflows`);
  else assert.deepEqual(f(), want, what);
  checked++;
};
for (const [name, index, value] of rows) {
  if (name === 'prime_count' || name === 'prime_count_work_len') {
    const x = BigInt(index);
    if (name === 'prime_count_work_len') same(`${name} ${index}`, () => m.f64.primeCountWorkLen(x), BigInt(value));
    else same(`${name} ${index}`, () => m.f64.primeCount(x, Number(m.f64.primeCountWorkLen(x))), BigInt(value));
    continue;
  }
  const n = Number(index);
  if (name === 'zigzag_work_len') { same(`${name} ${index}`, () => m.f64.zigzagWorkLen(n), BigInt(value)); continue; }
  if (name === 'bernoulli') {
    const [a, b] = value.split('/').map(BigInt);
    if (n <= 38) same(`B_${n}`, () => m.f64.bernoulli(n, work), { numerator: a, denominator: b });
    else try { assert.deepEqual({ ...m.f64.bernoulli(n, work) }, { numerator: a, denominator: b }); } catch (e) { assert.equal(e.code ?? 'overflow', 'overflow'); }
    continue;
  }
  if (name === 'genocchi') {
    if (n <= 38) same(`G_${n}`, () => m.f64.genocchi(n, work), BigInt(value));
    else try { assert.equal(m.f64.genocchi(n, work), BigInt(value)); } catch (e) { assert.equal(e.code, 'overflow'); }
    continue;
  }
  const v = BigInt(value);
  const [f64, f128] = {
    motzkin: ['motzkin', 'motzkinU128'], schroeder_large: ['schroederLarge', 'schroederLargeU128'],
    schroeder_small: ['schroederSmall', 'schroederSmallU128'], zigzag: ['zigzag', 'zigzagU128'],
  }[name];
  const args = name === 'zigzag' ? [n, work] : [n];
  same(`${name} ${index} u64`, () => m.f64[f64](...args), fits(v, 64) ? v : undefined);
  same(`${name} ${index} u128`, () => m.f64[f128](...args), fits(v, 128) ? v : undefined);
}
// One invalid input: a work buffer that is too short.
assert.throws(() => m.f64.zigzag(5, 3), error => error.code === 'invalid_input' && error.input === 'work');
assert.throws(() => m.f64.primeCount(100n, 3), error => error.code === 'invalid_input');
assert.throws(() => m.f64.motzkin(-1), error => error.code === 'bad_call');
assert(checked > 1000, `checked ${checked}`);
console.log(`named numbers: ${checked} checks`);
