// ============================================================================
// web/mostrador/tanda_worker_wasm_exec.js — Worker WASM Transferable RPC Helpers
// SLICE-HIG4-B05: Zero main-thread fallback; Transferable ArrayBuffer RPC for
// `EXTRACT_GLYPH_CONTOURS` with deterministic AbortError on worker.terminate().
// ============================================================================

import { extractGlyphContoursWithWorkerWasm } from "./tanda_font_loader.js";

const HOOKED_WORKERS = new WeakSet();
const PENDING_BY_WORKER = new WeakMap();
let nextContourRpcSeq = 0;

function makeContourAbortError(message = "Glyph contour RPC aborted") {
  const err = new Error(message);
  err.name = "AbortError";
  return err;
}

/**
 * Extracts binary f32 glyph contours directly into an owned Uint8Array (`ArrayBuffer`)
 * via WASM `wasm_extract_glyph_contours_f32`. Throws explicitly when WASM is missing.
 */
export function extractGlyphContoursFromWasmF32({
  fontBytes = null,
  codepoint = 65,
  wasmBytes = null,
  wasmExports = null,
} = {}) {
  if (!(fontBytes instanceof Uint8Array) || fontBytes.byteLength < 64) {
    throw new Error("WASM_CONTOUR_FONT_REQUIRED: valid SFNT fontBytes (>= 64 B) required.");
  }
  const cp = Number(codepoint) >>> 0 || 65;

  if (wasmExports) {
    if (
      !wasmExports.memory ||
      typeof wasmExports.wasm_alloc !== "function" ||
      typeof wasmExports.wasm_free !== "function" ||
      typeof wasmExports.wasm_extract_glyph_contours_f32 !== "function"
    ) {
      throw new Error("WASM_CONTOUR_EXPORTS_INVALID: wasm_extract_glyph_contours_f32 missing.");
    }
    const fLen = fontBytes.byteLength;
    const outCap = 32768;
    const fPtr = wasmExports.wasm_alloc(fLen) >>> 0;
    const outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
    if (!fPtr || !outPtr || outPtr < 4096) {
      if (fPtr) wasmExports.wasm_free(fPtr, fLen);
      if (outPtr) wasmExports.wasm_free(outPtr, outCap);
      throw new Error("WASM_CONTOUR_ALLOC_FAILED");
    }
    try {
      new Uint8Array(wasmExports.memory.buffer, fPtr, fLen).set(fontBytes);
      const written = wasmExports.wasm_extract_glyph_contours_f32(fPtr, fLen, cp, outPtr, outCap);
      if (written < 32) {
        throw new Error(`WASM_CONTOUR_EMPTY_OUTPUT (cp=${cp}, written=${written})`);
      }
      const raw = new Uint8Array(written);
      raw.set(new Uint8Array(wasmExports.memory.buffer, outPtr, written));
      return raw;
    } finally {
      wasmExports.wasm_free(fPtr, fLen);
      wasmExports.wasm_free(outPtr, outCap);
    }
  }

  const extracted = extractGlyphContoursWithWorkerWasm(fontBytes, cp, wasmBytes);
  if (!(extracted instanceof Uint8Array) || extracted.byteLength < 32) {
    throw new Error(`WASM_CONTOUR_EXTRACTION_UNAVAILABLE (cp=${cp})`);
  }
  return extracted;
}

/**
 * Executes `EXTRACT_GLYPH_CONTOURS` inside the Worker thread and returns a
 * zero-copy Transferable `ArrayBuffer` payload.
 */
export async function handleExtractGlyphContoursRpc(payload = {}, ensureWasmExportsFn = null) {
  const {
    reqId = "",
    jobId = "",
    fontBytes = null,
    codepoint = 65,
    wasmBytes = null,
    wasmExports = null,
    wasmUrl = "",
  } = payload || {};

  let resolvedExports = wasmExports;
  if (!resolvedExports && !(wasmBytes instanceof Uint8Array) && typeof ensureWasmExportsFn === "function") {
    resolvedExports = await ensureWasmExportsFn(wasmUrl || undefined);
  }
  const normalizedFont =
    fontBytes instanceof Uint8Array
      ? fontBytes
      : fontBytes instanceof ArrayBuffer
        ? new Uint8Array(fontBytes)
        : null;
  const contourBytes = extractGlyphContoursFromWasmF32({
    fontBytes: normalizedFont,
    codepoint,
    wasmBytes: wasmBytes instanceof Uint8Array ? wasmBytes : null,
    wasmExports: resolvedExports,
  });

  return {
    type: "glyph-contours-ready",
    reqId: String(reqId || jobId || ""),
    f32Buffer: contourBytes.buffer,
    byteLength: contourBytes.byteLength,
    mode: "wasm-contours",
  };
}

function getPendingSetForWorker(worker) {
  let set = PENDING_BY_WORKER.get(worker);
  if (!set) {
    set = new Set();
    PENDING_BY_WORKER.set(worker, set);
  }
  if (!HOOKED_WORKERS.has(worker) && typeof worker.terminate === "function") {
    HOOKED_WORKERS.add(worker);
    const origTerminate = worker.terminate.bind(worker);
    worker.terminate = function wrappedTerminate(...args) {
      for (const rejectPending of [...set]) {
        rejectPending(makeContourAbortError("Worker terminated during glyph contour RPC"));
      }
      set.clear();
      return origTerminate(...args);
    };
  }
  return set;
}

/**
 * Dispatches `EXTRACT_GLYPH_CONTOURS` over a Web Worker and rejects deterministically
 * with `AbortError` if `worker.terminate()` is invoked or `signal` aborts.
 */
export function dispatchGlyphContoursWorkerRpc(
  worker,
  {
    fontBytes = null,
    codepoint = 65,
    wasmBytes = null,
    reqId = "",
    timeoutMs = 6000,
    signal = null,
  } = {},
) {
  if (signal?.aborted) {
    return Promise.reject(makeContourAbortError("Signal already aborted"));
  }
  if (!worker || typeof worker.postMessage !== "function" || typeof worker.addEventListener !== "function") {
    return Promise.reject(new Error("WASM_CONTOUR_WORKER_UNAVAILABLE"));
  }
  const rpcId = String(reqId || `contour-${++nextContourRpcSeq}-${Date.now()}`);
  const pendingSet = getPendingSetForWorker(worker);

  return new Promise((resolve, reject) => {
    let settled = false;
    let timer = null;

    const cleanup = () => {
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
      }
      pendingSet.delete(failWithError);
      worker.removeEventListener?.("message", onMessage);
      worker.removeEventListener?.("error", onError);
      signal?.removeEventListener?.("abort", onAbort);
    };

    const failWithError = (err) => {
      if (settled) return;
      settled = true;
      cleanup();
      reject(err instanceof Error ? err : new Error(String(err || "Worker RPC failed")));
    };

    const onAbort = () => failWithError(makeContourAbortError("Aborted by caller"));
    const onError = (ev) => failWithError(new Error(ev?.message || "Worker error during glyph contour extraction"));
    const onMessage = (ev) => {
      const msg = ev?.data || {};
      if (String(msg.reqId || "") !== rpcId) return;
      if (msg.type === "glyph-contours-ready" && msg.f32Buffer instanceof ArrayBuffer) {
        if (settled) return;
        settled = true;
        cleanup();
        resolve({
          mode: "wasm-contours",
          reqId: rpcId,
          f32Buffer: msg.f32Buffer,
          contourBytes: new Uint8Array(msg.f32Buffer),
          byteLength: Number(msg.byteLength) || msg.f32Buffer.byteLength,
        });
      } else if (msg.type === "tanda-error" || msg.type === "glyph-contours-error") {
        failWithError(new Error(msg.error || "Worker contour extraction failed"));
      }
    };

    pendingSet.add(failWithError);
    worker.addEventListener("message", onMessage);
    worker.addEventListener("error", onError);
    signal?.addEventListener?.("abort", onAbort, { once: true });
    if (Number.isFinite(timeoutMs) && timeoutMs > 0) {
      timer = setTimeout(() => failWithError(new Error(`WASM_CONTOUR_RPC_TIMEOUT (${timeoutMs}ms)`)), timeoutMs);
    }

    const cleanFont = fontBytes instanceof Uint8Array ? new Uint8Array(fontBytes) : null;
    const cleanWasm = wasmBytes instanceof Uint8Array ? new Uint8Array(wasmBytes) : null;
    const transfer = [];
    if (cleanFont?.buffer) transfer.push(cleanFont.buffer);
    if (cleanWasm?.buffer) transfer.push(cleanWasm.buffer);
    worker.postMessage(
      {
        type: "EXTRACT_GLYPH_CONTOURS",
        reqId: rpcId,
        codepoint: Number(codepoint) >>> 0 || 65,
        fontBytes: cleanFont,
        wasmBytes: cleanWasm,
      },
      transfer,
    );
  });
}
