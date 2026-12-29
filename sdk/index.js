// No parser or scoring here; the same Rust core serves Node and browser.
import init, { analyze_zip, inspect_zip } from './generated/cs2dak_wasm.js';
export async function initialize(input) { await init({module_or_path:input}); }
export function analyze(bytes, request = 'combat') { return JSON.parse(analyze_zip(bytes, request)); }
export function inspect(bytes) { return JSON.parse(inspect_zip(bytes)); }
