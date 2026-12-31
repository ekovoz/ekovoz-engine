import { buildEditionRenderSpecBytes16, resolveNumericEditionId, buildClassCStealthSpec } from "./dosis_editions_catalog.js";
import {
  FONT_FILE_BY_SCRIPT,
  FONT_HAREL_STATES,
  cacheLoadedFontInRam,
  createFontLoadingHarelFsm,
  ensureFontBytesLoaded,
  ensureFontManifestLoaded,
  ensureWorkerWasmExports,
  getCachedFontBytes,
  getOrInitWorkerWasmExportsSync,
  hasCachedFontBytes,
  resetFontLoaderCachesForTest,
  resolveFontFileForLangOrScript,
  resolveFontManifestEntry,
  resolveScriptIso15924ForLang,
} from "./dosis.js";
import { encodeEkflBinaryPayload } from "./felices_runtime.js";
import { handleExtractGlyphContoursRpc } from "./print_guide_and_imposition.js";

// @req[BIB-V2-18] @req[BIB-V2-19] Web Worker soberano de Tandas y Streaming PDF (`D5-V2G`, `D6-V2G`, `D7-V2G` · `ARB-EKOVOZ-96`):
// - Purgado al 100% cualquier fallback PDF de 8 bits heredado (`DEBRIS-V2G-11` eliminado: solo OpenType `/Type0` + `Identity-H`).
// - Carga tipográfica Same-Origin `/packs/fonts/<Font>.ttf.zst` (`Zstd-22`) descomprimida con `ruzstd` (`ekovoz_player_wasm.wasm`)
//   y persistida en `ekovoz_vault_v2` IndexedDB (`DEBRIS-V2G-13b` eliminado: `0` peticiones a `editions-01/fonts/*`).
// - Harel FSM determinista `FONT_HAREL_FSM` (`IDLE -> VAULT -> ZST_NETWORK -> READY_OPENTYPE | OFFLINE_CSS_FALLBACK`) con `0` promesas colgadas.
// - Streaming multi-tanda `StreamingPdfSession` (`wasm_pdf_session_begin/push_tanda/finish`): `/FontFile2` 1 sola vez en Chunk 0,
//   concatenación del `100%` de `tandas[0..N]` sin truncar en 50 páginas y `M_RAM <= 8 MiB` constante (`< 14 MiB`).

const MAX_WORKER_RAM_CEILING_BYTES = 14 * 1024 * 1024;

function resetWorkerCachesForTest() {
  resetFontLoaderCachesForTest();
  if (typeof cancelledWorkerJobIds !== "undefined") cancelledWorkerJobIds.clear();
}

export function encodePaperFormatCode(paper = "a4", orientation = "") {
  const raw = String(paper || "a4").trim().toLowerCase();
  const orient = String(orientation || "").trim().toLowerCase();
  const isLandscape = orient === "landscape" || raw.includes("landscape");
  const base = raw.includes("b70") || raw.includes("braille")
    ? 4
    : raw.includes("a3")
      ? 2
      : raw.includes("folio") || raw.includes("oficio")
        ? 3
        : raw.includes("letter") || raw.includes("carta")
          ? 1
          : 0;
  return isLandscape ? (base | 0x80) : base;
}

function concatUint8Chunks(chunks, totalBytes) {
  if (!Array.isArray(chunks) || chunks.length === 0 || totalBytes <= 0) {
    return new Uint8Array();
  }
  if (chunks.length === 1) return chunks[0];
  const merged = new Uint8Array(totalBytes);
  let offset = 0;
  for (const part of chunks) {
    merged.set(part, offset);
    offset += part.byteLength;
  }
  return merged;
}

function resolveEffectiveEditionSpecBytes(editionId, editionMode, editionRenderSpec, overrides) {
  if (editionRenderSpec instanceof Uint8Array && editionRenderSpec.byteLength === 16) {
    return editionRenderSpec;
  }
  const resolvedId = resolveNumericEditionId(editionId || editionMode);
  return resolvedId > 0 ? buildEditionRenderSpecBytes16(resolvedId, overrides) : null;
}

function executeWasmTandaTypeset(
  wasmExports,
  fontBytes,
  utf8Bytes,
  {
    bridgeFontBytes = null,
    boldFontBytes = null,
    tertiaryFontBytes = null,
    bridgeUtf8Bytes = null,
    editionId = 0,
    editionRenderSpec = null,
    editionMode = 0,
    columns = 2,
    paperCode = 0,
    isLetter = false,
    isRtl = false,
    booklet4n = false,
    fontTenthsPt = 95,
    maxPages = 50,
  } = {},
) {
  if (
    !wasmExports ||
    !wasmExports.memory ||
    typeof wasmExports.wasm_alloc !== "function" ||
    typeof wasmExports.wasm_free !== "function"
  ) {
    return null;
  }
  const hasTriscript = typeof wasmExports.typeset_tanda_pdf_triscript_in_place === "function";
  const hasSpecAbi = typeof wasmExports.typeset_tanda_pdf_spec_in_place === "function";
  const hasEditionMode = typeof wasmExports.typeset_tanda_pdf_edition_mode_in_place === "function";
  const hasDual4n = typeof wasmExports.typeset_tanda_pdf_dual_font_4n_in_place === "function";
  const hasSingle = typeof wasmExports.typeset_tanda_pdf_in_place === "function";
  if (!hasTriscript && !hasSpecAbi && !hasEditionMode && !hasDual4n && !hasSingle) {
    return null;
  }

  const safeCols = Math.max(1, Math.min(3, Number(columns) || 2));
  const safeTenths = Math.max(75, Math.min(220, Math.round(Number(fontTenthsPt) || 95)));
  const safePages = Number(maxPages) === 0 ? 0 : Math.max(1, Math.min(255, Number(maxPages) || 0));
  const rawMode = Number(editionMode) || 0;
  const resolvedPaperByte = Number.isFinite(Number(paperCode)) && Number(paperCode) > 0
    ? Number(paperCode) & 0xff
    : isLetter
      ? 1
      : 0;
  const f1Len = fontBytes.byteLength;
  const f2Len = bridgeFontBytes instanceof Uint8Array ? bridgeFontBytes.byteLength : 0;
  const f3Len = boldFontBytes instanceof Uint8Array ? boldFontBytes.byteLength : 0;
  const f4Len = tertiaryFontBytes instanceof Uint8Array ? tertiaryFontBytes.byteLength : 0;
  const specOverrides = {
    columns: safeCols,
    fontTenthsPt: safeTenths,
    paperCode: resolvedPaperByte,
  };
  const specBytes = hasTriscript && f4Len >= 64
    ? (resolveEffectiveEditionSpecBytes(editionId, editionMode, editionRenderSpec, specOverrides) ||
      buildEditionRenderSpecBytes16(0, specOverrides))
    : hasSpecAbi
      ? resolveEffectiveEditionSpecBytes(editionId, editionMode, editionRenderSpec, specOverrides)
      : null;

  const tLen = utf8Bytes.byteLength;
  const bLen = bridgeUtf8Bytes instanceof Uint8Array ? bridgeUtf8Bytes.byteLength : 0;
  const outCap = Math.min(8 * 1024 * 1024, Math.max(131072, (tLen + bLen) * 6 + 262144));

  const f1Ptr = wasmExports.wasm_alloc(f1Len) >>> 0;
  const f2Ptr = (hasTriscript || hasSpecAbi || hasEditionMode || hasDual4n) && f2Len > 0 ? wasmExports.wasm_alloc(f2Len) >>> 0 : 0;
  const f3Ptr = (hasTriscript || hasSpecAbi || hasEditionMode) && f3Len > 0 ? wasmExports.wasm_alloc(f3Len) >>> 0 : 0;
  const f4Ptr = hasTriscript && f4Len >= 64 ? wasmExports.wasm_alloc(f4Len) >>> 0 : 0;
  const specPtr = specBytes ? (wasmExports.wasm_alloc(16) >>> 0) : 0;
  const tPtr = wasmExports.wasm_alloc(tLen) >>> 0;
  const bPtr = (hasTriscript || hasSpecAbi || hasEditionMode || hasDual4n) && bLen > 0 ? wasmExports.wasm_alloc(bLen) >>> 0 : 0;
  const outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
  if (!f1Ptr || !tPtr || !outPtr) {
    if (f1Ptr) wasmExports.wasm_free(f1Ptr, f1Len);
    if (f2Ptr) wasmExports.wasm_free(f2Ptr, f2Len);
    if (f3Ptr) wasmExports.wasm_free(f3Ptr, f3Len);
    if (f4Ptr) wasmExports.wasm_free(f4Ptr, f4Len);
    if (specPtr) wasmExports.wasm_free(specPtr, 16);
    if (tPtr) wasmExports.wasm_free(tPtr, tLen);
    if (bPtr) wasmExports.wasm_free(bPtr, bLen);
    if (outPtr) wasmExports.wasm_free(outPtr, outCap);
    return null;
  }

  try {
    new Uint8Array(wasmExports.memory.buffer, f1Ptr, f1Len).set(fontBytes);
    if (f2Ptr && f2Len > 0) {
      new Uint8Array(wasmExports.memory.buffer, f2Ptr, f2Len).set(bridgeFontBytes);
    }
    if (f3Ptr && f3Len > 0) {
      new Uint8Array(wasmExports.memory.buffer, f3Ptr, f3Len).set(boldFontBytes);
    }
    if (f4Ptr && f4Len > 0) {
      new Uint8Array(wasmExports.memory.buffer, f4Ptr, f4Len).set(tertiaryFontBytes);
    }
    if (specPtr && specBytes) {
      new Uint8Array(wasmExports.memory.buffer, specPtr, 16).set(specBytes);
    }
    new Uint8Array(wasmExports.memory.buffer, tPtr, tLen).set(utf8Bytes);
    if (bPtr && bLen > 0) {
      new Uint8Array(wasmExports.memory.buffer, bPtr, bLen).set(bridgeUtf8Bytes);
    }

    const mappedEditionCode =
      rawMode === 1 || rawMode === 15
        ? 15
        : rawMode === 2 || rawMode === 16
          ? 16
          : resolveNumericEditionId(editionId || editionMode);

    const written =
      f4Ptr > 0 && hasTriscript
        ? wasmExports.typeset_tanda_pdf_triscript_in_place(
          f1Ptr,
          f1Len,
          f2Ptr,
          f2Len,
          f3Ptr,
          f3Len,
          f4Ptr,
          f4Len,
          tPtr,
          tLen,
          bPtr,
          bLen,
          specPtr,
          specPtr > 0 ? 16 : 0,
          isRtl ? 1 : 0,
          booklet4n ? 1 : 0,
          safePages,
          outPtr,
          outCap,
        )
        : specPtr > 0 && hasSpecAbi
          ? wasmExports.typeset_tanda_pdf_spec_in_place(
            f1Ptr,
            f1Len,
            f2Ptr,
            f2Len,
            f3Ptr,
            f3Len,
            tPtr,
            tLen,
            bPtr,
            bLen,
            specPtr,
            16,
            isRtl ? 1 : 0,
            booklet4n ? 1 : 0,
            safePages,
            outPtr,
            outCap,
          )
          : (mappedEditionCode > 0 || f3Ptr > 0 || resolvedPaperByte > 1) && hasEditionMode
            ? wasmExports.typeset_tanda_pdf_edition_mode_in_place(
              f1Ptr,
              f1Len,
              f2Ptr,
              f2Len,
              f3Ptr,
              f3Len,
              tPtr,
              tLen,
              bPtr,
              bLen,
              safeCols,
              resolvedPaperByte,
              isRtl ? 1 : 0,
              booklet4n ? 1 : 0,
              safeTenths,
              safePages,
              mappedEditionCode,
              outPtr,
              outCap,
            )
            : hasDual4n
              ? wasmExports.typeset_tanda_pdf_dual_font_4n_in_place(
                f1Ptr,
                f1Len,
                f2Ptr,
                f2Len,
                tPtr,
                tLen,
                bPtr,
                bLen,
                safeCols,
                resolvedPaperByte,
                isRtl ? 1 : 0,
                booklet4n ? 1 : 0,
                safeTenths,
                safePages,
                outPtr,
                outCap,
              )
              : wasmExports.typeset_tanda_pdf_in_place(
                f1Ptr,
                f1Len,
                tPtr,
                tLen,
                safeCols,
                resolvedPaperByte,
                isRtl ? 1 : 0,
                safeTenths,
                safePages,
                outPtr,
                outCap,
              );

    if (written > 0) {
      const pdfBytes = new Uint8Array(written);
      pdfBytes.set(new Uint8Array(wasmExports.memory.buffer, outPtr, written));
      return pdfBytes;
    }
    return null;
  } finally {
    wasmExports.wasm_free(f1Ptr, f1Len);
    if (f2Ptr) wasmExports.wasm_free(f2Ptr, f2Len);
    if (f3Ptr) wasmExports.wasm_free(f3Ptr, f3Len);
    if (f4Ptr) wasmExports.wasm_free(f4Ptr, f4Len);
    if (specPtr) wasmExports.wasm_free(specPtr, 16);
    wasmExports.wasm_free(tPtr, tLen);
    if (bPtr) wasmExports.wasm_free(bPtr, bLen);
    wasmExports.wasm_free(outPtr, outCap);
  }
}

function executeWasmStreamingPdfSession(
  wasmExports,
  fontBytes,
  bridgeFontBytes,
  boldFontBytes,
  tertiaryFontBytes,
  tandaSlices,
  {
    editionId = 0,
    editionRenderSpec = null,
    editionMode = 0,
    columns = 2,
    paperCode = 0,
    isLetter = false,
    isRtl = false,
    booklet4n = false,
    fontTenthsPt = 95,
    maxPagesPerTanda = 50,
  } = {},
  emitProgress = () => { },
  fontFile = "CharisSIL-Regular.ttf",
  checkCancelled = null,
) {
  if (
    typeof wasmExports?.wasm_pdf_session_begin !== "function" ||
    typeof wasmExports?.wasm_pdf_session_push_tanda !== "function" ||
    typeof wasmExports?.wasm_pdf_session_finish !== "function"
  ) {
    return null;
  }
  const hasSpecBegin = typeof wasmExports.wasm_pdf_session_begin_v2 === "function";
  const safeCols = Math.max(1, Math.min(3, Number(columns) || 2));
  const safeTenths = Math.max(75, Math.min(220, Math.round(Number(fontTenthsPt) || 95)));
  const safePages = Number(maxPagesPerTanda) === 0 ? 0 : Math.max(1, Math.min(255, Number(maxPagesPerTanda) || 0));
  const rawMode = Number(editionMode) || 0;
  const resolvedPaperByte = Number.isFinite(Number(paperCode)) && Number(paperCode) > 0
    ? Number(paperCode) & 0xff
    : isLetter
      ? 1
      : 0;
  const specBytes = hasSpecBegin
    ? resolveEffectiveEditionSpecBytes(editionId, editionMode, editionRenderSpec, {
      columns: safeCols,
      fontTenthsPt: safeTenths,
      paperCode: resolvedPaperByte,
    })
    : null;
  const hasChunkDrain =
    typeof wasmExports.wasm_pdf_session_drain_chunk === "function" &&
    typeof wasmExports.wasm_pdf_session_finish_tail_with_desc === "function";
  const f1Len = fontBytes.byteLength;
  const f2Len = bridgeFontBytes instanceof Uint8Array ? bridgeFontBytes.byteLength : 0;
  const f3Len = boldFontBytes instanceof Uint8Array ? boldFontBytes.byteLength : 0;
  const f4Len = tertiaryFontBytes instanceof Uint8Array ? tertiaryFontBytes.byteLength : 0;
  const outCap = hasChunkDrain ? 2 * 1024 * 1024 : 6 * 1024 * 1024;
  const f1Ptr = wasmExports.wasm_alloc(f1Len) >>> 0;
  const f2Ptr = f2Len > 0 ? wasmExports.wasm_alloc(f2Len) >>> 0 : 0;
  const f3Ptr = f3Len > 0 ? wasmExports.wasm_alloc(f3Len) >>> 0 : 0;
  const specPtr = specBytes ? (wasmExports.wasm_alloc(16) >>> 0) : 0;
  const descPtr =
    hasChunkDrain || typeof wasmExports.wasm_pdf_session_finish_with_desc === "function"
      ? wasmExports.wasm_alloc(16) >>> 0
      : 0;
  const outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
  if (!f1Ptr || !outPtr || outPtr < 4096) {
    if (f1Ptr) wasmExports.wasm_free(f1Ptr, f1Len);
    if (f2Ptr) wasmExports.wasm_free(f2Ptr, f2Len);
    if (f3Ptr) wasmExports.wasm_free(f3Ptr, f3Len);
    if (specPtr) wasmExports.wasm_free(specPtr, 16);
    if (descPtr) wasmExports.wasm_free(descPtr, 16);
    if (outPtr) wasmExports.wasm_free(outPtr, outCap);
    return null;
  }

  let sessionStarted = false;
  try {
    new Uint8Array(wasmExports.memory.buffer, f1Ptr, f1Len).set(fontBytes);
    if (f2Ptr && f2Len > 0) {
      new Uint8Array(wasmExports.memory.buffer, f2Ptr, f2Len).set(bridgeFontBytes);
    }
    if (f3Ptr && f3Len > 0) {
      new Uint8Array(wasmExports.memory.buffer, f3Ptr, f3Len).set(boldFontBytes);
    }
    if (specPtr && specBytes) {
      new Uint8Array(wasmExports.memory.buffer, specPtr, 16).set(specBytes);
    }
    const mappedEditionCode =
      rawMode === 1 || rawMode === 15
        ? 15
        : rawMode === 2 || rawMode === 16
          ? 16
          : resolveNumericEditionId(editionId || editionMode);

    const beginCode =
      specPtr > 0 && hasSpecBegin
        ? wasmExports.wasm_pdf_session_begin_v2(
          f1Ptr,
          f1Len,
          f2Ptr,
          f2Len,
          f3Ptr,
          f3Len,
          specPtr,
          16,
          isRtl ? 1 : 0,
          booklet4n ? 1 : 0,
        )
        : wasmExports.wasm_pdf_session_begin(
          f1Ptr,
          f1Len,
          f2Ptr,
          f2Len,
          f3Ptr,
          f3Len,
          safeCols,
          resolvedPaperByte,
          isRtl ? 1 : 0,
          booklet4n ? 1 : 0,
          safeTenths,
          mappedEditionCode,
        );
    if (specPtr) wasmExports.wasm_free(specPtr, 16);
    if (beginCode <= 0) return null;
    sessionStarted = true;
    if (f4Len >= 64 && typeof wasmExports.wasm_pdf_session_attach_tertiary_font === "function") {
      const f4Ptr = wasmExports.wasm_alloc(f4Len) >>> 0;
      if (!f4Ptr) return null;
      try {
        new Uint8Array(wasmExports.memory.buffer, f4Ptr, f4Len).set(tertiaryFontBytes);
        if (wasmExports.wasm_pdf_session_attach_tertiary_font(f4Ptr, f4Len) <= 0) {
          return null;
        }
      } finally {
        wasmExports.wasm_free(f4Ptr, f4Len);
      }
    }

    const tandas = [];
    const blobParts = [];
    let totalBlobBytes = 0;
    let maxObservedRam = 65536;

    for (let idx = 0; idx < tandaSlices.length; idx += 1) {
      if (typeof checkCancelled === "function" && checkCancelled()) {
        const abortErr = new Error("Tanda PDF job cancelled");
        abortErr.name = "AbortError";
        throw abortErr;
      }
      const sliceMeta = tandaSlices[idx];
      const { utf8, bridgeUtf8 } = sliceMeta;
      const tLen = utf8.byteLength;
      const bLen = bridgeUtf8 ? bridgeUtf8.byteLength : 0;
      const tPtr = wasmExports.wasm_alloc(tLen) >>> 0;
      const bPtr = bLen > 0 ? wasmExports.wasm_alloc(bLen) >>> 0 : 0;
      try {
        new Uint8Array(wasmExports.memory.buffer, tPtr, tLen).set(utf8);
        if (bPtr && bLen > 0) {
          new Uint8Array(wasmExports.memory.buffer, bPtr, bLen).set(bridgeUtf8);
        }
        const pagesEmitted = wasmExports.wasm_pdf_session_push_tanda(
          tPtr,
          tLen,
          bPtr,
          bLen,
          safePages,
        );
        if (pagesEmitted <= 0) return null;
        let drainedBytes = 0;
        if (hasChunkDrain) {
          const chunkLen = wasmExports.wasm_pdf_session_drain_chunk(outPtr, outCap);
          if (chunkLen < 0 || (!booklet4n && chunkLen === 0)) return null;
          if (chunkLen > 0) {
            const chunk = new Uint8Array(chunkLen);
            chunk.set(new Uint8Array(wasmExports.memory.buffer, outPtr, chunkLen));
            blobParts.push(chunk);
            totalBlobBytes += chunkLen;
            drainedBytes = chunkLen;
          }
        }
        const linearRam = wasmExports.memory.buffer.byteLength;
        if (linearRam > maxObservedRam) maxObservedRam = linearRam;
        emitProgress({
          type: "tanda-progress",
          tandaIndex: idx + 1,
          totalTandas: tandaSlices.length,
          progressBookIndex: sliceMeta.progressBookIndex || idx + 1,
          progressTotalBooks: sliceMeta.progressTotalBooks || tandaSlices.length,
          currentBookCode: sliceMeta.currentBookCode || "GEN",
          estimatedMb: Number(((totalBlobBytes || drainedBytes) / (1024 * 1024)).toFixed(2)),
          pages: pagesEmitted,
          bytes: drainedBytes,
          peakRamBytes: linearRam,
          fontFile,
        });
        tandas.push({
          tandaIndex: idx + 1,
          totalTandas: tandaSlices.length,
          fontFile,
          pages: pagesEmitted,
          bytes: drainedBytes,
          peakRamBytes: Math.max(65536, linearRam),
        });
      } finally {
        wasmExports.wasm_free(tPtr, tLen);
        if (bPtr) wasmExports.wasm_free(bPtr, bLen);
      }
    }

    if (hasChunkDrain) {
      const tailLen = wasmExports.wasm_pdf_session_finish_tail_with_desc(descPtr, outPtr, outCap);
      sessionStarted = false;
      if (tailLen <= 0) return null;
      if (descPtr >= 4096) {
        const dv = new DataView(wasmExports.memory.buffer, descPtr, 16);
        if (dv.getUint32(0, true) !== 0x50444653) return null;
      }
      const tailChunk = new Uint8Array(tailLen);
      tailChunk.set(new Uint8Array(wasmExports.memory.buffer, outPtr, tailLen));
      blobParts.push(tailChunk);
      totalBlobBytes += tailLen;
      const headChunk = blobParts[0];
      if (
        !headChunk ||
        headChunk.byteLength < 8 ||
        headChunk[0] !== 0x25 ||
        headChunk[1] !== 0x50 ||
        headChunk[2] !== 0x44 ||
        headChunk[3] !== 0x46
      ) {
        return null;
      }
      let cachedFullPdf = null;
      return {
        blobParts,
        byteLength: totalBlobBytes,
        tandas,
        peakRamBytes: maxObservedRam,
        get fullPdf() {
          if (!cachedFullPdf) {
            cachedFullPdf = concatUint8Chunks(blobParts, totalBlobBytes);
          }
          return cachedFullPdf;
        },
      };
    }

    const pdfLen =
      descPtr >= 4096 && typeof wasmExports.wasm_pdf_session_finish_with_desc === "function"
        ? wasmExports.wasm_pdf_session_finish_with_desc(descPtr, outPtr, outCap)
        : wasmExports.wasm_pdf_session_finish(outPtr, outCap);
    sessionStarted = false;
    if (pdfLen <= 0) return null;
    if (descPtr >= 4096 && typeof wasmExports.wasm_pdf_session_finish_with_desc === "function") {
      const dv = new DataView(wasmExports.memory.buffer, descPtr, 16);
      const magic = dv.getUint32(0, true);
      if (magic !== 0x50444653) return null;
    }
    const fullPdf = new Uint8Array(pdfLen);
    fullPdf.set(new Uint8Array(wasmExports.memory.buffer, outPtr, pdfLen));
    if (
      fullPdf.byteLength < 8 ||
      fullPdf[0] !== 0x25 ||
      fullPdf[1] !== 0x50 ||
      fullPdf[2] !== 0x44 ||
      fullPdf[3] !== 0x46
    ) {
      return null;
    }
    return {
      blobParts: [fullPdf],
      byteLength: fullPdf.byteLength,
      fullPdf,
      tandas,
      peakRamBytes: maxObservedRam,
    };
  } finally {
    if (sessionStarted && typeof wasmExports.wasm_pdf_session_finish === "function") {
      try {
        wasmExports.wasm_pdf_session_finish(outPtr, outCap);
      } catch {
        // Ignore cleanup
      }
    }
    wasmExports.wasm_free(f1Ptr, f1Len);
    if (f2Ptr) wasmExports.wasm_free(f2Ptr, f2Len);
    if (f3Ptr) wasmExports.wasm_free(f3Ptr, f3Len);
    if (descPtr) wasmExports.wasm_free(descPtr, 16);
    wasmExports.wasm_free(outPtr, outCap);
  }
}

export function typesetTandaWithCachedWasmSync({
  lang = "es",
  script = "",
  joinedText = "",
  bridgeJoinedText = "",
  editionId = 0,
  editionRenderSpec = null,
  editionMode = 0,
  columns = 2,
  paper = "a4",
  orientation = "",
  dir = "ltr",
  booklet4n = false,
  fontPt = 9.5,
  maxPages = 50,
  wasmBytes = null,
  fontBytes: fontBytesOverride = null,
  bridgeFontBytes: bridgeFontOverride = null,
  boldFontBytes: boldFontOverride = null,
  tertiaryFontBytes: tertiaryFontOverride = null,
} = {}) {
  const fontFile = resolveFontFileForLangOrScript(lang, script);
  const wasmExports = getOrInitWorkerWasmExportsSync(wasmBytes);
  if (!hasCachedFontBytes(fontFile) && fontBytesOverride instanceof Uint8Array && fontBytesOverride.byteLength > 64) {
    cacheLoadedFontInRam(fontFile, fontBytesOverride);
  }
  const fontBytes = getCachedFontBytes(fontFile);
  if (!wasmExports || !fontBytes) return null;
  const bridgeFont =
    bridgeFontOverride instanceof Uint8Array
      ? bridgeFontOverride
      : getCachedFontBytes("CharisSIL-Regular.ttf");
  const boldFont =
    boldFontOverride instanceof Uint8Array
      ? boldFontOverride
      : getCachedFontBytes("CharisSIL-Bold-Subset.ttf");
  const tertiaryFont =
    tertiaryFontOverride instanceof Uint8Array
      ? tertiaryFontOverride
      : null;
  const utf8Bytes = new TextEncoder().encode(String(joinedText || "Ekovoz Tanda"));
  const bridgeUtf8Bytes = bridgeJoinedText
    ? new TextEncoder().encode(String(bridgeJoinedText))
    : null;
  const paperCode = encodePaperFormatCode(paper, orientation);
  return executeWasmTandaTypeset(wasmExports, fontBytes, utf8Bytes, {
    bridgeFontBytes: bridgeFont,
    boldFontBytes: boldFont,
    tertiaryFontBytes: tertiaryFont,
    bridgeUtf8Bytes,
    editionId,
    editionRenderSpec,
    editionMode,
    columns,
    paperCode,
    isLetter: (paperCode & 0x7f) === 1,
    isRtl: String(dir || "ltr").toLowerCase() === "rtl",
    booklet4n: Boolean(booklet4n),
    fontTenthsPt: Math.round((Number(fontPt) || 9.5) * 10),
    maxPages,
  });
}

const cancelledWorkerJobIds = new Set();

function makeTandaAbortError() {
  const err = new Error("Tanda PDF job cancelled");
  err.name = "AbortError";
  return err;
}

export async function runWorkerTandaJob(payload = {}, emitProgress = () => { }) {
  const {
    jobId = "",
    signal = null,
    lang = "es",
    script = "",
    book = "GEN",
    chapter = 1,
    verses = [],
    bridgeVerses = null,
    editionId = 0,
    editionRenderSpec = null,
    editionMode = 0,
    columns = 2,
    fontPt = 9.5,
    paper = "a4",
    orientation = "",
    dir = "ltr",
    booklet4n = false,
    stealthMode = false,
    blockNumber = 1,
    furigana = false,
    kinsoku = false,
    zwsp = false,
    uiLocale = "es",
    maxPagesPerTanda = 50,
    wasmUrl = "",
    fontUrl = "",
    bridgeFontFile = "",
    bridgeFontUrl = "",
    tertiaryFontFile = "",
    tertiaryFontUrl = "",
    boldFontUrl = "",
    includeBoldFont = false,
    wasmBytes = null,
    fontBytes: fontBytesOverride = null,
    bridgeFontBytes: bridgeFontOverride = null,
    tertiaryFontBytes: tertiaryFontOverride = null,
    boldFontBytes: boldFontOverride = null,
  } = payload;

  const normalizeEntries = (raw) =>
    Array.isArray(raw)
      ? raw.map((item, idx) =>
        typeof item === "string"
          ? { ref: `${book} ${chapter}:${idx + 1}`, text: item }
          : { ref: String(item?.ref || `${book} ${chapter}:${item?.verse || idx + 1}`), text: String(item?.text ?? "") },
      )
      : raw && typeof raw === "object"
        ? Object.entries(raw).map(([vNum, text]) => ({ ref: `${book} ${chapter}:${vNum}`, text: String(text ?? "") }))
        : [];

  const entries = normalizeEntries(verses);
  const bridgeEntries = bridgeVerses ? normalizeEntries(bridgeVerses) : [];

  const rawMaxPages = payload.maxPagesPerTanda === undefined ? 50 : Number(payload.maxPagesPerTanda);
  const cappedMaxPages = rawMaxPages === 0 ? 0 : Math.max(1, Math.min(255, Number.isFinite(rawMaxPages) ? rawMaxPages : 50));
  const slicePagesTarget = cappedMaxPages === 0 || cappedMaxPages > 50 ? 25 : cappedMaxPages;
  const versesPerTanda = Math.max(40, slicePagesTarget * 22);
  const totalTandas = Math.max(1, Math.ceil(Math.max(1, entries.length) / versesPerTanda));
  const sampleText = Array.isArray(entries) ? entries.slice(0, 8).map((e) => e?.text || "").join(" ") : "";
  const resolvedScript = resolveScriptIso15924ForLang(lang, script, sampleText);
  const fontFile = resolveFontFileForLangOrScript(lang, resolvedScript, sampleText);
  const explicitBridgeFontFile = String(bridgeFontFile || "").trim();
  const effectiveBridgeFontFile = explicitBridgeFontFile || "CharisSIL-Regular.ttf";
  const explicitTertiaryFontFile = String(tertiaryFontFile || "").trim();
  const needsBridgeFont =
    Number(editionMode) === 1 ||
    Number(editionMode) === 15 ||
    resolveNumericEditionId(editionId || editionMode) === 6 ||
    bridgeEntries.length > 0 ||
    fontFile !== "CharisSIL-Regular.ttf" ||
    Boolean(explicitBridgeFontFile) ||
    bridgeFontOverride instanceof Uint8Array ||
    Boolean(bridgeFontUrl);
  const needsTertiaryFont =
    Boolean(explicitTertiaryFontFile) ||
    tertiaryFontOverride instanceof Uint8Array ||
    Boolean(tertiaryFontUrl);
  const wantsBoldFont = Boolean(
    includeBoldFont || boldFontOverride instanceof Uint8Array || boldFontUrl,
  );

  const fontFsm = createFontLoadingHarelFsm();
  const [wasmExports, fontBytes, bridgeFontBytes, boldFontBytes, tertiaryFontBytes] = await Promise.all([
    ensureWorkerWasmExports(wasmUrl, wasmBytes),
    ensureFontBytesLoaded(fontFile, fontUrl, fontBytesOverride, fontFsm),
    needsBridgeFont
      ? ensureFontBytesLoaded(effectiveBridgeFontFile, bridgeFontUrl, bridgeFontOverride)
      : Promise.resolve(null),
    wantsBoldFont
      ? ensureFontBytesLoaded("CharisSIL-Bold-Subset.ttf", boldFontUrl, boldFontOverride)
      : Promise.resolve(null),
    needsTertiaryFont
      ? ensureFontBytesLoaded(explicitTertiaryFontFile || "EBGaramond-Greek-Biblical.ttf", tertiaryFontUrl, tertiaryFontOverride)
      : Promise.resolve(null),
  ]);

  if (!wasmExports || !fontBytes) {
    return {
      type: "tanda-offline-font-notice",
      status: "OFFLINE_FONT_REQUIRED_USE_CSS_PRINT",
      fontFsmState: fontFsm.state,
      fontFsmHistory: fontFsm.history,
      lang,
      fontFile,
      wasmFontEmbedded: false,
      winAnsiFallbackForbidden: true,
      fallbackRecommendation: "css-paged-media",
      message: `La tipografía '${fontFile}' no está disponible sin internet (/packs/fonts/${fontFile}.zst). Se bloqueó la sustitución automática; usa «Imprimir desde el navegador».`,
      totalTandas: 0,
      tandas: [],
      pdfBytes: new Uint8Array(),
      peakRamBytes: wasmExports?.memory?.buffer?.byteLength || 0,
    };
  }

  const paperCode = encodePaperFormatCode(paper, orientation);
  const isLetter = (paperCode & 0x7f) === 1;
  const isRtl =
    String(dir || "ltr").toLowerCase() === "rtl" ||
    ["Arab", "Aran", "Hebr", "Syrc", "Thaa"].includes(resolvedScript);
  const fontTenthsPt = Math.round((Number(fontPt) || 9.5) * 10);
  const rawMode = Number(editionMode) || 0;
  const resolvedEditionId = resolveNumericEditionId(
    editionId || (rawMode === 1 || rawMode === 15 ? 15 : rawMode === 2 || rawMode === 16 ? 16 : editionMode),
  );
  const effectiveSpecBytes = resolveEffectiveEditionSpecBytes(
    resolvedEditionId,
    editionMode,
    editionRenderSpec,
    {
      columns: Math.max(1, Math.min(3, Number(columns) || 2)),
      fontTenthsPt,
      paperCode,
      extFlags: payload.extFlags,
      outlineBookmarks: Boolean(payload.outlineBookmarks),
      knuthPlassStrict: Boolean(payload.knuthPlassStrict),
    },
  );

  const checkCancelled = () => Boolean(signal?.aborted || (jobId && cancelledWorkerJobIds.has(String(jobId))));
  if (checkCancelled()) throw makeTandaAbortError();

  const distinctBooks = [];
  const seenBooks = new Set();
  for (const e of entries) {
    const bk = String(e.ref || "").trim().split(/\s+/)[0].toUpperCase() || String(book || "GEN").toUpperCase();
    if (!seenBooks.has(bk)) {
      seenBooks.add(bk);
      distinctBooks.push(bk);
    }
  }
  const totalBookCount = Math.max(1, distinctBooks.length);

  const tandaSlices = [];
  for (let tIdx = 0; tIdx < totalTandas; tIdx += 1) {
    const slice = entries.slice(tIdx * versesPerTanda, (tIdx + 1) * versesPerTanda);
    const lines = slice.length > 0 ? slice.map((e) => `${e.ref} ${e.text}`) : [`${book} ${chapter}:1 (${lang})`];
    const utf8 = new TextEncoder().encode(lines.join("\n"));
    const bSlice = bridgeEntries.slice(tIdx * versesPerTanda, (tIdx + 1) * versesPerTanda);
    const bridgeUtf8 =
      bSlice.length > 0
        ? new TextEncoder().encode(bSlice.map((e) => `${e.ref} ${e.text}`).join("\n"))
        : null;
    const sliceBook = String(slice[0]?.ref || "").trim().split(/\s+/)[0].toUpperCase() || distinctBooks[0] || String(book || "GEN").toUpperCase();
    const bookOrd = Math.max(1, distinctBooks.indexOf(sliceBook) + 1);
    tandaSlices.push({
      utf8,
      bridgeUtf8,
      currentBookCode: sliceBook,
      progressBookIndex: bookOrd,
      progressTotalBooks: totalBookCount,
    });
  }

  const appliedScriptFeatures = {
    furigana: Boolean(furigana && resolvedScript === "Jpan"),
    kinsoku: Boolean(kinsoku && resolvedScript === "Jpan"),
    zwsp: Boolean(zwsp && ["Thai", "Laoo", "Khmr", "Mymr"].includes(resolvedScript)),
  };
  const stealthSpec = stealthMode
    ? buildClassCStealthSpec({ blockNumber, uiLocale, kind: totalTandas > 1 ? "dosis3" : "dosis1" })
    : null;
  const stealthReceipt = stealthSpec ? stealthSpec.verifyCleanReceipt(stealthSpec.sanitizePdfMeta()) : null;

  // Cuando hay múltiples tandas (`totalTandas > 1`), ejecutamos `StreamingPdfSession` por `BlobParts[]`
  // (`1` sola incrustación `/FontFile2` por fuente y `0` descarte de `tandas[1..N]`, `M_RAM <= 6 MiB`).
  if (totalTandas > 1 && typeof wasmExports.wasm_pdf_session_begin === "function") {
    const streamed = executeWasmStreamingPdfSession(
      wasmExports,
      fontBytes,
      bridgeFontBytes,
      boldFontBytes,
      tertiaryFontBytes,
      tandaSlices,
      {
        editionId: resolvedEditionId,
        editionRenderSpec: effectiveSpecBytes,
        editionMode,
        columns,
        paperCode,
        isLetter,
        isRtl,
        booklet4n: Boolean(booklet4n),
        fontTenthsPt,
        maxPagesPerTanda: cappedMaxPages,
      },
      emitProgress,
      fontFile,
      checkCancelled,
    );
    if (!streamed || !Array.isArray(streamed.blobParts) || streamed.blobParts.length === 0 || streamed.byteLength === 0) {
      throw new Error(
        `StreamingPdfSession multi-tanda failed to finalize all ${totalTandas} tandas without truncation`,
      );
    }
    if (streamed.peakRamBytes > MAX_WORKER_RAM_CEILING_BYTES) {
      throw new Error(
        `Worker WASM linear memory (${streamed.peakRamBytes} B) exceeded constitutional 14 MiB ceiling (${MAX_WORKER_RAM_CEILING_BYTES} B)`,
      );
    }
    return {
      type: "tanda-complete",
      lang,
      fontFile,
      fontFsmState: fontFsm.state,
      wasmFontEmbedded: true,
      streamingSessionUsed: true,
      booklet4n: Boolean(booklet4n),
      stealthMode: Boolean(stealthMode),
      stealthReceipt,
      appliedScriptFeatures,
      editionId: resolvedEditionId,
      editionSpecBytes16: effectiveSpecBytes,
      editionMode: Number(editionMode) || 0,
      paperCode,
      totalTandas,
      tandas: streamed.tandas,
      blobParts: streamed.blobParts,
      byteLength: streamed.byteLength,
      get pdfBytes() {
        return streamed.fullPdf;
      },
      peakRamBytes: Math.max(65536, streamed.peakRamBytes),
    };
  }

  const { utf8, bridgeUtf8 } = tandaSlices[0];
  const pdfBytes = executeWasmTandaTypeset(wasmExports, fontBytes, utf8, {
    bridgeFontBytes,
    boldFontBytes,
    tertiaryFontBytes,
    bridgeUtf8Bytes: bridgeUtf8,
    editionId: resolvedEditionId,
    editionRenderSpec: effectiveSpecBytes,
    editionMode,
    columns,
    paperCode,
    isLetter,
    isRtl,
    booklet4n: Boolean(booklet4n),
    fontTenthsPt,
    maxPages: cappedMaxPages,
  });
  if (!pdfBytes) {
    return {
      type: "tanda-offline-font-notice",
      status: "OFFLINE_FONT_REQUIRED_USE_CSS_PRINT",
      fontFsmState: FONT_HAREL_STATES.OFFLINE_CSS_FALLBACK,
      lang,
      fontFile,
      wasmFontEmbedded: false,
      winAnsiFallbackForbidden: true,
      fallbackRecommendation: "css-paged-media",
      totalTandas: 0,
      tandas: [],
      pdfBytes: new Uint8Array(),
      peakRamBytes: wasmExports?.memory?.buffer?.byteLength || 0,
    };
  }
  const wasmLinearBytes = wasmExports?.memory?.buffer?.byteLength || 0;
  const peakRamBytes = wasmLinearBytes > 0 ? wasmLinearBytes : pdfBytes.byteLength;
  if (peakRamBytes > MAX_WORKER_RAM_CEILING_BYTES) {
    throw new Error(
      `Worker WASM linear memory (${peakRamBytes} B) exceeded constitutional 14 MiB ceiling (${MAX_WORKER_RAM_CEILING_BYTES} B)`,
    );
  }
  emitProgress({
    type: "tanda-progress",
    tandaIndex: 1,
    totalTandas: 1,
    progressBookIndex: 1,
    progressTotalBooks: totalBookCount,
    currentBookCode: distinctBooks[0] || String(book || "GEN").toUpperCase(),
    estimatedMb: Number((pdfBytes.byteLength / (1024 * 1024)).toFixed(2)),
    bytes: pdfBytes.byteLength,
    peakRamBytes,
    fontFile,
  });
  const tandas = [
    {
      tandaIndex: 1,
      totalTandas: 1,
      fontFile,
      pdfBytes,
      peakRamBytes: Math.max(65536, peakRamBytes),
    },
  ];

  return {
    type: "tanda-complete",
    lang,
    fontFile,
    fontFsmState: fontFsm.state,
    wasmFontEmbedded: true,
    streamingSessionUsed: false,
    booklet4n: Boolean(booklet4n),
    stealthMode: Boolean(stealthMode),
    stealthReceipt,
    appliedScriptFeatures,
    editionId: resolvedEditionId,
    editionSpecBytes16: effectiveSpecBytes,
    editionMode: Number(editionMode) || 0,
    paperCode,
    totalTandas: 1,
    tandas,
    blobParts: [pdfBytes],
    pdfBytes,
    peakRamBytes: Math.max(65536, peakRamBytes),
  };
}

function buildEvangeliosSpecBytes16({
  editionId = 17,
  booklet4n = false,
  letter = false,
  largePrint13pt = false,
  studyLayerV21 = false,
} = {}) {
  const buf = new Uint8Array(16);
  const dv = new DataView(buf.buffer);
  const ed = Number(editionId) === 18 ? 18 : 17;
  buf[0] = ed;
  buf[1] = 0x07; // RAGGED_RIGHT | HIGH_CONTRAST_PURE_BLACK | MIRROR_MARGINS
  dv.setUint16(2, 146, true);
  buf[4] = 16;
  buf[5] = 14;
  buf[6] = 16;
  buf[7] = 0;
  dv.setUint16(8, largePrint13pt ? 130 : 115, true);
  buf[10] = 1;
  buf[11] = letter ? 1 : 0;
  buf[12] = 60;
  buf[13] = 0;
  buf[14] = 0x01; // ext_flags::OUTLINE_BOOKMARKS (D-C01)
  let evFlags = 0;
  if (booklet4n) evFlags |= 0x01;
  if (letter) evFlags |= 0x02;
  if (largePrint13pt) evFlags |= 0x04;
  if (studyLayerV21) evFlags |= 0x08;
  buf[15] = evFlags;
  return buf;
}

function encodeEvangeliosV2TsvPayload(req = {}, detectedScript = "Latn") {
  const clean = (s) => String(s ?? "").replace(/[\r\n\t]+/g, " ");
  const sc = String(req.script || detectedScript || "Latn");
  const isArab = sc === "Arab" || sc === "Aran";
  const bookIsRtl = isArab || sc === "Hebr" || sc === "Syrc" || sc === "Thaa" || sc === "Nkoo";
  const guardaTextIsRtl = Boolean(req.guarda?.textIsRtl ?? req.guarda?.textRtl ?? req.guarda?.isRtl);
  const modeIcons = Array.isArray(req.marksMode) ? req.marksMode : req.marksMode?.icons;
  const marksQ = req.guarda?.marks?.icons?.[1] || modeIcons?.[1] || (isArab ? "؟" : "?");
  const lines = [
    [
      "META",
      clean(req.langCode || "es"),
      clean(req.bookCode || "MRK"),
      clean(req.bookTitle || "Evangelio"),
      clean(req.rangeSubtitle || ""),
      clean(req.belongsLabel || ""),
      req.isPortion ? "1" : "0",
      clean(req.portionLabel || ""),
      clean(sc),
      isArab ? "arab" : bookIsRtl ? "hebr" : "ltr",
      clean(req.vehicularLangCode || ""),
    ].join("\t"),
    [
      "GUARDA",
      clean(marksQ),
      clean(req.guarda?.retell || "Contar"),
      clean(req.guarda?.shine || "Brilla"),
      clean(req.guarda?.question || "Preguntas"),
      clean(req.guarda?.step || "Obedecer"),
      guardaTextIsRtl ? "1" : "0",
    ].join("\t"),
  ];
  const pushEncs = (list, sideTag) => {
    for (let idx = 0; idx < (Array.isArray(list) ? list : []).length; idx += 1) {
      const enc = list[idx];
      lines.push([
        "ENC",
        sideTag,
        clean(enc.encounterId || enc.id || ""),
        clean(enc.book || req.bookCode || "MRK"),
        Number(enc.encounterInBook ?? enc.n ?? idx + 1) || 1,
        Number(enc.station ?? enc.st ?? 1) || 1,
        Number(enc.annualWeek ?? enc.w ?? idx + 1) || 1,
        (enc.annualPrimary ?? enc.ap) === true ? "1" : "0",
        clean(enc.symbolId || enc.sym || "sym-lamp-road"),
        clean(enc.rangeLabel || enc.range || ""),
        clean(enc.echoLabel || enc.echoRef || ""),
        clean(enc.echoText || enc.echoLine || ""),
        enc.pairSub === 1 || enc.pairSub === 2 ? String(enc.pairSub) : "",
      ].join("\t"));
      for (const v of Array.isArray(enc.verses) ? enc.verses : []) {
        lines.push(["V", sideTag, Number(v.chapter) || 1, Number(v.verse) || 1, v.isAnchor ? "1" : "0", clean(v.text || "")].join("\t"));
      }
    }
  };
  pushEncs(req.encounters, "M");
  if (Array.isArray(req.vehicularEncounters) && req.vehicularEncounters.length > 0) {
    pushEncs(req.vehicularEncounters, "V");
  }
  return new TextEncoder().encode(lines.join("\n"));
}

export async function runEvangeliosV2WorkerJob(payload = {}, emitProgress = () => {}) {
  const lang = String(payload.langCode || "es");
  const sampleText = (payload.encounters || [])
    .slice(0, 3)
    .flatMap((e) => (e.verses || []).slice(0, 6).map((v) => v.text || ""))
    .join(" ");
  const manifestLoaded = await ensureFontManifestLoaded();
  const ssotFonts = manifestLoaded.scriptFonts || FONT_FILE_BY_SCRIPT;
  const detectedScript = resolveScriptIso15924ForLang(lang, payload.script || "", sampleText);
  const primaryFontFile = payload.fontFile || ssotFonts[detectedScript] || FONT_FILE_BY_SCRIPT[detectedScript] || "CharisSIL-Regular.ttf";
  const fontFsm = createFontLoadingHarelFsm();
  const isDiglossic = Number(payload.editionId) === 18 && Array.isArray(payload.vehicularEncounters) && payload.vehicularEncounters.length > 0;
  const vehSample = isDiglossic
    ? payload.vehicularEncounters.slice(0, 3).flatMap((e) => (e.verses || []).slice(0, 6).map((v) => v.text || "")).join(" ")
    : "";
  const vehScript = isDiglossic
    ? resolveScriptIso15924ForLang(payload.vehicularLangCode || "es", "", vehSample)
    : "Latn";
  const vehFontFile = payload.vehicularFontFile || ssotFonts[vehScript] || FONT_FILE_BY_SCRIPT[vehScript] || "CharisSIL-Regular.ttf";
  const reuseVehAsF2 = isDiglossic
    && vehFontFile === "CharisSIL-Regular.ttf"
    && primaryFontFile !== "CharisSIL-Regular.ttf"
    && !payload.vehicularFontBytes;
  const mfMap = payload.fontManifestMap || null;
  const [f1Meta, f2Meta, vehMeta] = await Promise.all([
    resolveFontManifestEntry(primaryFontFile, mfMap),
    primaryFontFile === "CharisSIL-Regular.ttf" ? null : resolveFontManifestEntry("CharisSIL-Regular.ttf", mfMap),
    isDiglossic && vehFontFile !== primaryFontFile && !reuseVehAsF2 ? resolveFontManifestEntry(vehFontFile, mfMap) : null,
  ]);
  const [wasmExports, f1Bytes, f2Bytes, vehBytesRaw] = await Promise.all([
    ensureWorkerWasmExports(payload.wasmUrl, payload.wasmBytes),
    ensureFontBytesLoaded(primaryFontFile, payload.fontUrl, payload.fontBytes, fontFsm, f1Meta),
    primaryFontFile === "CharisSIL-Regular.ttf"
      ? Promise.resolve(null)
      : ensureFontBytesLoaded("CharisSIL-Regular.ttf", "", payload.fallbackLatinBytes, null, f2Meta),
    isDiglossic && vehFontFile !== primaryFontFile && !reuseVehAsF2
      ? ensureFontBytesLoaded(vehFontFile, "", payload.vehicularFontBytes, null, vehMeta)
      : Promise.resolve(null),
  ]);
  const vehBytes = reuseVehAsF2 ? f2Bytes : vehBytesRaw;
  const needsFallback = primaryFontFile !== "CharisSIL-Regular.ttf";
  const needsVehicular = isDiglossic && vehFontFile !== primaryFontFile;
  if (
    !wasmExports
    || !f1Bytes
    || (needsFallback && !f2Bytes)
    || (needsVehicular && !vehBytes)
    || typeof wasmExports.wasm_render_evangelios_v2_manual !== "function"
  ) {
    return {
      type: "evangelios-v2-offline-notice",
      lang,
      fontFile: !f1Bytes
        ? primaryFontFile
        : (needsFallback && !f2Bytes)
          ? "CharisSIL-Regular.ttf"
          : (needsVehicular && !vehBytes)
            ? vehFontFile
            : primaryFontFile,
      detectedScript,
      wasmReady: Boolean(wasmExports),
      parts: [],
    };
  }
  const specBytes = buildEvangeliosSpecBytes16({
    editionId: isDiglossic ? 18 : 17,
    booklet4n: Boolean(payload.booklet4n),
    letter: Boolean(payload.letter),
    largePrint13pt: Boolean(payload.largePrint13pt),
    studyLayerV21: Boolean(payload.studyLayerV21),
  });
  const tsvBytes = encodeEvangeliosV2TsvPayload(payload, detectedScript);
  let outCap = 6 * 1024 * 1024;
  let f1Ptr = 0, f2Ptr = 0, vehPtr = 0, specPtr = 0, payPtr = 0, descPtr = 0, outPtr = 0;
  const parts = [];
  const readLastError = () => readWasmLastErrorByFn(wasmExports, "wasm_evangelios_v2_last_error");
  try {
    f1Ptr = wasmExports.wasm_alloc(f1Bytes.byteLength) >>> 0;
    f2Ptr = f2Bytes ? wasmExports.wasm_alloc(f2Bytes.byteLength) >>> 0 : 0;
    vehPtr = reuseVehAsF2 && f2Ptr ? f2Ptr : (vehBytes ? wasmExports.wasm_alloc(vehBytes.byteLength) >>> 0 : 0);
    specPtr = wasmExports.wasm_alloc(16) >>> 0;
    payPtr = wasmExports.wasm_alloc(tsvBytes.byteLength) >>> 0;
    descPtr = wasmExports.wasm_alloc(16) >>> 0;
    outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
    if (!f1Ptr || (f2Bytes && !f2Ptr) || (vehBytes && !reuseVehAsF2 && !vehPtr) || !specPtr || !payPtr || !descPtr || !outPtr) {
      throw new Error("WASM alloc failed in runEvangeliosV2WorkerJob");
    }
    new Uint8Array(wasmExports.memory.buffer, f1Ptr, f1Bytes.byteLength).set(f1Bytes);
    if (f2Ptr && f2Bytes) new Uint8Array(wasmExports.memory.buffer, f2Ptr, f2Bytes.byteLength).set(f2Bytes);
    if (vehPtr && vehBytes && !reuseVehAsF2) new Uint8Array(wasmExports.memory.buffer, vehPtr, vehBytes.byteLength).set(vehBytes);
    new Uint8Array(wasmExports.memory.buffer, specPtr, 16).set(specBytes);
    new Uint8Array(wasmExports.memory.buffer, payPtr, tsvBytes.byteLength).set(tsvBytes);
    let totalParts = 1;
    for (let pIdx = 0; pIdx < totalParts; pIdx += 1) {
      let written = wasmExports.wasm_render_evangelios_v2_manual(
        f1Ptr, f1Bytes.byteLength,
        f2Ptr, f2Bytes ? f2Bytes.byteLength : 0,
        vehPtr, vehBytes ? vehBytes.byteLength : 0,
        specPtr, 16,
        payPtr, tsvBytes.byteLength,
        pIdx, descPtr, outPtr, outCap,
      );
      if (typeof wasmExports.wasm_evangelios_v2_last_parts_count === "function") {
        totalParts = wasmExports.wasm_evangelios_v2_last_parts_count() >>> 0;
      }
      if (!written && totalParts === 0) {
        throw new Error(readLastError() || `WASM Evangelios V2 render failed at part ${pIdx + 1}`);
      }
      totalParts = Math.max(1, totalParts);
      if (!written && outCap < 12 * 1024 * 1024) {
        wasmExports.wasm_free(outPtr, outCap);
        outPtr = 0;
        outCap = 12 * 1024 * 1024;
        outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
        if (!outPtr) throw new Error("WASM retry alloc failed in runEvangeliosV2WorkerJob");
        written = wasmExports.wasm_render_evangelios_v2_manual(
          f1Ptr, f1Bytes.byteLength,
          f2Ptr, f2Bytes ? f2Bytes.byteLength : 0,
          vehPtr, vehBytes ? vehBytes.byteLength : 0,
          specPtr, 16,
          payPtr, tsvBytes.byteLength,
          pIdx, descPtr, outPtr, outCap,
        );
      }
      if (!written) {
        throw new Error(readLastError() || `WASM PDF output overflow or empty at part ${pIdx + 1}/${totalParts}`);
      }
      const pdf = new Uint8Array(written);
      pdf.set(new Uint8Array(wasmExports.memory.buffer, outPtr, written));
      const dv = new DataView(wasmExports.memory.buffer, descPtr, 16);
      const totalPages = dv.getUint32(4, true);
      parts.push({ partIndex: pIdx, totalParts, totalPages, pdfBytes: pdf });
      emitProgress({ type: "evangelios-v2-progress", partIndex: pIdx + 1, totalParts, bytes: written });
    }
    if (parts.length < totalParts) {
      throw new Error(`WASM PDF truncated: ${parts.length}/${totalParts} parts`);
    }
  } finally {
    if (f1Ptr) wasmExports.wasm_free(f1Ptr, f1Bytes.byteLength);
    if (f2Ptr && f2Bytes) wasmExports.wasm_free(f2Ptr, f2Bytes.byteLength);
    if (vehPtr && vehBytes && !reuseVehAsF2) wasmExports.wasm_free(vehPtr, vehBytes.byteLength);
    if (specPtr) wasmExports.wasm_free(specPtr, 16);
    if (payPtr) wasmExports.wasm_free(payPtr, tsvBytes.byteLength);
    if (descPtr) wasmExports.wasm_free(descPtr, 16);
    if (outPtr) wasmExports.wasm_free(outPtr, outCap);
  }
  return {
    type: "evangelios-v2-complete",
    lang,
    bookCode: String(payload.bookCode || "MRK"),
    detectedScript,
    fontFile: primaryFontFile,
    editionId: isDiglossic ? 18 : 17,
    parts,
  };
}

function readWasmLastErrorByFn(wasmExports, fnName) {
  let rustErr = "";
  const errFn = wasmExports?.[fnName];
  if (typeof errFn === "function") {
    const errCap = 2048;
    const errPtr = wasmExports.wasm_alloc(errCap) >>> 0;
    if (errPtr) {
      try {
        const errLen = errFn(errPtr, errCap) >>> 0;
        if (errLen > 0) {
          rustErr = new TextDecoder().decode(new Uint8Array(wasmExports.memory.buffer, errPtr, Math.min(errLen, errCap)));
        }
      } finally {
        wasmExports.wasm_free(errPtr, errCap);
      }
    }
  }
  return rustErr;
}

async function runFelicesWasmWorkerJob(payload = {}, onProgress = null) {
  const emitProgress = typeof onProgress === "function" ? onProgress : () => {};
  const lang = String(payload.lang || "es").trim() || "es";
  const detectedScript = resolveScriptIso15924ForLang(lang, payload.script || "", payload.coverTitle || "");
  await ensureFontManifestLoaded();
  const primaryFontFile = resolveFontFileForLangOrScript(lang, detectedScript);
  const f1Meta = await resolveFontManifestEntry(primaryFontFile, payload.fontManifestMap);
  const f2Meta = primaryFontFile === "CharisSIL-Regular.ttf"
    ? null
    : await resolveFontManifestEntry("CharisSIL-Regular.ttf", payload.fontManifestMap);
  const [wasmExports, f1Bytes, f2Bytes] = await Promise.all([
    ensureWorkerWasmExports(payload.wasmUrl, payload.wasmBytes),
    ensureFontBytesLoaded(primaryFontFile, payload.fontUrl, payload.fontBytes, null, f1Meta),
    primaryFontFile === "CharisSIL-Regular.ttf"
      ? Promise.resolve(null)
      : ensureFontBytesLoaded("CharisSIL-Regular.ttf", "", payload.fallbackLatinBytes, null, f2Meta),
  ]);
  if (!wasmExports || !f1Bytes || typeof wasmExports.wasm_compose_felices_pdf !== "function") {
    throw new Error(`Felices WASM or font unavailable for '${lang}' (${primaryFontFile})`);
  }
  const ekfl = encodeEkflBinaryPayload({
    ...payload,
    secondaryFontBytes: f2Bytes instanceof Uint8Array ? f2Bytes : null,
  });
  let f1Ptr = 0, payPtr = 0, descPtr = 0, outPtr = 0, outCap = 6 * 1024 * 1024;
  try {
    f1Ptr = wasmExports.wasm_alloc(f1Bytes.byteLength) >>> 0;
    payPtr = wasmExports.wasm_alloc(ekfl.byteLength) >>> 0;
    descPtr = wasmExports.wasm_alloc(16) >>> 0;
    outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
    if (!f1Ptr || !payPtr || !descPtr || !outPtr) throw new Error("WASM alloc failed in runFelicesWasmWorkerJob");
    new Uint8Array(wasmExports.memory.buffer, f1Ptr, f1Bytes.byteLength).set(f1Bytes);
    new Uint8Array(wasmExports.memory.buffer, payPtr, ekfl.byteLength).set(ekfl);
    let written = wasmExports.wasm_compose_felices_pdf(f1Ptr, f1Bytes.byteLength, payPtr, ekfl.byteLength, outPtr, outCap, descPtr) >>> 0;
    if (written > outCap && written <= 24 * 1024 * 1024) {
      wasmExports.wasm_free(outPtr, outCap);
      outCap = written;
      outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
      if (!outPtr) throw new Error("WASM grow alloc failed in runFelicesWasmWorkerJob");
      written = wasmExports.wasm_compose_felices_pdf(f1Ptr, f1Bytes.byteLength, payPtr, ekfl.byteLength, outPtr, outCap, descPtr) >>> 0;
    }
    if (!written || written > outCap) {
      const rustErr = readWasmLastErrorByFn(wasmExports, "wasm_felices_last_error");
      throw new Error(rustErr || "Felices WASM compose returned empty or oversized PDF");
    }
    const pdfBytes = new Uint8Array(written);
    pdfBytes.set(new Uint8Array(wasmExports.memory.buffer, outPtr, written));
    const dv = new DataView(wasmExports.memory.buffer, descPtr, 16);
    const totalPages = dv.getUint32(4, true);
    emitProgress({ type: "felices-pdf-progress", lang, bytes: written, totalPages });
    return { type: "felices-pdf-complete", lang, totalPages, pdfBytes };
  } finally {
    if (f1Ptr) wasmExports.wasm_free(f1Ptr, f1Bytes.byteLength);
    if (payPtr) wasmExports.wasm_free(payPtr, ekfl.byteLength);
    if (descPtr) wasmExports.wasm_free(descPtr, 16);
    if (outPtr) wasmExports.wasm_free(outPtr, outCap);
  }
}

if (typeof self !== "undefined" && typeof self.addEventListener === "function" && typeof self.postMessage === "function") {
  self.addEventListener("message", async (ev) => {
    const data = ev?.data || {};
    if (data.type === "CANCEL_JOB" && data.jobId) {
      cancelledWorkerJobIds.add(String(data.jobId));
      return;
    }
    const activeJobId = data.jobId ? String(data.jobId) : "";
    try {
      const result = data.type === "RENDER_EVANGELIOS_V2"
        ? await runEvangeliosV2WorkerJob(data, (prog) => self.postMessage(prog))
        : data.type === "RENDER_FELICES_PDF"
          ? await runFelicesWasmWorkerJob(data, (prog) => self.postMessage(prog))
          : data.type === "EXTRACT_GLYPH_CONTOURS"
            ? await handleExtractGlyphContoursRpc(data, ensureWorkerWasmExports)
            : await runWorkerTandaJob(data, (prog) => self.postMessage(prog));
      const transferables = result?.type === "evangelios-v2-complete"
        ? (result.parts || []).map((p) => p?.pdfBytes?.buffer).filter(Boolean)
        : result?.type === "felices-pdf-complete" && result?.pdfBytes?.buffer
          ? [result.pdfBytes.buffer]
          : result?.type === "glyph-contours-ready" && result?.f32Buffer instanceof ArrayBuffer
            ? [result.f32Buffer]
            : [];
      self.postMessage(result, transferables);
    } catch (err) {
      self.postMessage({
        type: "tanda-error",
        aborted: err?.name === "AbortError",
        name: err?.name || "Error",
        error: String(err?.message || err),
      });
    } finally {
      if (activeJobId) cancelledWorkerJobIds.delete(activeJobId);
    }
  });
}

export {
  createFontLoadingHarelFsm,
  extractGlyphContoursWithWorkerWasm,
  resolveFontFileForLangOrScript,
  resolveScriptIso15924ForLang,
  resolveTier0AssetFontFilename,
} from "./dosis.js";
export { dispatchGlyphContoursWorkerRpc, extractGlyphContoursFromWasmF32, handleExtractGlyphContoursRpc } from "./print_guide_and_imposition.js";
