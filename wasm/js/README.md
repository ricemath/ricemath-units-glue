# @ricemath/units-glue

Exact unit algebra and unit conversion in JavaScript. All arithmetic runs in the WebAssembly module
`units-glue.wasm` that ships in this package; the JavaScript wrapper only encodes arguments and decodes results.

```sh
npm install @ricemath/units-glue
```

Node 22 or later:

```js
import { load, UnitsGlueError } from '@ricemath/units-glue';

const m = await load(); // loads the packaged units-glue.wasm
console.log(m.f64.convertText(3, 'ft', 'm'));
try {
  m.f64.parseUnit('no such unit');
} catch (error) {
  if (!(error instanceof UnitsGlueError)) throw error;
  console.log(error.code);
}
```

`load(bytes)` also takes the module bytes or a compiled `WebAssembly.Module`, as before. In a browser,
`load()` fetches `units-glue.wasm` from the URL next to `units-glue.js`.

The full API, the status codes and the type definitions are in
[docs/wasm.md](https://github.com/ricemath/ricemath-units-glue-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
