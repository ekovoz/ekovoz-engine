// ============================================================================
// web/mostrador/print_contour_worker_bridge.js — Puente Perezoso Worker WASM + TTF
// Conecta `#btnRenderPrintContourPreview` con `tanda_print_worker.js` sin
// degradar el hilo UI ni fallar con `WASM_CONTOUR_WORKER_UNAVAILABLE` (`SLICE-MA-A04`).
// ============================================================================

import { dispatchGlyphContoursWorkerRpc } from "./tanda_worker_wasm_exec.js";

const DEFAULT_CONTOUR_FONT_URL = "assets/fonts/CharisSIL-Regular.ttf";

/**
 * Carga bytes TTF activos en `state.activePrintTtfBytes` si todavía no están en RAM.
 * @param {object} state
 * @param {typeof fetch} [fetchImpl]
 */
async function ensureActivePrintFontBytesLoaded(state = {}, fetchImpl = globalThis.fetch) {
  if (state.activePrintTtfBytes instanceof Uint8Array && state.activePrintTtfBytes.byteLength >= 64) {
    return state.activePrintTtfBytes;
  }
  if (typeof fetchImpl !== "function") {
    return null;
  }
  const fontUrl = DEFAULT_CONTOUR_FONT_URL;
  const resp = await fetchImpl(fontUrl);
  if (!resp || !resp.ok) {
    throw new Error(`FONT_FETCH_FAILED:${fontUrl}`);
  }
  const bytes = new Uint8Array(await resp.arrayBuffer());
  state.activePrintTtfBytes = bytes;
  return bytes;
}

/**
 * Instancia de forma perezosa un Web Worker real de `tanda_print_worker.js` y ejecuta RPC de contornos.
 * @param {{ state?: object, WorkerCtor?: typeof Worker, fetchImpl?: typeof fetch, workerUrl?: string | URL }} [opts]
 */
export function createLazyPrintContourWorkerBridge({
  state = {},
  WorkerCtor = globalThis.Worker,
  fetchImpl = globalThis.fetch,
  workerUrl = null,
} = {}) {
  let cachedWorker = null;

  const resolveWorker = () => {
    if (cachedWorker) return cachedWorker;
    if (typeof WorkerCtor !== "function") {
      throw new Error("WASM_CONTOUR_WORKER_UNAVAILABLE");
    }
    const targetUrl = workerUrl || new URL("./tanda_print_worker.js", import.meta.url);
    cachedWorker = new WorkerCtor(targetUrl, { type: "module" });
    return cachedWorker;
  };

  return async function dispatchLazyContoursRpc({
    codepoint = 65,
    fontBytes = null,
    wasmBytes = null,
    timeoutMs = 15000,
  } = {}) {
    const resolvedFont = fontBytes instanceof Uint8Array && fontBytes.byteLength >= 64
      ? fontBytes
      : await ensureActivePrintFontBytesLoaded(state, fetchImpl);
    const worker = resolveWorker();
    try {
      return await dispatchGlyphContoursWorkerRpc(worker, {
        codepoint,
        fontBytes: resolvedFont,
        wasmBytes,
        timeoutMs,
      });
    } catch (err) {
      if (err && err.name === "AbortError") {
        cachedWorker = null;
      }
      throw err;
    }
  };
}

