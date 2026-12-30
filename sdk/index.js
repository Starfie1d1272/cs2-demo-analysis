// No parser or scoring here; the same Rust core serves Node and browser.
import init, { analyze_session, inspect_zip, required_streams } from './generated/cs2dak_wasm.js';

export async function initialize(input) { await init({module_or_path:input}); }
export function requiredStreams(request) { return JSON.parse(required_streams(request)); }
export function analyze(bytes, request = 'combat') {
  const handle = analyze_session(bytes, request);
  try { return JSON.parse(handle.result_json()); }
  finally { handle.free(); }
}
export function analyzeSession(bytes, request = 'full') {
  const handle = analyze_session(bytes, request);
  let disposed = false;
  try {
    const result = JSON.parse(handle.result_json());
    return {
      result,
      toStats(identity) {
        if (disposed) throw new Error('ANALYSIS_SESSION_DISPOSED');
        return JSON.parse(handle.to_stats(JSON.stringify(identity)));
      },
      dispose() {
        if (!disposed) { disposed = true; handle.free(); }
      },
    };
  } catch (error) {
    handle.free();
    throw error;
  }
}
export function inspect(bytes) { return JSON.parse(inspect_zip(bytes)); }
