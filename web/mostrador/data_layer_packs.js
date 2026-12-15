import { CANONICAL_BOOK_ORDER } from "./bridge_and_chapter.js";
import {
  decodeBookFrameTsvBytesInPlayerWasm,
  decodeRlzBookTsvBytesInPlayerWasm,
  decodeZstdFrameInPlayerWasm,
  packFsstSymbolTableBytes,
  parseBookTsvIntoChapters,
  reconstructMatrixChapterFromDictPool,
  allocWasmBuffer,
  freeWasmBuffer,
  SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
  verifyEd25519ManifestSignature,
  verifyEd25519ManifestSignatureAsync,
} from "./data_layer_wasm_codecs.js";
import { STATUS } from "./data_layer.js";
import {
  computeBooksDirectoryBytesJs,
  computeSha256HexWebCrypto,
  decodeRfc8878RawZstdFrameJs,
  parseAndVerifyEkpackV3PreDecompressAsync,
  parseEkpackContainerJs,
  parseEkpackPreamble32Js,
  parseEm2MetaTrailerBytes,
} from "./ekpack_binary_codec.js";
import { inspectDeltaZstPatch, sliceVaultEkpackRange, truncateAtWordBoundary } from "./offline_mesh.js";

// ============================================================================
// web/mostrador/data_layer_packs.js — Lector HTTP 206 Range (.ekpack / Frame 67 RLZ / Matrix Tier0)
// y enrutador de mounts regionales (ex pack_route_resolver.js · SLICE-HIG20B-03).
// ============================================================================

const REGIONAL_PACK_SHARD_COUNT = 12;

export const CORE_WEB_BOOK_NAMES_LANGS = Object.freeze(
  new Set([
    "ar", "bn", "en", "es-1909", "es", "fa", "fr", "grc", "he", "hi", "id", "ja", "pt", "ru",
    "stp", "ur", "zh-Hans",
  ]),
);

export const REGIONAL_PACK_MOUNT_BASES = Object.freeze(
  Array.from({ length: REGIONAL_PACK_SHARD_COUNT }, (_, idx) => `packs-r${String(idx + 1).padStart(2, "0")}`),
);

const REGIONAL_MOUNT_SET = new Set(REGIONAL_PACK_MOUNT_BASES);

/** Normalizes a relative `.ekpack` mount prefix. */
export function normalizePackMountBase(rawBase) {
  const clean = String(rawBase || "").trim().replace(/^\/+|\/+$/g, "");
  return clean === "packs" || clean === "data/packs" || REGIONAL_MOUNT_SET.has(clean) ? clean : "";
}

/** Deterministic regional shard slot (`packs-r01`..`packs-r12`) for an ISO/BCP-47 code. */
export function computeRegionalPackMount(lang) {
  const clean = String(lang || "es").trim().toLowerCase() || "es";
  let hash = 2166136261;
  for (let i = 0; i < clean.length; i += 1) {
    hash ^= clean.charCodeAt(i);
    hash = Math.imul(hash, 16777619) >>> 0;
  }
  return `packs-r${String((hash % REGIONAL_PACK_SHARD_COUNT) + 1).padStart(2, "0")}`;
}

function normalizeCandidatePath(rawPath) {
  return String(rawPath || "").trim().replace(/^\/+/, "");
}

function isMatrixTier0Lang(cleanLang) {
  return cleanLang === "matrix_tier0" || cleanLang === "tier0";
}

/** Resolves ordered candidate paths for `book_names/<lang>.json`. */
export function resolveCandidateBookNamesUrls(lang, options = {}) {
  const raw = String(lang || "").trim();
  if (!raw) return [];
  if (CORE_WEB_BOOK_NAMES_LANGS.has(raw)) {
    return [`data/book_names/${raw}.json`, `packs/book_names/${raw}.json`];
  }
  const cleanLc = raw.toLowerCase();
  const out = [];
  const push = (rel) => { if (rel && !out.includes(rel)) out.push(rel); };
  const packCat = options?.packCatalog || null;
  if (Array.isArray(packCat?.packs)) {
    const entry = packCat.packs.find((p) => String(p?.lang || "").trim().toLowerCase() === cleanLc);
    if (entry) {
      const mount = normalizePackMountBase(entry.mount_base || entry.mountBase || entry.regionalMount);
      if (mount && mount !== "data/packs") push(`${mount}/book_names/${raw}.json`);
    }
  }
  push(`packs/book_names/${raw}.json`);
  push(`data/book_names/${raw}.json`);
  return out;
}

/** Resolves the canonical primary `.ekpack` path preserving BCP-47 case. */
export function resolvePackRoute(lang, manifestItem = null) {
  const rawLang = String(lang || "es").trim() || "es";
  const cleanLang = rawLang.toLowerCase();
  if (isMatrixTier0Lang(cleanLang)) return "data/packs/matrix_tier0.ekpack";
  const canonicalLang = String(manifestItem?.lang || rawLang).trim() || rawLang;
  const explicitUrl = normalizeCandidatePath(manifestItem?.ekpackUrl || manifestItem?.url);
  if (explicitUrl && explicitUrl.endsWith(".ekpack") && !explicitUrl.startsWith("data/packs/")) return explicitUrl;
  const explicitMount = normalizePackMountBase(
    manifestItem?.mount_base || manifestItem?.mountBase || manifestItem?.regionalMount,
  );
  return explicitMount ? `${explicitMount}/${canonicalLang}.ekpack` : `packs/${canonicalLang}.ekpack`;
}

/** Builds ordered fallback `.ekpack` candidate URLs with failed probe pruning. */
export function resolveCandidatePackUrls(lang, options = {}) {
  const rawLang = String(lang || "es").trim() || "es";
  const cleanLang = rawLang.toLowerCase();
  const failedProbes = options?.failedProbes;
  const isFailed = (c) => (!failedProbes ? false : typeof failedProbes.has === "function" ? failedProbes.has(c) : Array.isArray(failedProbes) && failedProbes.includes(c));
  if (isMatrixTier0Lang(cleanLang)) return isFailed("data/packs/matrix_tier0.ekpack") ? [] : ["data/packs/matrix_tier0.ekpack"];

  const out = [];
  const pushCandidate = (candidate) => {
    const norm = normalizeCandidatePath(candidate);
    if (norm && !out.includes(norm) && !isFailed(norm)) out.push(norm);
  };
  const manifestItem = options?.manifestItem || null;
  const packCat = options?.packCatalog || null;
  const catEntry = Array.isArray(packCat?.packs)
    ? packCat.packs.find((p) => String(p?.lang || "").trim().toLowerCase() === cleanLang) || null
    : null;
  const canonicalLang = String(catEntry?.lang || manifestItem?.lang || rawLang).trim() || rawLang;

  for (const srcEntry of [manifestItem, catEntry]) {
    if (!srcEntry) continue;
    pushCandidate(srcEntry.ekpackUrl || srcEntry.url);
    const m = normalizePackMountBase(srcEntry.mount_base || srcEntry.mountBase || srcEntry.regionalMount);
    if (m) pushCandidate(`${m}/${canonicalLang}.ekpack`);
  }
  const mounts = Array.isArray(packCat?.pack_mounts)
    ? packCat.pack_mounts.map((m) => normalizePackMountBase(typeof m === "string" ? m : m?.base_url)).filter(Boolean)
    : [];
  const orderedBases = mounts.length > 0 ? mounts : ["packs"];
  for (const base of orderedBases) pushCandidate(`${base}/${canonicalLang}.ekpack`);
  pushCandidate(`packs/${canonicalLang}.ekpack`);
  if (options?.includeRegionalFallback) pushCandidate(`${computeRegionalPackMount(cleanLang)}/${canonicalLang}.ekpack`);
  pushCandidate(`data/packs/${canonicalLang}.ekpack`);

  if (canonicalLang !== cleanLang) {
    for (const base of orderedBases) pushCandidate(`${base}/${cleanLang}.ekpack`);
    pushCandidate(`packs/${cleanLang}.ekpack`);
    if (options?.includeRegionalFallback) pushCandidate(`${computeRegionalPackMount(cleanLang)}/${cleanLang}.ekpack`);
    pushCandidate(`data/packs/${cleanLang}.ekpack`);
  }
  return out;
}

function decodeBase64ToBytesJs(b64) {
  const clean = String(b64 || "").trim();
  if (!clean) return new Uint8Array(0);
  if (typeof atob === "function") {
    const bin = atob(clean);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i += 1) out[i] = bin.charCodeAt(i);
    return out;
  }
  return typeof Buffer !== "undefined" ? new Uint8Array(Buffer.from(clean, "base64")) : new Uint8Array(0);
}

function sliceFrameSha256HexJs(rawFrameHashes, frameIdx) {
  const idx = Number(frameIdx);
  if (!(rawFrameHashes instanceof Uint8Array) || !Number.isInteger(idx) || idx < 0 || (idx + 1) * 32 > rawFrameHashes.byteLength) {
    return "";
  }
  let hex = "";
  const base = idx * 32;
  for (let i = 0; i < 32; i += 1) hex += rawFrameHashes[base + i].toString(16).padStart(2, "0");
  return hex;
}

const EMBEDDED_SEED_PACK_LANGS = new Set(["es", "en", "stp", "he", "grc", "matrix_tier0"]);

/** Creates HTTP-206 range readers for signed `.ekpack` Bible packs and `matrix_tier0.ekpack`. */
export function createPackRangeLoaders({
  getJson,
  loadBytes,
  ekpackHeaderCache,
  failedPackProbes,
  sourceGetRangeBytes,
  sourceIsFetch,
  ensurePlayerWasmLoaded,
  LANG_RE,
  BOOK_RE,
  STATUS,
} = {}) {
  async function readEkpackSlice(relPath, startByte, endByteInclusive) {
    const s = Math.max(0, Number(startByte) || 0);
    const e = Math.max(s, Number(endByteInclusive) || s);
    const vaultedSlice = await sliceVaultEkpackRange(relPath, s, e);
    if (vaultedSlice && vaultedSlice.byteLength > 0) return vaultedSlice;
    if (typeof sourceGetRangeBytes === "function") return sourceGetRangeBytes(relPath, s, e);
    const full = await loadBytes(relPath);
    if (!full || s >= full.byteLength) return null;
    return full.subarray(s, Math.min(full.byteLength, e + 1));
  }

  async function resolvePackCandidatePaths(baseLang) {
    const vaultHead = await sliceVaultEkpackRange(baseLang, 0, 31);
    if (vaultHead && vaultHead.byteLength >= 32) return [`packs/${baseLang}.ekpack`];
    if (EMBEDDED_SEED_PACK_LANGS.has(baseLang)) return [`packs/${baseLang}.ekpack`, `data/packs/${baseLang}.ekpack`];
    const packCat = await getJson("data/offline_packs_catalog.json").catch(() => null);
    const availLangs = Array.isArray(packCat?.available_pack_langs)
      ? packCat.available_pack_langs
      : Array.isArray(packCat?.packs)
        ? packCat.packs.map((p) => String(p?.lang || ""))
        : null;
    if (sourceIsFetch && Array.isArray(availLangs) && availLangs.length > 0 && !availLangs.some((a) => String(a || "").trim().toLowerCase() === baseLang.toLowerCase())) {
      return [];
    }
    return resolveCandidatePackUrls(baseLang, { packCatalog: packCat, failedProbes: failedPackProbes });
  }

  async function resolvePackHeaderInfo(baseLang) {
    const candidates = await resolvePackCandidatePaths(baseLang);
    for (const relPack of candidates) {
      if (failedPackProbes.has(relPack)) continue;
      const hdrInfo = await ekpackHeaderCache.get(relPack, async () => {
        const headProbe = await readEkpackSlice(relPack, 0, 98303);
        if (!headProbe || headProbe.byteLength < 32) {
          if (sourceIsFetch) failedPackProbes.add(relPack);
          return null;
        }
        const preamble = parseEkpackPreamble32Js(headProbe);
        if (!preamble) return null;
        const f0End = preamble.frame0Offset + preamble.frame0ByteLen;
        const f0Envelope = f0End <= headProbe.byteLength
          ? headProbe.subarray(preamble.frame0Offset, f0End)
          : await readEkpackSlice(relPack, preamble.frame0Offset, f0End - 1);
        if (!f0Envelope || f0Envelope.byteLength < 12) return null;
        const playerWasm = await ensurePlayerWasmLoaded();
        let ev3VerifySlice = headProbe;
        if (f0End > headProbe.byteLength) {
          ev3VerifySlice = new Uint8Array(preamble.frame0Offset + f0Envelope.byteLength);
          ev3VerifySlice.set(headProbe.subarray(0, 32), 0);
          ev3VerifySlice.set(f0Envelope, preamble.frame0Offset);
        }
        let verifiedEv3;
        try {
          verifiedEv3 = await parseAndVerifyEkpackV3PreDecompressAsync(ev3VerifySlice, {
            expectedPubKeyHex: SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
            expectedLang: String(baseLang || "").trim().toLowerCase(),
            allowDevTest: false,
            wasmPlayerMod: playerWasm,
          });
        } catch (err) {
          const msg = String(err?.message || err || "");
          const reason = msg.includes("ERR_UNPINNED_ED25519_KEY") ? "UNPINNED_ED25519_KEY"
            : msg.includes("ERR_LANG_REPLAY_MISMATCH") ? "EKPACK_LANG_REPLAY"
            : msg.includes("ERR_DEV_TEST") ? "EKPACK_DEV_SIGNATURE_FORBIDDEN"
            : "EKPACK_ED25519_PRE_ZSTD_REJECTED";
          return { ed25519Invalid: true, reason, relPack };
        }
        const { ev3, hdr, symZstdSlice, metaZstdSlice } = verifiedEv3;
        if (!verifyEd25519ManifestSignature(ev3.signingPayload219, ev3.signatureHex, SOVEREIGN_ED25519_PUBLIC_KEY_HEX.toLowerCase(), playerWasm)) {
          return { ed25519Invalid: true, reason: "EKPACK_SYNC_ED25519_MISMATCH", relPack };
        }
        const packedSymbols = !hdr.fsst_symbol_table || (Array.isArray(hdr.fsst_symbol_table) && hdr.fsst_symbol_table.length === 0)
          ? (ev3.symZstdLen > 0 ? symZstdSlice : new Uint8Array([0, 0]))
          : packFsstSymbolTableBytes(hdr.fsst_symbol_table);
        if (Array.isArray(hdr.books) && hdr.books.length > 0) {
          if (!(metaZstdSlice instanceof Uint8Array) || metaZstdSlice.byteLength === 0) {
            return { ed25519Invalid: true, reason: "EKPACK_META_ZSTD_INVALID", relPack };
          }
          try {
            const metaRaw = decodeRfc8878RawZstdFrameJs(metaZstdSlice, playerWasm, 256 * 1024);
            const em2 = parseEm2MetaTrailerBytes(metaRaw, hdr.books.length);
            if (!em2.valid || !em2.hasEm2) return { ed25519Invalid: true, reason: "EKPACK_EM2_TRAILER_INVALID", relPack };
            if ((await computeSha256HexWebCrypto(symZstdSlice)) !== em2.symSha256Hex) return { ed25519Invalid: true, reason: "EKPACK_SYM_ZSTD_TAMPERED", relPack };
            if ((await computeSha256HexWebCrypto(computeBooksDirectoryBytesJs(hdr.books))) !== em2.booksDirSha256Hex) return { ed25519Invalid: true, reason: "EKPACK_BOOKS_DIR_TAMPERED", relPack };
            for (let bi = 0; bi < hdr.books.length; bi += 1) {
              const hexStr = em2.bookSha256Hexes[bi];
              if (hdr.books[bi].frame_sha256_hex && String(hdr.books[bi].frame_sha256_hex).toLowerCase() !== hexStr) {
                return { ed25519Invalid: true, reason: "EKPACK_META_ZSTD_INVALID", relPack };
              }
              if (!hdr.books[bi].frame_sha256_hex) hdr.books[bi].frame_sha256_hex = hexStr;
            }
            if (hdr.intralang_rlz || ev3.hasFrame67) {
              if (!em2.frame67Sha256Hex || em2.frame67Sha256Hex !== ev3.frame67Sha256Hex) return { ed25519Invalid: true, reason: "FRAME67_META_HASH_MISMATCH", relPack };
              if (hdr.intralang_rlz?.frame_sha256_hex && String(hdr.intralang_rlz.frame_sha256_hex).toLowerCase() !== ev3.frame67Sha256Hex) return { ed25519Invalid: true, reason: "FRAME67_META_HASH_MISMATCH", relPack };
              if (hdr.intralang_rlz) hdr.intralang_rlz.frame_sha256_hex = ev3.frame67Sha256Hex;
            }
          } catch {
            return { ed25519Invalid: true, reason: "EKPACK_META_ZSTD_INVALID", relPack };
          }
        }
        return { relPack, preamble, ev3, hdr, packedSymbols };
      });
      if (hdrInfo) return hdrInfo;
    }
    return null;
  }

  async function loadBookFromEkpackRange(lang, book) {
    const reqLang = String(lang || "");
    if (!LANG_RE.test(reqLang) || !BOOK_RE.test(String(book))) return { status: STATUS.UNAVAILABLE, data: null, reason: "invalid_key" };
    const isIntralang1909 = reqLang === "es-1909";
    const hdrInfo = await resolvePackHeaderInfo(isIntralang1909 ? "es" : reqLang);
    if (!hdrInfo) return { status: STATUS.UNAVAILABLE, data: null, reason: "missing" };
    if (hdrInfo.ed25519Invalid) return { status: STATUS.UNAVAILABLE, data: null, reason: hdrInfo.reason || "EKPACK_ED25519_INVALID" };

    const bookEntry = (hdrInfo.hdr.books || []).find((b) => b.usfm_id === book);
    if (!bookEntry) return { status: STATUS.UNAVAILABLE, data: null, reason: "book_missing_in_ekpack" };
    const frameBytes = await readEkpackSlice(hdrInfo.relPack, bookEntry.frame_byte_offset, bookEntry.frame_byte_offset + bookEntry.frame_byte_len - 1);
    if (!frameBytes || frameBytes.byteLength !== bookEntry.frame_byte_len) return { status: STATUS.UNAVAILABLE, data: null, reason: "ekpack_range_incomplete" };
    if (!bookEntry.frame_sha256_hex) return { status: STATUS.UNAVAILABLE, data: null, reason: "EKPACK_BOOK_FRAME_SHA256_MISSING" };
    if ((await computeSha256HexWebCrypto(frameBytes)) !== String(bookEntry.frame_sha256_hex).toLowerCase()) {
      return { status: STATUS.UNAVAILABLE, data: null, reason: "EKPACK_BOOK_FRAME_SHA256_MISMATCH" };
    }
    const playerWasm = await ensurePlayerWasmLoaded();
    if (!playerWasm) return { status: STATUS.UNAVAILABLE, data: null, reason: "player_wasm_unavailable" };

    let bookTsvBytes = decodeBookFrameTsvBytesInPlayerWasm(playerWasm, frameBytes, hdrInfo.packedSymbols, Number(hdrInfo.hdr.unicode_block_base) || 0, Number(bookEntry.decompressed_len) || 0);
    let transferredBytes = frameBytes.byteLength;

    if (isIntralang1909) {
      const rlzDesc = hdrInfo.hdr.intralang_rlz;
      if (!rlzDesc || !rlzDesc.frame_byte_len) return { status: STATUS.UNAVAILABLE, data: null, reason: "frame67_missing" };
      const f67Bytes = await ekpackHeaderCache.get(`${hdrInfo.relPack}#frame67`, () => readEkpackSlice(hdrInfo.relPack, rlzDesc.frame_byte_offset, rlzDesc.frame_byte_offset + rlzDesc.frame_byte_len - 1));
      if (!f67Bytes || f67Bytes.byteLength !== rlzDesc.frame_byte_len) return { status: STATUS.UNAVAILABLE, data: null, reason: "frame67_range_incomplete" };
      if (f67Bytes.byteLength < 8 || new DataView(f67Bytes.buffer, f67Bytes.byteOffset, 4).getUint32(0, true) >>> 0 !== 0xfd2fb528) return { status: STATUS.UNAVAILABLE, data: null, reason: "FRAME67_ZSTD_TAMPERED" };
      if (!rlzDesc.frame_sha256_hex) return { status: STATUS.UNAVAILABLE, data: null, reason: "FRAME67_SHA256_MISSING" };
      if ((await computeSha256HexWebCrypto(f67Bytes)) !== String(rlzDesc.frame_sha256_hex).toLowerCase()) return { status: STATUS.UNAVAILABLE, data: null, reason: "FRAME67_SHA256_MISMATCH" };
      if (!rlzDesc.base_content_sha256_hex || String(rlzDesc.base_content_sha256_hex).toLowerCase() !== String(hdrInfo.hdr.content_digest_sha256_hex || "").toLowerCase()) return { status: STATUS.UNAVAILABLE, data: null, reason: "FRAME67_BASE_DIGEST_MISMATCH" };
      transferredBytes += inspectDeltaZstPatch(f67Bytes, { lang: "es", bytes: hdrInfo.preamble.totalFileBytes, sha256: hdrInfo.hdr.content_digest_sha256_hex }).deltaBytes;
      bookTsvBytes = decodeRlzBookTsvBytesInPlayerWasm(playerWasm, bookTsvBytes, Number(bookEntry.first_verse_ord) || 0, f67Bytes);
    }

    const chapters = parseBookTsvIntoChapters(bookTsvBytes);
    const bookOrdinal = Math.max(0, CANONICAL_BOOK_ORDER.indexOf(book));
    const tierVec = Array.isArray(hdrInfo.hdr.book_epistemic_tiers) ? hdrInfo.hdr.book_epistemic_tiers : null;
    const bookTierBits = tierVec && tierVec.length >= 17
      ? ((Number(tierVec[bookOrdinal >> 2]) || 0) >> ((bookOrdinal & 3) * 2)) & 0b11
      : reqLang === "he" || reqLang === "grc" ? 0 : reqLang === "stp" && bookOrdinal < 39 ? 2 : 1;
    let hasTier0 = reqLang === "he" || reqLang === "grc", hasTier1 = false, packHasTier2Scaffold = reqLang === "stp", hasTier3Unattested = false;
    if (tierVec && tierVec.length >= 17) {
      for (let bIdx = 0; bIdx < 66; bIdx += 1) {
        const tb = ((Number(tierVec[bIdx >> 2]) || 0) >> ((bIdx & 3) * 2)) & 0b11;
        if (tb === 0) hasTier0 = true;
        else if (tb === 1) hasTier1 = true;
        else if (tb === 2) packHasTier2Scaffold = true;
        else if (tb === 3) hasTier3Unattested = true;
      }
    }
    const isTier3PortionPack = !packHasTier2Scaffold && hasTier3Unattested && (hasTier1 || (Array.isArray(hdrInfo.hdr.books) && hdrInfo.hdr.books.length < 66));
    const bookEpistemicTier = bookTierBits === 0 ? "tier0_autograph_witness" : bookTierBits === 2 ? "tier2_nt_human_ot_synthesized" : bookTierBits === 3 ? "tier4_gmis_scaffold" : "tier1_canonical_human_66";
    const sovereignTier = packHasTier2Scaffold ? "tier2_nt_human_ot_synthesized" : isTier3PortionPack ? "tier_3_portion_ladder" : hasTier0 && !hasTier1 ? "tier0_autograph_witness" : bookTierBits === 3 ? "tier4_gmis_scaffold" : "tier1_canonical_human_66";
    const provenance = {
      tier: packHasTier2Scaffold ? "nt_human_ot_scaffold" : isTier3PortionPack ? "portion_ladder_tier3" : bookTierBits === 0 ? "autograph_witness_tier0" : "canonical_human_complete",
      sovereign_tier: sovereignTier,
      book_epistemic_tier: bookEpistemicTier,
      book_epistemic_tier_bits: bookTierBits,
      book_epistemic_tiers: tierVec,
      versification_tradition: hdrInfo.hdr.versification_tradition || "eng",
      source: isIntralang1909 ? "ekpack_http206_range_frame67_rlz" : "ekpack_http206_range",
      merkle_root: hdrInfo.hdr.merkle_root_sha256_hex,
      ed25519_verified: true,
    };
    return {
      status: STATUS.READY,
      data: { book, lang: reqLang, chapters, pericope_breaks: [], provenance, corpus_rev: hdrInfo.hdr.content_digest_sha256_hex?.slice(0, 12) || "ekpack-v2" },
      provenance,
      rangeBytesTransferred: transferredBytes,
    };
  }

  async function loadVerseFromEkpackO1(lang, verseOrdinal = 0) {
    const rawLang = String(lang || "es").trim() || "es";
    const baseLang = rawLang.toLowerCase() === "es-1909" ? "es" : rawLang;
    const candidatePaths = await resolvePackCandidatePaths(baseLang);
    let packBytes = null;
    for (const relPack of candidatePaths) {
      packBytes = await loadBytes(relPack);
      if (packBytes && packBytes.byteLength >= 32) break;
    }
    if (!packBytes) packBytes = (await loadBytes(`packs/${baseLang}.ekpack`)) || (await loadBytes(`data/packs/${baseLang}.ekpack`));
    const playerWasm = await ensurePlayerWasmLoaded();
    if (!packBytes || !playerWasm) return { status: STATUS.UNAVAILABLE, reason: "missing" };
    const parsedMeta = parseEkpackContainerJs(packBytes, playerWasm);
    const exports = playerWasm.exports;
    const packPtr = allocWasmBuffer(exports, packBytes.byteLength);
    const outCap = 8192;
    const outPtr = allocWasmBuffer(exports, outCap);
    try {
      new Uint8Array(exports.memory.buffer, packPtr, packBytes.byteLength).set(packBytes);
      const written = exports.decode_ekpack_verse_in_place(packPtr, packBytes.byteLength, Math.max(0, Number(verseOrdinal) || 0) >>> 0, outPtr, outCap);
      if (written <= 0) return { status: STATUS.UNAVAILABLE, reason: "decode_failed" };
      const line = new TextDecoder("utf-8").decode(new Uint8Array(exports.memory.buffer, outPtr, written));
      const tab = line.indexOf("\t");
      const osis = tab > 0 ? line.slice(0, tab) : "GEN.1.1";
      const text = tab > 0 ? line.slice(tab + 1) : line;
      return { status: STATUS.READY, osis, text, preview: truncateAtWordBoundary(text, 120), bookCount: parsedMeta.books.length };
    } finally {
      freeWasmBuffer(exports, packPtr, packBytes.byteLength);
      freeWasmBuffer(exports, outPtr, outCap);
    }
  }

  async function getPackBooks(lang) {
    const reqLang = String(lang || "").trim();
    if (!LANG_RE.test(reqLang)) return [];
    const hdrInfo = await resolvePackHeaderInfo(reqLang.toLowerCase() === "es-1909" ? "es" : reqLang);
    if (!hdrInfo || hdrInfo.ed25519Invalid) return [];
    return (hdrInfo.hdr.books || []).map((b) => String(b.usfm_id || "").trim().toUpperCase()).filter(Boolean);
  }

  async function loadChapterMatrixFromEkpackRange(book, chapter) {
    const relMatrix = "data/packs/matrix_tier0.ekpack";
    const hdrInfo = await ekpackHeaderCache.get(relMatrix, async () => {
      const headProbe = await readEkpackSlice(relMatrix, 0, 32767);
      if (!headProbe || headProbe.byteLength < 32) return null;
      const preamble = parseEkpackPreamble32Js(headProbe);
      if (!preamble) return null;
      const f0End = preamble.frame0Offset + preamble.frame0ByteLen;
      const f0Envelope = f0End <= headProbe.byteLength ? headProbe.subarray(preamble.frame0Offset, f0End) : await readEkpackSlice(relMatrix, preamble.frame0Offset, f0End - 1);
      if (!f0Envelope || f0Envelope.byteLength < 12) return null;
      const actualF0Len = new DataView(f0Envelope.buffer, f0Envelope.byteOffset, 4).getUint32(0, true);
      if (actualF0Len === 0 || 4 + actualF0Len > f0Envelope.byteLength) return null;
      const playerWasm = await ensurePlayerWasmLoaded();
      const hdr = JSON.parse(new TextDecoder("utf-8").decode(decodeRfc8878RawZstdFrameJs(f0Envelope.subarray(4, 4 + actualF0Len), playerWasm, 256 * 1024)));
      const pinnedPubKey = SOVEREIGN_ED25519_PUBLIC_KEY_HEX.toLowerCase();
      if (String(hdr.ed25519_public_key_hex || "").trim().toLowerCase() !== pinnedPubKey) return { ed25519Invalid: true };
      if (hdr.schema_crc32 !== undefined && Number(hdr.schema_crc32) !== 0x4e14c015) return { ed25519Invalid: true };
      const frameDirHex = String(hdr.frame_dir_sha256_hex || "").trim().toLowerCase();
      const rawFrameHashes = decodeBase64ToBytesJs(hdr.frame_hashes_b64);
      if (!/^[0-9a-f]{64}$/.test(frameDirHex) || rawFrameHashes.byteLength === 0 || rawFrameHashes.byteLength % 32 !== 0) return { ed25519Invalid: true };
      if (!(await verifyEd25519ManifestSignatureAsync(`EKOVOZ_MATRIX_TIER0_V2:${hdr.content_digest_sha256_hex}:${hdr.merkle_root_sha256_hex}:${frameDirHex}`, hdr.ed25519_signature_hex, pinnedPubKey, playerWasm))) {
        return { ed25519Invalid: true };
      }
      const dictIdx = Array.isArray(hdr.dict_frame) && hdr.dict_frame.length >= 4 ? Number(hdr.dict_frame[3]) : -1;
      const realiaIdx = Array.isArray(hdr.realia_frame) && hdr.realia_frame.length >= 4 ? Number(hdr.realia_frame[3]) : -1;
      if (!Number.isInteger(dictIdx) || dictIdx < 0 || !Number.isInteger(realiaIdx) || realiaIdx < 0) return { ed25519Invalid: true };
      const dirLines = [`D:${dictIdx}|R:${realiaIdx}`];
      const bookMap = new Map();
      for (const entry of hdr.books || []) {
        const bkCode = String(entry[0]);
        const fidx = entry.length >= 5 ? Number(entry[4]) : -1;
        if (!Number.isInteger(fidx) || fidx < 0) return { ed25519Invalid: true };
        dirLines.push(`B:${bkCode}:${fidx}`);
        bookMap.set(bkCode.toUpperCase(), { offset: Number(entry[1]) || 0, byteLen: Number(entry[2]) || 0, decLen: Number(entry[3]) || 0, frameIdx: fidx });
      }
      const windowMap = new Map();
      if (hdr.win_ranges && typeof hdr.win_ranges === "object") {
        for (const bkCode of Object.keys(hdr.win_ranges).sort()) {
          const wins = hdr.win_ranges[bkCode];
          if (!Array.isArray(wins)) continue;
          const bUpper = String(bkCode).toUpperCase();
          const baseBook = bookMap.get(bUpper);
          if (!baseBook) continue;
          let runOff = baseBook.offset;
          const perBookWins = [];
          for (let i = 0; i < wins.length; i += 1) {
            const w = wins[i];
            const cFirst = Number(w[0]) || 1, cLast = Number(w[1]) || cFirst, cLen = Number(w[2]) || 0;
            const absOff = w.length >= 4 ? Number(w[3]) : runOff, wfidx = w.length >= 5 ? Number(w[4]) : -1;
            if (!Number.isInteger(wfidx) || wfidx < 0) return { ed25519Invalid: true };
            dirLines.push(`W:${bkCode}:${w[0]}:${w[1]}:${wfidx}`);
            perBookWins.push({ winIdx: i, cFirst, cLast, offset: absOff, byteLen: cLen, decLen: 0, frameIdx: wfidx });
            runOff = absOff + cLen;
          }
          windowMap.set(bUpper, perBookWins);
        }
      }
      const dirSuffixBytes = new TextEncoder().encode(`\n${dirLines.join("\n")}\n`);
      const dirBuf = new Uint8Array(rawFrameHashes.byteLength + dirSuffixBytes.byteLength);
      dirBuf.set(rawFrameHashes, 0);
      dirBuf.set(dirSuffixBytes, rawFrameHashes.byteLength);
      if ((await computeSha256HexWebCrypto(dirBuf)) !== frameDirHex) return { ed25519Invalid: true };
      let dictDoc = null;
      if (Array.isArray(hdr.dict_frame) && hdr.dict_frame.length >= 4) {
        const dOff = Number(hdr.dict_frame[0]) || 0, dLen = Number(hdr.dict_frame[1]) || 0, dDec = Number(hdr.dict_frame[2]) || 0;
        const expectedDictSha = sliceFrameSha256HexJs(rawFrameHashes, dictIdx);
        if (dLen > 0 && expectedDictSha) {
          const dSlice = dOff + dLen <= headProbe.byteLength ? headProbe.subarray(dOff, dOff + dLen) : await readEkpackSlice(relMatrix, dOff, dOff + dLen - 1);
          if (!dSlice || dSlice.byteLength !== dLen || (await computeSha256HexWebCrypto(dSlice)) !== expectedDictSha) return { ed25519Invalid: true };
          if (playerWasm) dictDoc = JSON.parse(new TextDecoder("utf-8").decode(decodeZstdFrameInPlayerWasm(playerWasm, dSlice, dDec)));
        } else if (dLen > 0) return { ed25519Invalid: true };
      }
      return { preamble, hdr, bookMap, windowMap, dictDoc, rawFrameHashes };
    });

    if (!hdrInfo) return { status: STATUS.UNAVAILABLE, reason: "missing" };
    if (hdrInfo.ed25519Invalid) return { status: STATUS.UNAVAILABLE, reason: "MATRIX_EKPACK_ED25519_INVALID" };
    const bKey = String(book).toUpperCase(), chNum = Number(chapter);
    const matchedWin = hdrInfo.windowMap?.get(bKey)?.find((w) => chNum >= w.cFirst && chNum <= w.cLast) || null;
    const bEntry = matchedWin || hdrInfo.bookMap.get(bKey);
    if (!bEntry || bEntry.byteLen <= 0) return { status: STATUS.UNAVAILABLE, reason: "chapter_missing_in_matrix_ekpack" };
    const expectedFrameSha = sliceFrameSha256HexJs(hdrInfo.rawFrameHashes, bEntry.frameIdx);
    if (!expectedFrameSha) return { status: STATUS.UNAVAILABLE, reason: "MATRIX_FRAME_SHA256_MISSING" };
    const playerWasm = await ensurePlayerWasmLoaded();
    if (!playerWasm) return { status: STATUS.UNAVAILABLE, reason: "player_wasm_unavailable" };
    const parsedBook = await ekpackHeaderCache.get(matchedWin ? `matrix_v4_off:${bEntry.offset}:${bEntry.byteLen}` : `matrix_v3_book:${bKey}`, async () => {
      const slice = await readEkpackSlice(relMatrix, bEntry.offset, bEntry.offset + bEntry.byteLen - 1);
      if (!slice || slice.byteLength !== bEntry.byteLen || slice.byteLength < 8 || new DataView(slice.buffer, slice.byteOffset, 4).getUint32(0, true) >>> 0 !== 0xfd2fb528) return null;
      if ((await computeSha256HexWebCrypto(slice)) !== expectedFrameSha) return { shaMismatch: true };
      return JSON.parse(new TextDecoder("utf-8").decode(decodeZstdFrameInPlayerWasm(playerWasm, slice, bEntry.decLen)));
    });
    if (parsedBook?.shaMismatch) return { status: STATUS.UNAVAILABLE, reason: "MATRIX_FRAME_SHA256_MISMATCH" };
    if (!Array.isArray(parsedBook) || !Array.isArray(parsedBook[1])) return { status: STATUS.UNAVAILABLE, reason: "matrix_range_incomplete" };
    const doc = reconstructMatrixChapterFromDictPool(parsedBook, chapter, hdrInfo.hdr, hdrInfo.dictDoc, bKey);
    if (!doc) return { status: STATUS.UNAVAILABLE, reason: "chapter_missing_in_matrix_ekpack" };
    if (doc.book !== book || Number(doc.chapter) !== chapter || !Array.isArray(doc.rows)) return { status: STATUS.UNAVAILABLE, reason: "invalid_matrix_payload" };
    return { status: STATUS.READY, ...doc };
  }

  return { readEkpackSlice, resolvePackCandidatePaths, resolvePackHeaderInfo, loadBookFromEkpackRange, loadVerseFromEkpackO1, getPackBooks, loadChapterMatrixFromEkpackRange };
}
