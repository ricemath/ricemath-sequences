import { readFile } from 'node:fs/promises';
import { load, SequencesError } from './sequences.js';

const m = await load(await readFile(process.argv[2]));
console.log(`fibonacci(10) = ${m.f64.fibonacci(10)}`);
console.log(`binomial(10, 3) = ${m.f64.binomial(10n, 3n)}`);
console.log(`factorial(6) = ${m.f64.factorial(6)}`);
console.log(`totient(36) = ${m.f64.totient(36n)}`);
console.log(`nextPrime(100) = ${m.f64.nextPrime(100n)}`);
try {
  m.f64.totient(0n);
} catch (error) {
  if (!(error instanceof SequencesError)) throw error;
  console.log(`totient(0): status=${error.status} code=${error.code} input=${error.input} reason=${error.reason}`);
}
