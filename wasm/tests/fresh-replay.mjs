// SVERIF D5.8, D5.9, D5.10, D5.11, D5.21 (wasm part). Given the fresh oracle points of
// tests/sverif/generated/fresh_points.tsv, every wasm call returns the O column or its error kind
// (the rules of tests/sverif.rs::replay_fresh, with the u64 result limit of the wasm ABI). The 38
// wasm function names, the `.d.ts` members and their parameter names equal the `pub fn` items of
// src/. Each status value maps to its name. u64, u128 and i128 arguments above 2^53 pass through
// wasm unchanged. Run: node wasm/tests/fresh-replay.mjs <module.wasm>; replay.mjs also runs it.
import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { STATUS, SequencesError, load } from '../js/sequences.js';

const root = new URL('../../', import.meta.url);
const read = path => readFile(new URL(path, root), 'utf8');
const snake = name => name.replace(/[A-Z]/gu, c => `_${c.toLowerCase()}`);
const TWO53 = 2n ** 53n;

/** Rust functions that the wasm module does not export yet (the next tasks add them). */
const NOT_YET = new Set(['motzkin', 'schroeder_large', 'schroeder_small', 'zigzag', 'zigzag_work_len',
  'bernoulli', 'genocchi', 'prime_count', 'prime_count_work_len',
  'is_prime_u128', 'factor', 'factor_u128', 'radical', 'abc_quality']);

/** The `pub fn` items of src/*.rs: name to parameter names, in order. */
async function rustFunctions() {
  const out = new Map();
  for (const file of (await readdir(new URL('src/', root))).filter(f => f.endsWith('.rs')).sort()) {
    const text = await read(`src/${file}`);
    for (const [, name, params] of text.matchAll(/^pub fn (\w+)(?:<[^>]*>)?\(([^)]*)\)/gmu))
      if (!NOT_YET.has(name)) out.set(name, params.split(',').map(p => p.trim()).filter(Boolean).map(p => p.split(':')[0].replace(/^mut\s+/u, '').trim()));
  }
  return out;
}

/** The members of the `Functions` interface of sequences.d.ts: name to parameter names. */
async function declaredFunctions() {
  const types = await read('wasm/js/sequences.d.ts');
  const body = types.match(/export interface Functions\s*\{([^}]+)\}/u)?.[1];
  assert(body, 'Functions interface');
  const out = new Map();
  for (const [, name, params] of body.matchAll(/^\s*(\w+)\(([^)]*)\)/gmu)) {
    if (name === 'call') continue;
    out.set(name, params.split(',').map(p => p.trim()).filter(Boolean).map(p => p.split(':')[0].trim()));
  }
  return out;
}

/** The functions of docs/expansion/named-numbers-and-prime-count.md: not re-exported at the Rust
 * crate root, so the root-name checks leave them out; wasm/tests/named.mjs tests them. */
const NAMED = new Set(['motzkin', 'motzkin_u128', 'schroeder_large', 'schroeder_large_u128',
  'schroeder_small', 'schroeder_small_u128', 'zigzag', 'zigzag_u128', 'zigzag_work_len', 'bernoulli',
  'genocchi', 'prime_count_work_len', 'prime_count']);
const rootOnly = names => names.filter(n => !NAMED.has(n));

/** D5.8, D5.10, D5.21: wasm names, `.d.ts` names and parameter order equal the Rust names. */
async function checkNames(m) {
  const rust = await rustFunctions();
  const declared = await declaredFunctions();
  const rustNames = [...rust.keys()].sort();
  assert.equal(rustNames.length, 38, 'Rust pub fn count');
  assert.deepEqual(rootOnly([...m.functionNames]).sort(), rustNames, 'wasm function names / Rust names');
  assert.deepEqual(rootOnly([...declared.keys()].map(snake)).sort(), rustNames, '.d.ts members / Rust names');
  assert.deepEqual(rootOnly(Object.keys(m.f64).filter(k => k !== 'call').map(snake)).sort(), rustNames,
    'runtime members / Rust names');
  for (const [member, params] of declared)
    if (!NAMED.has(snake(member))) assert.deepEqual(params, rust.get(snake(member)), `${member}: parameter names and order`);
  return rustNames.length;
}

/** D5.9: every STATUS value maps to its status name through the module. */
function checkStatus(m) {
  const memory = m.exports.memory;
  const name = status => {
    const ptr = m.exports.rm_sequences_wasm_status_name(status);
    const bytes = new Uint8Array(memory.buffer, ptr, 64);
    return new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
  };
  for (const [key, value] of Object.entries(STATUS)) assert.equal(name(value), key.toLowerCase(), `status ${value}`);
  return Object.keys(STATUS).length;
}

const KIND = { invalid_input: 'InvalidInput', overflow: 'Overflow', no_value: 'NoValue' };
const LIMIT = { U: 2n ** 64n - 1n, I: 2n ** 128n - 1n };
// Codecs of sequences.js (FUNCTIONS): argument types per member, result type per member.
const CODECS = {
  totient: ['U', 'U'], mobius: ['U', 'N'], divisor_count: ['U', 'U'], divisor_sigma: ['N U', 'U'],
  omega: ['U', 'N'], big_omega: ['U', 'N'], binomial: ['U U', 'U'], catalan: ['N', 'U'], bell: ['N', 'U'],
  stirling2: ['N N', 'U'], stirling1: ['N N', 'U'], berlekamp_massey: ['U[] U N N', 'L:U'],
  factorial: ['N', 'U'], double_factorial: ['N', 'U'], subfactorial: ['N', 'U'], polygonal: ['N U', 'U'],
  pyramidal: ['N U', 'U'], polygonal_index: ['N U', '?U'], euler_transform: ['I[] N N', 'I[]'],
  inverse_euler_transform: ['I[] N N', 'I[]'], fibonacci: ['N', 'U'], lucas: ['N', 'U'],
  fibonacci_into: ['N', 'U[]'], fibonacci_index: ['H', '?N'], guess_linear_recurrence: ['I[] N N', '?L:I'],
  linear_recurrence_nth: ['I[] I[] U N', 'I'], linear_recurrence_nth_mod: ['U[] U[] U U N', 'U'],
  partitions_into: ['N', 'U[]'], distinct_partitions_into: ['N', 'U[]'], primes_into: ['N', 'U[]'],
  is_prime: ['U', 'B'], next_prime: ['U', 'U'], prev_prime: ['U', 'U'], nth_prime: ['N', 'U'],
  binomial_transform: ['I[] N', 'I[]'], inverse_binomial_transform: ['I[] N', 'I[]'],
  mobius_transform: ['I[] N', 'I[]'], inverse_mobius_transform: ['I[] N', 'I[]'],
};

function parseArg(text, type) {
  if (type.endsWith('[]')) {
    assert.match(text, /^\[[-0-9,]*\]$/u, `list argument ${text}`);
    return Object.freeze(text === '[]' ? [] : text.slice(1, -1).split(',').map(BigInt));
  }
  return type === 'N' ? Number(text) : BigInt(text);
}

function render(value, type) {
  if (type.startsWith('?')) return value === null ? 'none' : render(value, type.slice(1));
  if (type.startsWith('L:')) return `${value.length};${render(value, `${type.slice(2)}[]`)}`;
  if (type.endsWith('[]')) return `[${value.map(String).join(',')}]`;
  return String(value);
}

/** tests/sverif.rs::above: true when an integer of `o` is above `limit`. */
const above = (o, limit) => limit !== undefined && (o.match(/\d+/gu) ?? []).some(s => BigInt(s) > limit);

/** D5.11: each fresh row equals the O column or its error kind. Returns [rows, arguments above 2^53]. */
async function replayFresh(m) {
  const lines = (await read('tests/sverif/generated/fresh_points.tsv')).trimEnd().split('\n')
    .filter(line => !line.startsWith('#'));
  assert.equal(lines.shift(), 'function\targs\terror\to\tx');
  const big = { U: 0, H: 0, I: 0 };
  const failures = [];
  const seen = new Set();
  for (const line of lines) {
    const [name, args, error, o, x, ...extra] = line.split('\t');
    assert.equal(extra.length, 0, `bad row ${line}`);
    const codec = CODECS[name];
    assert(codec, `unknown function ${name}`);
    const types = codec[0].split(' ');
    const texts = args.split(';');
    assert.equal(texts.length, types.length, `${name}: argument count`);
    const values = texts.map((text, i) => parseArg(text, types[i]));
    values.forEach((v, i) => {
      const t = types[i].replace('[]', '');
      if ((Array.isArray(v) ? v : [v]).some(b => typeof b === 'bigint' && (b < 0n ? -b : b) > TWO53)) big[t]++;
    });
    const result = (() => {
      try {
        return { text: render(m.f64.call(name, values), codec[1]) };
      } catch (e) {
        if (!(e instanceof SequencesError)) throw e;
        const kind = KIND[e.code] ?? e.code;
        return { error: kind === 'InvalidInput' ? `${kind}:${e.input}` : kind };
      }
    })();
    const base = codec[1].replace(/^\?/u, '').replace(/^L:/u, '').replace('[]', '');
    const at = `${name}(${args})`;
    if (error !== '-') {
      if (result.error !== error) failures.push(`${at}: ${JSON.stringify(result)}, want error ${error}`);
    } else if (above(o, LIMIT[base])) {
      if (result.error !== 'Overflow') failures.push(`${at}: ${JSON.stringify(result)}, want Overflow`);
    } else if (result.text !== o || (x !== '-' && result.text !== x)) {
      failures.push(`${at}: ${JSON.stringify(result)}, want ${o}`);
    }
    seen.add(name);
  }
  if (failures.length) throw new Error(`${failures.length} fresh differences:\n${failures.slice(0, 20).join('\n')}`);
  assert.equal(seen.size, 38, 'every function has a fresh row');
  return [lines.length, big];
}

/** D5.10: u64, u128 and i128 values above 2^53 pass through wasm without loss. */
function checkWide(m) {
  const u64 = [TWO53 + 1n, 2n ** 63n + 12345n, 2n ** 64n - 1n];
  const i128 = [TWO53 + 1n, -(TWO53 + 1n), 2n ** 100n + 7n, -(2n ** 127n), 2n ** 127n - 1n];
  for (const v of u64) {
    // linear_recurrence_nth_mod with n = 0 returns init[0] mod p: here init[0] < p = 2^64 - 1.
    const p = 2n ** 64n - 1n;
    assert.equal(m.f64.linearRecurrenceNthMod([1n], [v % p], 0n, p, 4), v % p, `u64 ${v}`);
  }
  for (const v of i128) {
    assert.equal(m.f64.linearRecurrenceNth([1n], [v], 0n, 4), v, `i128 ${v} through linear_recurrence_nth`);
    assert.deepEqual(m.f64.binomialTransform([v], 1), [v], `i128 ${v} through binomial_transform`);
    assert.deepEqual(m.f64.mobiusTransform([v], 1), [v], `i128 ${v} through mobius_transform`);
  }
  // u128 argument: fibonacci_index(F(n)) is n; F(n) is computed here, not typed.
  let [a, b] = [0n, 1n];
  for (let n = 0; n <= 186; n++) {
    if (a > TWO53) assert.equal(m.f64.fibonacciIndex(a), n, `u128 F(${n})`);
    if (a > TWO53 && a < 2n ** 128n - 1n) assert.equal(m.f64.fibonacciIndex(a + 1n), a + 1n === b ? n + 1 : null);
    [a, b] = [b, a + b];
  }
  return u64.length + i128.length;
}

/** D5.20 (D3.1, D3.5, D3.9, D3.10 for the u64 wasm ABI): the last n that fits u64 gives the exact
 * value and n + 1 gives Overflow. The values come from BigInt recurrences here, not typed limits. */
function checkBoundaries(m) {
  const MAX = 2n ** 64n - 1n;
  const pairs = (a, b, step) => n => { let [x, y] = [a, b]; for (let i = 0; i < n; i++) [x, y] = [y, step(x, y, i)]; return x; };
  const fib = pairs(0n, 1n, (x, y) => x + y);
  const luc = pairs(2n, 1n, (x, y) => x + y);
  const fact = n => { let x = 1n; for (let i = 2n; i <= BigInt(n); i++) x *= i; return x; };
  const dfact = n => { let x = 1n; for (let i = BigInt(n); i > 1n; i -= 2n) x *= i; return x; };
  const subf = pairs(1n, 0n, (x, y, i) => BigInt(i + 1) * (x + y));
  const cat = n => { let x = 1n; for (let i = 0n; i < BigInt(n); i++) x = x * 2n * (2n * i + 1n) / (i + 2n); return x; };
  const bell = n => { let row = [1n]; for (let i = 0; i < n; i++) { const next = [row.at(-1)]; for (const v of row) next.push(next.at(-1) + v); row = next; } return row[0]; };
  const scalars = [['fibonacci', fib], ['lucas', luc], ['factorial', fact], ['doubleFactorial', dfact],
    ['subfactorial', subf], ['catalan', cat], ['bell', bell]];
  for (const [member, value] of scalars) {
    let n = 0;
    while (value(n + 1) <= MAX) n++;
    assert.equal(m.f64[member](n), value(n), `${member}(${n}) is the last value that fits u64`);
    assert.throws(() => m.f64[member](n + 1), e => e instanceof SequencesError && e.code === 'overflow',
      `${member}(${n + 1}) is Overflow`);
  }
  // partitions_into and distinct_partitions_into: p(k) and q(k) by the part-by-part counting.
  const counts = distinct => {
    const v = Array.from({ length: 3000 }, (_, i) => (i === 0 ? 1n : 0n));
    for (let part = 1; part < v.length; part++)
      if (distinct) for (let i = v.length - 1; i >= part; i--) v[i] += v[i - part];
      else for (let i = part; i < v.length; i++) v[i] += v[i - part];
    return v;
  };
  for (const [member, values] of [['partitionsInto', counts(false)], ['distinctPartitionsInto', counts(true)],
    ['fibonacciInto', Array.from({ length: 200 }, (_, i) => fib(i))]]) {
    const len = values.findIndex(x => x > MAX);
    assert(len > 0, `${member}: limit found`);
    assert.deepEqual(m.f64[member](len), values.slice(0, len), `${member}(${len}) fits u64`);
    assert.throws(() => m.f64[member](len + 1), e => e instanceof SequencesError && e.code === 'overflow',
      `${member}(${len + 1}) is Overflow`);
    assert.deepEqual(m.f64[member](0), [], `${member}(0) is Ok`);
  }
  // binomial, stirling2 and stirling1: the largest n for which every k fits u64, found by BigInt
  // recurrences. The largest value of row n is the central one, so row n fits when that one fits.
  const isOverflow = e => e instanceof SequencesError && e.code === 'overflow';
  const rows = first => {
    const out = [[1n]];
    for (let n = 1; n < 120; n++) {
      const prev = out[n - 1];
      out.push(Array.from({ length: n + 1 }, (_, k) =>
        (k === 0 ? 0n : (first ? BigInt(n - 1) : BigInt(k)) * (prev[k] ?? 0n) + prev[k - 1])));
    }
    return out;
  };
  const pascal = [[1n]];
  for (let n = 1; n < 120; n++) pascal.push(Array.from({ length: n + 1 }, (_, k) => (pascal[n - 1][k] ?? 0n) + (pascal[n - 1][k - 1] ?? 0n)));
  const families = [
    ['binomial', pascal, (n, k) => m.f64.binomial(BigInt(n), BigInt(k))],
    ['stirling2', rows(false), (n, k) => m.f64.stirling2(n, k)],
    ['stirling1', rows(true), (n, k) => m.f64.stirling1(n, k)],
  ];
  for (const [member, table, call] of families) {
    const peak = n => table[n].reduce((a, b) => (b > a ? b : a), 0n);
    let n = 0;
    while (peak(n + 1) <= MAX) n++;
    for (let k = 0; k <= n; k++) assert.equal(call(n, k), table[n][k], `${member}(${n}, ${k}) fits u64`);
    const at = table[n + 1].indexOf(peak(n + 1));
    assert.throws(() => call(n + 1, at), isOverflow, `${member}(${n + 1}, ${at}) is Overflow`);
  }
  return scalars.length + 3 + families.length;
}

/** Runs every check on a loaded module; returns a summary line. */
export async function freshReplay(m) {
  const names = await checkNames(m);
  const statuses = checkStatus(m);
  const [rows, big] = await replayFresh(m);
  assert(big.U > 0 && big.H > 0, `fresh rows with u64 and u128 arguments above 2^53: ${JSON.stringify(big)}`);
  const wide = checkWide(m);
  const limits = checkBoundaries(m);
  return `wasm fresh replay: ${rows} fresh rows, ${names} names, ${statuses} statuses, ${limits} u64 limits, ` +
    `arguments above 2^53: ${JSON.stringify(big)} fresh and ${wide} computed`;
}

if (import.meta.url === new URL(process.argv[1], 'file:').href || process.argv[1]?.endsWith('fresh-replay.mjs'))
  console.log(await freshReplay(await load(await readFile(process.argv[2]))));
