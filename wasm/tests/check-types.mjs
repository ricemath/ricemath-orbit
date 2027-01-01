// Check the deliberately simple declaration syntax against the live module.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as wrapper from '../js/orbit.js';

const js = readFileSync(new URL('../js/orbit.js', import.meta.url), 'utf8');
const declarations = readFileSync(new URL('../js/orbit.d.ts', import.meta.url), 'utf8');
const forms = readFileSync(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
const names = (text, pattern) => [...text.matchAll(pattern)].map(m => m[1]).sort();
assert.doesNotMatch(js, /export\s*(?:\{|default\b)/);
const exports = names(js, /^export\s+(?:async\s+)?(?:const|class|function)\s+(\w+)/gm);
assert.deepEqual(exports, Object.keys(wrapper).sort(), 'JavaScript value exports');
assert.deepEqual(names(declarations, /^export\s+(?:const|class|function)\s+(\w+)/gm), exports,
  'declaration value exports');
const body = declarations.match(/export interface Functions extends NumberForms\s*\{([^}]+)\}/)?.[1];
assert.ok(body, 'Functions declaration exists');
const m = await wrapper.load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_orbit_wasm.wasm'));
const members = [...new Set(names(body + forms, /^\s*(\w+)\(/gm))].sort();
assert.deepEqual(members, Object.keys(m.f64).sort(), 'Functions and f64 members');
assert.deepEqual(members, Object.keys(m.f32).sort(), 'Functions and f32 members');
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
// The package is published to npm (wasm/js/README.md), so it has no "private" key.
assert.equal(Object.hasOwn(pkg, 'private'), false, 'package.json has no private key');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${exports.length} value exports, ${members.length} Functions members`);
