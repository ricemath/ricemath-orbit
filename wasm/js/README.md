# @ricemath/orbit

Orbital mechanics functions of [ricemath-orbit](https://github.com/ricemath/ricemath-orbit-rust) as a
WebAssembly module with a small JavaScript wrapper. The Rust core computes every value; the wrapper
only moves numbers in and out of the module. The module has no imports.

## Install

```sh
npm install @ricemath/orbit
```

Node 22 or later. ES module only.

## Example (Node)

```js
import { load, OrbitError } from '@ricemath/orbit';

const { f64 } = await load(); // no argument: loads orbit.wasm packaged next to orbit.js
console.log(f64.trueFromMean(1, 0.5));
console.log(f64.hohmann(1, 2, 1)); // { dv1, dv2, tof }
try {
  f64.trueFromMean(1, -1);
} catch (error) {
  if (error instanceof OrbitError) console.log(error.code, error.input);
}
```

`load(bytes)` still accepts an `ArrayBuffer`, a typed array or a compiled `WebAssembly.Module`. In a
browser, `load()` with no argument fetches `orbit.wasm` relative to `orbit.js`.

The full API, the ABI and the function list are in
[docs/wasm.md](https://github.com/ricemath/ricemath-orbit-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
