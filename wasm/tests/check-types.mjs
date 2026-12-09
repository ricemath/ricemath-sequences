// Given the built module, declarations and runtime must expose the same names.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as runtime from '../js/sequences.js';

const source = await readFile(new URL('../js/sequences.js', import.meta.url), 'utf8');
const types = await readFile(new URL('../js/sequences.d.ts', import.meta.url), 'utf8');
const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
assert(!/export\s*(?:\{|default\b)/u.test(source), 'use explicit named value exports');
const names = text => [...text.matchAll(/^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gmu)]
  .map(match => match[1]).sort();
assert.deepEqual(names(source), Object.keys(runtime).sort(), 'source/runtime value exports');
assert.deepEqual(names(types), names(source), 'declaration/runtime value exports');
const body = types.match(/export interface Functions\s*\{([^}]+)\}/u)?.[1];
assert(body, 'Functions interface is required');
const members = [...body.matchAll(/^\s*(\w+)\(/gmu)].map(match => match[1]).sort();
const m = await runtime.load(await readFile(process.argv[2]));
assert.deepEqual(members, Object.keys(m.f64).sort(), 'Functions/runtime members');
assert.equal('private' in pkg, false, 'the npm package @ricemath/sequences is public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies'])
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
console.log(`types check: ${names(source).length} value exports, ${members.length} Functions members`);
