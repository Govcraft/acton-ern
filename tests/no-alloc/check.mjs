import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const binary = new URL("./target/wasm32-unknown-unknown/release/acton-ern-no-alloc.wasm", import.meta.url);
const module = new WebAssembly.Module(readFileSync(binary));
assert.deepEqual(WebAssembly.Module.imports(module), []);
const instance = new WebAssembly.Instance(module);
assert.equal(instance.exports.check_ern(), 1);
