import { readFileSync } from 'node:fs'
import { instantiate } from '../../../crates/poentaro-wasm/pkg-component/poentaro_wasm.js'
import { setWasmRoot } from '../poentaroWasm'

const CORE_WASM_PATH = new URL(
  '../../../crates/poentaro-wasm/pkg-component/poentaro_wasm.core.wasm',
  import.meta.url,
)

let loaded: Promise<void> | undefined

/** Without `WebAssembly.promising` (Node 22), jco's glue throws and catches an
 * error for each export, then uses the export as it is. V8 takes about 10ms
 * for each error in a file that size, so give it that same result directly. */
function skipMissingPromising(): void {
  if ('promising' in WebAssembly) return
  Object.assign(WebAssembly, { promising: <T>(callable: T): T => callable })
}

async function load(): Promise<void> {
  skipMissingPromising()
  const module = await WebAssembly.compile(readFileSync(CORE_WASM_PATH))
  setWasmRoot(await instantiate(() => module, {}))
}

/** Installs the real wasm component in Node as the `poentaroWasm()` root, for
 * unit tests of code that calls into Rust. Like the app's `ensureWasmInit()`,
 * it loads one instance and shares it. */
export function loadWasmForTests(): Promise<void> {
  loaded ??= load()
  return loaded
}
