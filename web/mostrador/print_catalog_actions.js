// ============================================================================
// web/mostrador/print_catalog_actions.js — Costura LCOM4 C5 (`∂(C) = 0`)
// Extraída de print_work_and_photocopy.js (`SLICE-EKO-HIG12-01` · D5 + D12):
// - Descarga Blob / Data-URI y almacenamiento de resultados del worker de tandas.
// ============================================================================

/** Revoca de forma segura un ObjectURL `blob:` sin lanzar en entornos headless/mock. */
export function revokeObjectUrlSafe(url) {
  if (typeof url === "string" && url.startsWith("blob:")) {
    try {
      globalThis.URL?.revokeObjectURL?.(url);
    } catch {
      // Non-fatal in mock/non-browser runtimes
    }
  }
}

function encodePdfBytesToDataUriSafe(bytes) {
  let bin = "";
  for (let i = 0; i < bytes.byteLength; i += 1) {
    bin += String.fromCharCode(bytes[i]);
  }
  const b64 = typeof globalThis.btoa === "function" ? globalThis.btoa(bin) : Buffer.from(bytes).toString("base64");
  return `data:application/pdf;base64,${b64}`;
}

function toDownloadablePdfHref(pdfInput) {
  const parts = Array.isArray(pdfInput)
    ? pdfInput.filter((p) => p instanceof Uint8Array && p.byteLength > 0)
    : pdfInput instanceof Uint8Array && pdfInput.byteLength > 0
      ? [pdfInput]
      : [];
  if (parts.length === 0) return "";
  if (
    typeof globalThis.window !== "undefined" &&
    typeof globalThis.Blob === "function" &&
    typeof globalThis.URL?.createObjectURL === "function"
  ) {
    return globalThis.URL.createObjectURL(new globalThis.Blob(parts, { type: "application/pdf" }));
  }
  const total = parts.reduce((acc, p) => acc + p.byteLength, 0);
  const combined = new Uint8Array(total);
  let off = 0;
  for (const p of parts) {
    combined.set(p, off);
    off += p.byteLength;
  }
  return encodePdfBytesToDataUriSafe(combined);
}

/** Almacena de forma determinista el PDF o partes Blob devueltas por el worker de tandas. */
export function storeWorkerTandaPdfResult(state, keyPrefix, res, targetMacroCount = 1) {
  const urlKey = `${keyPrefix}ObjectUrl`;
  const partsKey = `${keyPrefix}WorkerBlobParts`;
  const bytesKey = `${keyPrefix}WorkerPdfBytes`;
  const parts = Array.isArray(res?.blobParts) && res.blobParts.length > 0 ? res.blobParts : null;
  if (!parts && (!(res?.pdfBytes instanceof Uint8Array) || res.pdfBytes.byteLength <= 0)) return false;
  revokeObjectUrlSafe(state[urlKey]);
  state[partsKey] = parts || [res.pdfBytes];
  state[bytesKey] = parts ? (parts.length === 1 ? parts[0] : null) : res.pdfBytes;
  state[urlKey] = toDownloadablePdfHref(state[partsKey]);
  if (keyPrefix === "dose3") {
    state.dose3LastCompletedTandas = targetMacroCount;
    state._dose3Streamed16Of16 = Boolean(state.generateFull66BookBible && targetMacroCount === 16);
  }
  return true;
}
