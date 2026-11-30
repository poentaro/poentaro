import { readFileSync } from 'node:fs'
import { instantiate } from '../../../crates/poentaro-wasm/pkg-component/poentaro_wasm.js'
import { setWasmRoot } from '../poentaroWasm'

const CORE_WASM_PATH = new URL(
  '../../../crates/poentaro-wasm/pkg-component/poentaro_wasm.core.wasm',
  import.meta.url,
)

let compiledModule: Promise<WebAssembly.Module> | undefined

/** Instantiates the real wasm component in Node and installs it as the
 * `poentaroWasm()` root, for unit tests of code that calls into Rust. */
export async function loadWasmForTests(): Promise<void> {
  // Reuse compilation within the test file, while giving each load fresh state.
  compiledModule ??= WebAssembly.compile(readFileSync(CORE_WASM_PATH))
  const module = await compiledModule
  setWasmRoot(await instantiate(() => module, {}))
}
