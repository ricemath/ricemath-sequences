/** Exact integer bindings for the numbered WebAssembly ABI. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, OVERFLOW: 2,
  NO_VALUE: 3, NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 });

/** A full C status, its kind name, and caller-owned detail copied from memory. */
export class SequencesError extends Error {
  /** @param {number} status @param {string} code @param {string} input
   * @param {string} reason @param {Readonly<import('./sequences.d.ts').ErrorDetail> | null} detail */
  constructor(status, code, input = '', reason = '', detail = null) {
    super(`${code}${input ? ` (${input})` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'SequencesError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
    this.detail = detail;
  }
}

/** @typedef {number | bigint | readonly bigint[]} Argument */
/** @typedef {bigint | number | boolean | null | readonly bigint[] | { numerator: bigint, denominator: bigint }} Result */
/** @typedef {[string, string, string, string]} Entry */
// Member, core name, named argument codecs, result codec. Numbers come from functionNames.
/** @type {Entry[]} */
const FUNCTIONS = [
  ['totient', 'totient', 'n:U', 'U'],
  ['mobius', 'mobius', 'n:U', 'N'],
  ['divisorCount', 'divisor_count', 'n:U', 'U'],
  ['divisorSigma', 'divisor_sigma', 'k:N n:U', 'U'],
  ['omega', 'omega', 'n:U', 'N'],
  ['bigOmega', 'big_omega', 'n:U', 'N'],
  ['binomial', 'binomial', 'n:U k:U', 'U'],
  ['catalan', 'catalan', 'n:N', 'U'],
  ['bell', 'bell', 'n:N', 'U'],
  ['stirling2', 'stirling2', 'n:N k:N', 'U'],
  ['stirling1', 'stirling1', 'n:N k:N', 'U'],
  ['berlekampMassey', 'berlekamp_massey', 'seq:U[] p:U out:N work:N', 'L:U'],
  ['factorial', 'factorial', 'n:N', 'U'],
  ['doubleFactorial', 'double_factorial', 'n:N', 'U'],
  ['subfactorial', 'subfactorial', 'n:N', 'U'],
  ['polygonal', 'polygonal', 's:N n:U', 'U'],
  ['pyramidal', 'pyramidal', 's:N n:U', 'U'],
  ['polygonalIndex', 'polygonal_index', 's:N x:U', '?U'],
  ['eulerTransform', 'euler_transform', 'a:I[] out:N work:N', 'I[]'],
  ['inverseEulerTransform', 'inverse_euler_transform', 'b:I[] out:N work:N', 'I[]'],
  ['fibonacci', 'fibonacci', 'n:N', 'U'],
  ['lucas', 'lucas', 'n:N', 'U'],
  ['fibonacciInto', 'fibonacci_into', 'out:N', 'U[]'],
  ['fibonacciIndex', 'fibonacci_index', 'x:H', '?N'],
  ['guessLinearRecurrence', 'guess_linear_recurrence', 'seq:I[] out:N work:N', '?L:I'],
  ['linearRecurrenceNth', 'linear_recurrence_nth', 'coeffs:I[] init:I[] n:U work:N', 'I'],
  ['linearRecurrenceNthMod', 'linear_recurrence_nth_mod', 'coeffs:U[] init:U[] n:U p:U work:N', 'U'],
  ['partitionsInto', 'partitions_into', 'out:N', 'U[]'],
  ['distinctPartitionsInto', 'distinct_partitions_into', 'out:N', 'U[]'],
  ['primesInto', 'primes_into', 'out:N', 'U[]'],
  ['isPrime', 'is_prime', 'n:U', 'B'],
  ['nextPrime', 'next_prime', 'n:U', 'U'],
  ['prevPrime', 'prev_prime', 'n:U', 'U'],
  ['nthPrime', 'nth_prime', 'n:N', 'U'],
  ['binomialTransform', 'binomial_transform', 'a:I[] out:N', 'I[]'],
  ['inverseBinomialTransform', 'inverse_binomial_transform', 'a:I[] out:N', 'I[]'],
  ['mobiusTransform', 'mobius_transform', 'a:I[] out:N', 'I[]'],
  ['inverseMobiusTransform', 'inverse_mobius_transform', 'a:I[] out:N', 'I[]'],
  ['motzkin', 'motzkin', 'n:N', 'U'],
  ['motzkinU128', 'motzkin_u128', 'n:N', 'H'],
  ['schroederLarge', 'schroeder_large', 'n:N', 'U'],
  ['schroederLargeU128', 'schroeder_large_u128', 'n:N', 'H'],
  ['schroederSmall', 'schroeder_small', 'n:N', 'U'],
  ['schroederSmallU128', 'schroeder_small_u128', 'n:N', 'H'],
  ['zigzag', 'zigzag', 'n:N work:N', 'U'],
  ['zigzagU128', 'zigzag_u128', 'n:N work:N', 'H'],
  ['zigzagWorkLen', 'zigzag_work_len', 'n:N', 'U'],
  ['bernoulli', 'bernoulli', 'n:N work:N', 'F'],
  ['genocchi', 'genocchi', 'n:N work:N', 'I'],
  ['primeCountWorkLen', 'prime_count_work_len', 'x:U', 'U'],
  ['primeCount', 'prime_count', 'x:U work:N', 'U'],
];
const LIMIT = 16_777_216;
/** @param {string} reason @param {string} [input] @returns {never} */
function badCall(reason, input = '') { throw new SequencesError(100, 'bad_call', input, reason); }
/** @param {Argument} value @param {string} type @param {string} input @returns {number} */
function slots(value, type, input) {
  if (type.endsWith('[]')) {
    if (!Array.isArray(value)) return badCall('expected an array of bigint', input);
    return 1 + value.reduce((n, x) => n + slots(x, type.slice(0, -2), input), 0);
  }
  if (type === 'N') {
    if (typeof value !== 'number' || !Number.isInteger(value) || value < 0 || value > 0xffffffff)
      return badCall('expected a u32 number', input);
    return 1;
  }
  const bits = type === 'U' ? 64n : 128n;
  const min = type === 'I' ? -(1n << 127n) : 0n;
  const max = type === 'I' ? (1n << 127n) - 1n : (1n << bits) - 1n;
  if (typeof value !== 'bigint' || value < min || value > max)
    return badCall(`expected ${type === 'I' ? 'i128' : `u${bits}`} bigint`, input);
  return type === 'U' ? 1 : 2;
}

/** File name of the module that the npm package ships next to this file. */
const WASM_FILE = 'sequences.wasm';
/** Read the packaged module: node:fs for a file URL (Node), fetch for any other URL (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>} */
async function packaged() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    // Variable specifiers keep the browser bundle and the DOM-only type check free of Node modules.
    const fsModule = 'node:fs/promises';
    const urlModule = 'node:url';
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import(fsModule), import(urlModule)]);
    return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/** Instantiate bytes or a compiled module without imports. With no argument, load the module
 * file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<import('./sequences.d.ts').Sequences>} */
export async function load(source) {
  if (source === undefined) source = await packaged();
  const bytes = ArrayBuffer.isView(source)
    ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source;
  const module = bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(bytes);
  const { exports } = await WebAssembly.instantiate(module, {});
  const memory = /** @type {WebAssembly.Memory} */ (exports['memory']);
  /** @param {string} name @param {...number} args @returns {number} */
  const abi = (name, ...args) => /** @type {Function} */ (exports[`rm_sequences_wasm_${name}`])(...args);
  /** @param {number} ptr @param {number} [limit] */
  const text = (ptr, limit = memory.buffer.byteLength - ptr) => {
    const bytes = new Uint8Array(memory.buffer, ptr, limit);
    const end = bytes.indexOf(0);
    return new TextDecoder().decode(bytes.subarray(0, end < 0 ? bytes.length : end));
  };
  const functionNames = Object.freeze(Array.from({ length: abi('function_count') },
    (_, i) => text(abi('function_name', i))));
  const version = text(abi('version'));
  /** @param {string} name @param {readonly Argument[]} args @returns {Result} */
  const call = (name, args) => {
    const entry = FUNCTIONS.find(row => row[1] === name);
    const number = functionNames.indexOf(name);
    if (!entry || number < 0) return badCall('unknown function', name);
    const params = entry[2].split(' ').map(param => param.split(':'));
    if (!Array.isArray(args) || args.length !== params.length) return badCall('argument count', name);
    let count = 0;
    params.forEach(([input = '', type = ''], i) => { count += slots(args[i], type, input); });
    if (count > LIMIT) return badCall('too many argument slots', name);
    const ptr = abi('args', count);
    if (!ptr) return badCall('argument allocation failed', name);
    let view = new DataView(memory.buffer);
    let offset = ptr;
    /** @param {Argument} value @param {string} type */
    const write = (value, type) => {
      if (Array.isArray(value)) {
        view.setFloat64(offset, value.length, true); offset += 8;
        value.forEach(x => write(x, type.slice(0, -2)));
      } else if (type === 'N') {
        view.setFloat64(offset, /** @type {number} */ (value), true); offset += 8;
      } else {
        const x = /** @type {bigint} */ (value);
        view.setBigUint64(offset, BigInt.asUintN(64, x), true); offset += 8;
        if (type !== 'U') { view.setBigUint64(offset, BigInt.asUintN(64, x >> 64n), true); offset += 8; }
      }
    };
    params.forEach(([, type = ''], i) => write(args[i], type));
    const status = abi('call', number);
    if (status !== 0) {
      const p = abi('error_ptr');
      view = new DataView(memory.buffer);
      const detail = Object.freeze({ code: view.getInt32(p, true), set: view.getUint32(p + 4, true),
        expected: view.getBigUint64(p + 8, true), found: view.getBigUint64(p + 16, true),
        index: view.getBigUint64(p + 24, true), expected_value: view.getFloat64(p + 32, true),
        found_value: view.getFloat64(p + 40, true), field: text(p + 48, 32), reason: text(p + 80, 128) });
      throw new SequencesError(status, text(abi('status_name', status)), detail.field, detail.reason, detail);
    }
    const resultPtr = abi('result_ptr');
    const length = abi('result_len');
    view = new DataView(memory.buffer); offset = resultPtr;
    /** @param {string} type @returns {bigint | number} */
    const read = type => {
      if (type === 'N' || type === 'B') { const x = view.getFloat64(offset, true); offset += 8; return x; }
      let x = view.getBigUint64(offset, true); offset += 8;
      if (type !== 'U') { x |= view.getBigUint64(offset, true) << 64n; offset += 8; }
      return type === 'I' ? BigInt.asIntN(128, x) : x;
    };
    let type = entry[3];
    // F: a fraction, a signed numerator then an unsigned denominator, as { numerator, denominator }.
    if (type === 'F') {
      const numerator = /** @type {bigint} */ (read('I'));
      return Object.freeze({ numerator, denominator: /** @type {bigint} */ (read('H')) });
    }
    if (type.startsWith('?')) { if (!read('N')) return null; type = type.slice(1); }
    if (type.endsWith('[]') || type.startsWith('L:')) {
      const item = type.startsWith('L:') ? type.slice(2) : type.slice(0, -2);
      const size = type.startsWith('L:') ? Number(read('N')) : length / (item === 'I' ? 2 : 1);
      return Object.freeze(Array.from({ length: size }, () => /** @type {bigint} */ (read(item))));
    }
    return type === 'B' ? Boolean(read(type)) : read(type);
  };
  /** @type {Record<string, Function>} */
  const f64 = { call };
  for (const [member, name] of FUNCTIONS) f64[member] = (/** @type {Argument[]} */ ...args) => call(name, args);
  return Object.freeze({ version, exports, functionNames,
    f64: /** @type {import('./sequences.d.ts').Functions} */ (/** @type {unknown} */ (Object.freeze(f64))) });
}
