// ============================================================================
// web/mostrador/tanda_font_loader.js — Cargador Tipográfico + FSM Harel
// Extraído de `tanda_print_worker.js` along Clean Seam LCOM4 (`D-H17-16` / `SLICE-H17A-10`).
// ============================================================================

import { sha256HexBytes } from "./offline_font_bundle.js";
import { detectScriptUax24Js } from "./uax24_script_core.js";
import {
  decodeRfc8878RawZstdFrameJs,
  loadFontBytesFromVault,
  storeFontBytesInVault,
} from "./offline_mesh.js";

export const FONT_HAREL_STATES = Object.freeze({
  IDLE: "IDLE",
  TIER0_CORE_CHECK: "TIER0_CORE_CHECK",
  PROBING_VAULT: "PROBING_VAULT",
  FETCHING_SAME_ORIGIN_ZST: "FETCHING_SAME_ORIGIN_ZST",
  READY_OPENTYPE: "READY_OPENTYPE",
  HARFBUZZ_READY: "HARFBUZZ_READY",
  OFFLINE_CSS_FALLBACK: "OFFLINE_CSS_FALLBACK",
});

export function createFontLoadingHarelFsm() {
  let state = FONT_HAREL_STATES.IDLE;
  const history = [state];
  return {
    get state() {
      return state;
    },
    get history() {
      return history.slice();
    },
    transition(nextState) {
      if (FONT_HAREL_STATES[nextState]) {
        state = FONT_HAREL_STATES[nextState];
        history.push(state);
      }
      return state;
    },
  };
}

export const FONT_FILE_BY_SCRIPT = {
  Arab: "NotoSansArabic-Regular.ttf",
  Aran: "NotoNastaliqUrdu-Regular.ttf",
  Syrc: "NotoSansSyriac-Regular.ttf",
  Hebr: "NotoSansHebrew-Regular.ttf",
  Grek: "Cardo-Regular.ttf",
  Cyrl: "CharisSIL-Regular.ttf",
  Deva: "NotoSansDevanagari-Regular.ttf",
  Beng: "NotoSansBengali-Regular.ttf",
  Guru: "NotoSansGurmukhi-Regular.ttf",
  Gujr: "NotoSansGujarati-Regular.ttf",
  Orya: "NotoSansOriya-Regular.ttf",
  Taml: "NotoSansTamil-Regular.ttf",
  Telu: "NotoSansTelugu-Regular.ttf",
  Knda: "NotoSansKannada-Regular.ttf",
  Mlym: "NotoSansMalayalam-Regular.ttf",
  Sinh: "NotoSansSinhala-Regular.ttf",
  Thaa: "NotoSansThaana-Regular.ttf",
  Tibt: "NotoSerifTibetan-Regular.ttf",
  Hans: "NotoSansSC-Regular.ttf",
  Hant: "NotoSansTC-Regular.ttf",
  Jpan: "NotoSansJP-Regular.ttf",
  Hang: "NotoSansKR-Regular.ttf",
  Kore: "NotoSansKR-Regular.ttf",
  Thai: "NotoSansThai-Regular.ttf",
  Laoo: "NotoSansLao-Regular.ttf",
  Khmr: "NotoSansKhmer-Regular.ttf",
  Mymr: "NotoSansMyanmar-Regular.ttf",
  Ethi: "NotoSansEthiopic-Regular.ttf",
  Tfng: "NotoSansTifinagh-Regular.ttf",
  Geor: "NotoSerifGeorgian-Regular.ttf",
  Armn: "NotoSerifArmenian-Regular.ttf",
  Latn: "CharisSIL-Regular.ttf",
};

let cachedWorkerWasmExports = null;
let cachedPlayerWasmExports = null;
const cachedFontBytes = new Map();
let cachedFontManifestPromise = null;

export function resetFontLoaderCachesForTest() {
  cachedWorkerWasmExports = null;
  cachedPlayerWasmExports = null;
  cachedFontBytes.clear();
  cachedFontManifestPromise = null;
}

export async function ensureFontManifestLoaded() {
  if (typeof fetch !== "function") return { map: {}, scriptFonts: null };
  if (!cachedFontManifestPromise) {
    cachedFontManifestPromise = (async () => {
      for (const rel of ["../data/fonts_zst_manifest.json", "../../data/fonts_zst_manifest.json"]) {
        try {
          const r = await fetch(new URL(rel, import.meta.url));
          if (r && r.ok) {
            const doc = await r.json();
            const map = {};
            for (const f of doc?.fonts || []) if (f?.file) map[f.file] = f;
            const scriptFonts = doc?.script_fonts && typeof doc.script_fonts === "object" ? doc.script_fonts : null;
            if (scriptFonts) Object.assign(FONT_FILE_BY_SCRIPT, scriptFonts);
            return { map, scriptFonts };
          }
        } catch { }
      }
      return { map: {}, scriptFonts: null };
    })();
  }
  return cachedFontManifestPromise;
}

export async function resolveFontManifestEntry(fontFile, overrideMap = null) {
  if (overrideMap && typeof overrideMap === "object" && overrideMap[fontFile]) return overrideMap[fontFile];
  const { map } = await ensureFontManifestLoaded();
  return map?.[fontFile] || null;
}

export function resolveScriptIso15924ForLang(lang = "es", explicitScript = "", sampleText = "") {
  const raw = String(lang || "es").trim().toLowerCase().replace(/_/g, "-");
  if (raw.includes("hant") || raw === "zh-tw" || raw === "zh-hk" || raw === "zh-mo") return "Hant";
  if (raw.includes("hans") || raw === "zh-cn" || raw === "zh-sg") return "Hans";
  const cleanScript = String(explicitScript || "").trim();
  if (cleanScript && FONT_FILE_BY_SCRIPT[cleanScript]) return cleanScript;
  if (sampleText && String(sampleText).trim().length > 0) {
    const detected = detectScriptUax24Js(sampleText);
    if (detected !== "Latn") return detected;
  }
  for (const subtag of raw.split("-")) {
    if (subtag.length === 4) {
      const titleCase = subtag[0].toUpperCase() + subtag.slice(1);
      if (FONT_FILE_BY_SCRIPT[titleCase]) return titleCase;
    }
  }
  if (raw === "grc" || raw.startsWith("grc-")) return "Grek";
  if (raw && typeof Intl !== "undefined" && typeof Intl.Locale === "function") {
    try {
      const cldr = new Intl.Locale(raw).maximize().script;
      if (cldr && FONT_FILE_BY_SCRIPT[cldr]) return cldr;
    } catch { }
  }
  return sampleText && String(sampleText).trim().length > 0 ? detectScriptUax24Js(sampleText) : "Latn";
}

export function resolveFontFileForLangOrScript(lang = "es", script = "") {
  const iso15924 = resolveScriptIso15924ForLang(lang, script);
  return FONT_FILE_BY_SCRIPT[iso15924] || "CharisSIL-Regular.ttf";
}

export async function ensureWorkerWasmExports(wasmUrlOverride = "", wasmBytesOverride = null) {
  if (wasmBytesOverride instanceof Uint8Array && wasmBytesOverride.byteLength > 8) {
    const instantiated = await WebAssembly.instantiate(wasmBytesOverride, {});
    cachedWorkerWasmExports = instantiated.instance.exports;
    return cachedWorkerWasmExports;
  }
  if (cachedWorkerWasmExports) return cachedWorkerWasmExports;
  if (typeof fetch === "function" && typeof WebAssembly === "object") {
    const targetUrl = wasmUrlOverride || new URL("./ekovoz_typeset_worker.wasm", import.meta.url);
    try {
      const res = await fetch(targetUrl);
      if (res && res.ok) {
        const bytes = await res.arrayBuffer();
        const instantiated = await WebAssembly.instantiate(bytes, {});
        cachedWorkerWasmExports = instantiated.instance.exports;
        return cachedWorkerWasmExports;
      }
    } catch {
      return null;
    }
  }
  return null;
}

async function ensurePlayerZstdWasmLoaded() {
  if (cachedPlayerWasmExports) return { exports: cachedPlayerWasmExports };
  if (typeof fetch === "function" && typeof WebAssembly === "object") {
    try {
      const res = await fetch(new URL("../wasm/ekovoz_player_wasm.wasm", import.meta.url));
      if (res && res.ok) {
        const bytes = await res.arrayBuffer();
        const instantiated = await WebAssembly.instantiate(bytes, {});
        const exports = instantiated.instance.exports;
        if (typeof exports.ekovoz_wasm_abi_version === "function" && exports.ekovoz_wasm_abi_version() < 25) {
          return null;
        }
        cachedPlayerWasmExports = exports;
        return { exports: cachedPlayerWasmExports };
      }
    } catch {
      return null;
    }
  }
  return null;
}

export function resolveTier0AssetFontFilename(fontFile) {
  if (fontFile === "CharisSIL-Regular.ttf") return "CharisSIL-Regular.ttf";
  if (fontFile === "CharisSIL-Bold-Subset.ttf") return "CharisSIL-Bold-Subset.ttf";
  if (
    fontFile === "Cardo-Regular.ttf" ||
    fontFile === "Cardo-Hebrew-Biblical.ttf" ||
    fontFile === "NotoSansHebrew-Regular.ttf"
  ) {
    return "Cardo-Hebrew-Biblical.ttf";
  }
  if (fontFile === "EBGaramond-Regular.ttf" || fontFile === "EBGaramond-Greek-Biblical.ttf") {
    return "EBGaramond-Greek-Biblical.ttf";
  }
  return null;
}

function tier0OfflineCandidateForFont(fontFile) {
  const assetName = resolveTier0AssetFontFilename(fontFile);
  return assetName ? new URL(`../assets/fonts/${assetName}`, import.meta.url) : null;
}

export function extractGlyphContoursWithWorkerWasm(
  fontBytes,
  codepoint,
  wasmBytesOverride = null,
) {
  if (!(fontBytes instanceof Uint8Array) || fontBytes.byteLength < 64) return null;
  if (!cachedWorkerWasmExports && wasmBytesOverride instanceof Uint8Array && wasmBytesOverride.byteLength > 8) {
    const mod = new WebAssembly.Module(wasmBytesOverride);
    cachedWorkerWasmExports = new WebAssembly.Instance(mod, {}).exports;
  }
  const wasmExports = cachedWorkerWasmExports;
  if (
    !wasmExports ||
    !wasmExports.memory ||
    typeof wasmExports.wasm_alloc !== "function" ||
    typeof wasmExports.wasm_free !== "function" ||
    typeof wasmExports.wasm_extract_glyph_contours_f32 !== "function"
  ) {
    return null;
  }
  const fLen = fontBytes.byteLength;
  const outCap = 32768;
  const fPtr = wasmExports.wasm_alloc(fLen) >>> 0;
  const outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
  if (!fPtr || !outPtr || outPtr < 4096) {
    if (fPtr) wasmExports.wasm_free(fPtr, fLen);
    if (outPtr) wasmExports.wasm_free(outPtr, outCap);
    return null;
  }
  try {
    new Uint8Array(wasmExports.memory.buffer, fPtr, fLen).set(fontBytes);
    const written = wasmExports.wasm_extract_glyph_contours_f32(
      fPtr,
      fLen,
      Number(codepoint) >>> 0,
      outPtr,
      outCap,
    );
    if (written < 32) return null;
    const raw = new Uint8Array(written);
    raw.set(new Uint8Array(wasmExports.memory.buffer, outPtr, written));
    return raw;
  } finally {
    wasmExports.wasm_free(fPtr, fLen);
    wasmExports.wasm_free(outPtr, outCap);
  }
}

export function getOrInitWorkerWasmExportsSync(wasmBytes = null) {
  if (!cachedWorkerWasmExports && wasmBytes instanceof Uint8Array && wasmBytes.byteLength > 8) {
    const mod = new WebAssembly.Module(wasmBytes);
    cachedWorkerWasmExports = new WebAssembly.Instance(mod, {}).exports;
  }
  return cachedWorkerWasmExports;
}

export function getCachedFontBytes(fontFile) {
  return cachedFontBytes.get(fontFile) || null;
}

export function hasCachedFontBytes(fontFile) {
  return cachedFontBytes.has(fontFile);
}

export function cacheLoadedFontInRam(fontFile, rawTtfBytes) {
  if (cachedFontBytes.size >= 4 && !cachedFontBytes.has(fontFile)) {
    cachedFontBytes.delete(cachedFontBytes.keys().next().value);
  }
  cachedFontBytes.set(fontFile, rawTtfBytes);
  return rawTtfBytes;
}

export async function ensureFontBytesLoaded(
  fontFile,
  fontUrlOverride = "",
  fontBytesOverride = null,
  fsm = null,
  manifestEntry = null,
) {
  const expectedRawSha = String(manifestEntry?.rawSha256 || "").trim().toLowerCase();
  const expectedZstSha = String(manifestEntry?.zstSha256 || "").trim().toLowerCase();
  if (fontBytesOverride instanceof Uint8Array && fontBytesOverride.byteLength > 0) {
    if (expectedRawSha && (await sha256HexBytes(fontBytesOverride)) !== expectedRawSha) {
      throw new Error(`SHA-256 mismatch for font '${fontFile}'`);
    }
    if (fontBytesOverride.byteLength > 64) {
      fsm?.transition("READY_OPENTYPE");
      return cacheLoadedFontInRam(fontFile, fontBytesOverride);
    }
  }
  if (cachedFontBytes.has(fontFile)) {
    const cached = cachedFontBytes.get(fontFile);
    if (!expectedRawSha || (await sha256HexBytes(cached)) === expectedRawSha) {
      fsm?.transition("READY_OPENTYPE");
      return cached;
    }
    cachedFontBytes.delete(fontFile);
  }

  fsm?.transition("PROBING_VAULT");
  try {
    const vaulted = await loadFontBytesFromVault(fontFile, { expectedRawSha256: expectedRawSha });
    if (vaulted instanceof Uint8Array && vaulted.byteLength > 64) {
      fsm?.transition("READY_OPENTYPE");
      return cacheLoadedFontInRam(fontFile, vaulted);
    }
  } catch {
    // Vault unavailable in headless/mock environment
  }

  if (typeof fetch === "function") {
    fsm?.transition("FETCHING_SAME_ORIGIN_ZST");
    const tier0Name = resolveTier0AssetFontFilename(fontFile);
    const tier0 = tier0OfflineCandidateForFont(fontFile);
    const sameOriginZstUrl = new URL(`../packs/fonts/${fontFile}.zst`, import.meta.url);
    const rootPacksZstUrl = new URL(`../../packs/fonts/${fontFile}.zst`, import.meta.url);
    const localAssetsRawUrl = new URL(`../../assets/fonts/${fontFile}`, import.meta.url);
    const isExactTier0 = tier0 && tier0Name === fontFile;
    const candidates = fontUrlOverride
      ? [{ url: fontUrlOverride, isZst: String(fontUrlOverride).endsWith(".zst") }]
      : [
        isExactTier0 ? { url: tier0, isZst: false } : null,
        { url: sameOriginZstUrl, isZst: true },
        { url: rootPacksZstUrl, isZst: true },
        tier0 && !isExactTier0 ? { url: tier0, isZst: false, substitute: true } : null,
        { url: localAssetsRawUrl, isZst: false },
      ].filter(Boolean);

    for (const cand of candidates) {
      try {
        const res = await fetch(cand.url);
        if (res && res.ok) {
          let bytes = new Uint8Array(await res.arrayBuffer());
          const hasZstdMagic =
            bytes.byteLength >= 4 &&
            bytes[0] === 0x28 &&
            bytes[1] === 0xb5 &&
            bytes[2] === 0x2f &&
            bytes[3] === 0xfd;
          if ((cand.isZst || hasZstdMagic) && hasZstdMagic) {
            if (expectedZstSha && (await sha256HexBytes(bytes)) !== expectedZstSha) {
              continue;
            }
            const playerWasm = await ensurePlayerZstdWasmLoaded();
            bytes = decodeRfc8878RawZstdFrameJs(bytes, playerWasm);
          }
          if (bytes instanceof Uint8Array && bytes.byteLength > 64) {
            const actualRawSha = await sha256HexBytes(bytes);
            if (!cand.substitute && expectedRawSha && actualRawSha !== expectedRawSha) {
              continue;
            }
            const persistedSha = cand.substitute ? actualRawSha : (expectedRawSha || actualRawSha);
            storeFontBytesInVault(fontFile, bytes, {
              fontFile,
              rawSha256: persistedSha,
            }).catch(() => undefined);
            fsm?.transition("READY_OPENTYPE");
            return cacheLoadedFontInRam(fontFile, bytes);
          }
        }
      } catch {
        // Try next Same-Origin candidate
      }
    }
  }
  fsm?.transition("OFFLINE_CSS_FALLBACK");
  return null;
}
