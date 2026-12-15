import { serializeMostradorRouteQuery, resolveSurfacePlane } from "./boot.js";
import { escapeHtml, svgIcon, canonicalOrdinalOf } from "./bridge_and_chapter.js";
import { SOVEREIGN_ED25519_PUBLIC_KEY_HEX, verifyEd25519ManifestSignature, verifyEd25519ManifestSignatureWebCrypto } from "./data_layer_wasm_codecs.js";
import { resolveSafeDownloadFilename } from "./dosis_editions_catalog.js";
import { resolveCanonicalBlockCode } from "./dosis_profiles_and_fonts.js";
import {
  bytesToHexLower,
  computeSha256HexWebCrypto,
  sha256BytesSyncPureJs,
  buildEkpackSigningMessageV2,
  parseEkpackPreamble32Js,
  decodeRfc8878RawZstdFrameJs,
} from "./ekpack_binary_codec.js";
import { applyStaticChromeTranslations } from "./i18n.js";
import {
  CANONICAL_ECO_PACKS_MANIFEST,
  STORED_ECO_PACKS,
  verifyAndStoreEcoPack,
  storeFontBytesInVault,
  hydrateEcoPacksManifest,
  listPacksFromIndexedDbAsync,
  renderOfflineMeshEcoCardHtml,
  sliceVaultEkpackRange,
} from "./offline_mesh.js";
import { ROSETTA_66_BOOKS } from "./orthography_wfst.js";
import { resolveActiveWorkDrawerContext, resolveWorkDrawerAdapter } from "./state_store.js";
import {
  hydrateVaultStorageManagerPanel,
  renderPortabilityResearchCardHtml,
  bindOfflineVaultAndSneakernetControls,
  mountOfflineFontVaultSubpanel,
} from "./vault_and_offline_library.js";

// --- [authenticity_sheet.js] ---
// ============================================================================
// web/mostrador/authenticity_sheet.js — Modal L1 1-paso de Autenticidad y Licencia
// CC0 1.0 + recibo Ed25519 verificado sobre Frame 0 `.ekpack` (`SLICE-HIG17B-10`).
// Re-exporta `bindSupportContactDialog` hacia `stage_dom_bindings.js`; el laboratorio
// Berne 15.3 / `llms*.txt` / `downloads_manifest.json` vive en `web/datos/authenticity_lab.js`.
// ============================================================================

function verifyManifestAndMerkleAudit({
  manifest = null,
  merkleRootHex = "",
  lang = "es",
  book = "GEN",
  chapter = 1,
} = {}) {
  const entries = Array.isArray(manifest) ? manifest : (manifest && manifest.entries) || [];
  const cleanLang = String(lang || "es").toLowerCase();
  const langEntries = entries.filter((e) => e && e.lang === cleanLang);
  const pool = langEntries.length > 0 ? langEntries : entries;
  const validShaEntries = pool.filter(
    (e) => e && typeof e.sha256 === "string" && /^[0-9a-f]{64}$/i.test(e.sha256),
  );
  const cleanMerkle = String(merkleRootHex || "").trim().toLowerCase();
  const merkleValid = /^[0-9a-f]{64}$/.test(cleanMerkle);
  const sampleSha256 =
    validShaEntries[0]?.sha256 ||
    (merkleValid ? cleanMerkle : "");

  return {
    verified: validShaEntries.length > 0 || merkleValid,
    lang: cleanLang,
    ref: `${String(book || "GEN").toUpperCase()}.${Number(chapter) || 1}`,
    artifactsChecked: pool.length,
    validShaCount: validShaEntries.length,
    merkleRootHex: merkleValid ? cleanMerkle : "",
    sampleSha256,
    algorithm: "SHA-256 + Ed25519 Frame 0",
  };
}

export function resolveSignedPackReceipt(langCode = "es", state = null, dataLayer = null) {
  const clean = String(langCode || "es").toLowerCase();
  const base = clean.split("-")[0];
  const statePacks = Array.isArray(state?.packManifest)
    ? state.packManifest
    : Array.isArray(state?.packManifest?.packs)
      ? state.packManifest.packs
      : [];
  const layerManifest = dataLayer?.getHydratedPackManifest?.();
  const layerPacks = Array.isArray(layerManifest)
    ? layerManifest
    : Array.isArray(layerManifest?.packs)
      ? layerManifest.packs
      : [];
  const manifestProvided =
    Boolean(state?.packManifestLoaded) ||
    statePacks.length > 0 ||
    layerPacks.length > 0;
  const stateExplicit =
    statePacks.find((p) => String(p?.lang || "").toLowerCase() === clean) ||
    statePacks.find((p) => String(p?.lang || "").toLowerCase() === base);
  if (stateExplicit) {
    return { ...stateExplicit, _manifestProvided: manifestProvided };
  }
  const sources = [...statePacks, ...layerPacks, ...CANONICAL_ECO_PACKS_MANIFEST];
  const hasSig = (p) =>
    p &&
    String(p.ed25519SignatureHex || "").trim().length > 0 &&
    String(p.signingMessage || "").trim().length > 0;
  const exactSigned = sources.find((p) => String(p?.lang || "").toLowerCase() === clean && hasSig(p));
  if (exactSigned) return { ...exactSigned, _manifestProvided: manifestProvided };
  const baseSigned = sources.find((p) => String(p?.lang || "").toLowerCase() === base && hasSig(p));
  if (baseSigned) return { ...baseSigned, _manifestProvided: manifestProvided };
  const stored = STORED_ECO_PACKS.get(clean) || STORED_ECO_PACKS.get(base) || null;
  if (stored?.hdr) {
    const signingMessage =
      stored.hdr.ev3_signing_message || buildEkpackSigningMessageV2(stored.hdr);
    return {
      ...stored,
      lang: clean,
      signingMessage,
      ed25519SignatureHex: String(stored.hdr.ed25519_signature_hex || stored.signatureHex || ""),
      ed25519PublicKeyHex: String(stored.hdr.ed25519_public_key_hex || SOVEREIGN_ED25519_PUBLIC_KEY_HEX),
      _manifestProvided: manifestProvided,
    };
  }
  const fallback =
    sources.find((p) => String(p?.lang || "").toLowerCase() === clean) ||
    sources.find((p) => String(p?.lang || "").toLowerCase() === base) ||
    CANONICAL_ECO_PACKS_MANIFEST[0];
  return {
    ...(fallback || { lang: clean }),
    _manifestProvided: manifestProvided,
  };
}

/**
 * Renderiza el resumen L1 en 1 paso: Licencia CC0 + recibo Ed25519 sobre Frame 0 `.ekpack`
 * y enlace limpio hacia `/datos/#autenticidad` (cero `llms*.txt`, cero Berne 15.3 en `/`).
 */
export function renderAuthenticityAndLicenseSheetHtml({
  activeWork = "biblia",
  activeLang = "es",
  editorialProvenance = null,
  uiLocale = "es",
  userVerified = false,
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const prov = editorialProvenance && typeof editorialProvenance === "object" ? editorialProvenance : {};
  const scheme = String(prov.signature_scheme || prov.archiveScheme || "Ed25519 Frame 0 + SHA-256");
  const license = String(prov.license || prov.license_primary || "CC0 1.0");
  const isVerified = Boolean(userVerified);
  const statusState = isVerified ? "verified" : "ready";
  const pendingText = isVerified
    ? (isEn ? "Public domain verified locally" : "Edición libre verificada localmente")
    : (isEn ? "Public domain · Unverified locally" : "Dominio público · Sin verificar localmente");
  const datosAuthHref = `datos/?work=${encodeURIComponent(activeWork)}&lang=${encodeURIComponent(activeLang)}#autenticidad`;
  return (
    `<div id="authenticityLicenseIsolationNotice" class="ek-mt-xs ek-stack-xs ek-text-secondary" data-authenticity-unified="true" data-authenticity-isolated="true" data-authenticity-state="${statusState}" data-primary-cta="btnVerifyEd25519Signature" data-work="${escapeHtml(activeWork)}" data-lang="${escapeHtml(activeLang)}">` +
    `<span>${svgIcon("shield", { size: 14 })} ${escapeHtml(pendingText)} · <strong>${escapeHtml(license)}</strong></span>` +
    `<a id="linkOpenAuthenticityInDatos" class="ek-btn-link" href="${escapeHtml(datosAuthHref)}" data-i18n="about.guides.open_datos">${isEn ? "Open full audit &amp; guides in Data →" : "Auditoría completa y guías abiertas en Datos →"}</a>` +
    `</div>`
  );
}

/**
 * Marca la frontera estructural entre tarjetas de compartir (`slot 0`) y hoja L1 (`slot 1`).
 */
export function bindAuthenticitySheetIsolation({ targetDoc = null, getEl = null } = {}) {
  if (!targetDoc && typeof getEl !== "function") return false;
  const resolve = typeof getEl === "function"
    ? (id) => getEl(id, targetDoc)
    : (id) => (typeof targetDoc?.getElementById === "function" ? targetDoc.getElementById(id) : null);

  const authCard = resolve("shareAuthenticityUnifiedCard");
  const ogPanel = resolve("shareOpenGraphCardPanel");
  if (authCard && typeof authCard.setAttribute === "function") {
    authCard.setAttribute("data-authenticity-isolated", "true");
    authCard.setAttribute("data-slot-order", "1");
  }
  if (ogPanel && typeof ogPanel.setAttribute === "function") {
    ogPanel.setAttribute("data-social-card-isolated", "true");
    ogPanel.setAttribute("data-slot-order", "0");
  }
  return Boolean(authCard || ogPanel);
}

function hydrateEditorialIntegritySubpanel({
  state,
  dataLayer,
  targetDoc,
  getEl,
  activeLang,
} = {}) {
  const auditStatusPanel = getEl("editorialAuditStatusPanel", targetDoc);
  const renderAuditStatusIntoPanel = () => {
    if (!auditStatusPanel) return;
    if (
      state.userVerifiedEdition &&
      state.lastEditorialAuditReceipt?.lang === activeLang &&
      state.lastEditorialAuditReceipt?.html
    ) {
      auditStatusPanel.setAttribute("data-audit-action", "verify-signature");
      auditStatusPanel.setAttribute("data-verified", String(Boolean(state.lastEditorialAuditReceipt.verified)));
      auditStatusPanel.setAttribute("data-ed25519-verified", String(Boolean(state.lastEditorialAuditReceipt.ed25519Ok)));
      auditStatusPanel.innerHTML = state.lastEditorialAuditReceipt.html;
      auditStatusPanel.removeAttribute?.("hidden");
      return;
    }
    const signedPack = resolveSignedPackReceipt(activeLang, state, dataLayer);
    const hasHydratedSig =
      String(signedPack?.ed25519SignatureHex || "").trim().length > 0 &&
      String(signedPack?.signingMessage || "").trim().length > 0;
    const cachedHdr =
      state.packHeaderInfoByLang?.[activeLang] ||
      state.packHeaderInfoByLang?.[String(activeLang).split("-")[0]] ||
      null;
    const hasVerifiedFrame0 =
      !hasHydratedSig &&
      Boolean(cachedHdr?.hdr && cachedHdr?.ev3?.signatureHex && cachedHdr?.ev3?.signingMessage && !cachedHdr?.ed25519Invalid) &&
      verifyEd25519ManifestSignature(
        cachedHdr.ev3.signingMessage,
        cachedHdr.ev3.signatureHex,
        cachedHdr.ev3.publicKeyHex || SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
        dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") || null,
      ) === true;
    const ed25519GateValue = hasHydratedSig
      ? verifyEd25519ManifestSignature(
        signedPack.signingMessage,
        signedPack.ed25519SignatureHex,
        signedPack.ed25519PublicKeyHex || SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
        dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") || null,
      ) === true
      : hasVerifiedFrame0;
    if (
      !hasHydratedSig &&
      !cachedHdr &&
      dataLayer &&
      typeof dataLayer.resolvePackHeaderInfo === "function"
    ) {
      state._ed25519HeaderProbedLangs = state._ed25519HeaderProbedLangs || {};
      if (!state._ed25519HeaderProbedLangs[activeLang]) {
        state._ed25519HeaderProbedLangs[activeLang] = true;
        Promise.resolve(dataLayer.resolvePackHeaderInfo(activeLang))
          .then((hdrInfo) => {
            if (!hdrInfo) return;
            state.packHeaderInfoByLang = state.packHeaderInfoByLang || {};
            state.packHeaderInfoByLang[activeLang] = hdrInfo;
            renderAuditStatusIntoPanel();
          })
          .catch(() => { });
      }
    }
    const isEn = !String(state.uiLocale || "es").trim().toLowerCase().startsWith("es");
    auditStatusPanel.setAttribute("data-audit-action", "ready");
    auditStatusPanel.setAttribute("data-verified", String(Boolean(ed25519GateValue)));
    auditStatusPanel.setAttribute("data-ed25519-verified", String(Boolean(ed25519GateValue)));
    auditStatusPanel.setAttribute("data-ed25519-frame0", String(Boolean(ed25519GateValue)));
    auditStatusPanel.innerHTML = ed25519GateValue
      ? `<div class="audit-receipt ek-meta" data-action="ready" data-ed25519-frame0="true">` +
        `${svgIcon("shield", { size: 14 })} ${isEn
          ? `Public domain CC0 1.0 · Edition ${escapeHtml(String(activeLang).toUpperCase())} verified locally on this device.`
          : `Dominio público CC0 1.0 · Edición ${escapeHtml(String(activeLang).toUpperCase())} verificada localmente en tu dispositivo.`}</div>`
      : `<div class="audit-receipt ek-meta" data-action="ready" data-ed25519-frame0="false" data-ed25519-rejected="true">` +
        `⛔ ${isEn ? `Local verification failed · ${escapeHtml(String(activeLang).toUpperCase())}` : `Verificación local fallida · ${escapeHtml(String(activeLang).toUpperCase())}`}</div>`;
  };
  renderAuditStatusIntoPanel();

  state._ed25519AutoVerifiedLangs = state._ed25519AutoVerifiedLangs || {};
  if (!state._ed25519AutoVerifiedLangs[activeLang] && !state.userVerifiedEdition && auditStatusPanel && typeof dataLayer?.loadManifest === "function") {
    state._ed25519AutoVerifiedLangs[activeLang] = true;
    void verifyPackSignatureInteractive({
      state,
      dataLayer,
      targetDoc,
      getEl,
      statusPanel: auditStatusPanel,
      packLang: activeLang,
      resolvePackBytesForVault: async () => null,
    }).catch(() => { });
  }
}

async function verifyPackSignatureInteractive({
  state,
  dataLayer,
  targetDoc,
  getEl,
  statusPanel,
  packLang,
  resolvePackBytesForVault,
} = {}) {
  state.userVerifiedEdition = true;
  const manifest = await dataLayer.loadManifest();
  const merkleObj = typeof dataLayer.loadMerkleRoot === "function" ? await dataLayer.loadMerkleRoot() : null;
  const receipt = verifyManifestAndMerkleAudit({
    manifest,
    merkleRootHex: merkleObj?.merkleRootHex || "",
    lang: state.lang,
    book: state.book,
    chapter: state.chapter,
  });
  const signedPack = resolveSignedPackReceipt(state.lang, state, dataLayer);
  const wasmMod = dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") || null;
  const hasExplicitManifestSig =
    String(signedPack?.ed25519SignatureHex || "").trim().length > 0 &&
    String(signedPack?.signingMessage || "").trim().length > 0;
  let ed25519Ok = false;
  if (hasExplicitManifestSig) {
    ed25519Ok = await verifyEd25519ManifestSignatureWebCrypto(
      signedPack.signingMessage,
      signedPack.ed25519SignatureHex,
      signedPack.ed25519PublicKeyHex || SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
      wasmMod,
    );
  } else if (typeof dataLayer?.resolvePackHeaderInfo === "function") {
    const hdrInfo = await dataLayer.resolvePackHeaderInfo(packLang).catch(() => null);
    if (hdrInfo) {
      state.packHeaderInfoByLang = state.packHeaderInfoByLang || {};
      state.packHeaderInfoByLang[packLang] = hdrInfo;
    }
    ed25519Ok = Boolean(
      hdrInfo?.hdr &&
      hdrInfo?.ev3?.signatureHex &&
      hdrInfo?.ev3?.signingMessage &&
      !hdrInfo?.ed25519Invalid,
    ) && (await verifyEd25519ManifestSignatureWebCrypto(
      hdrInfo.ev3.signingMessage,
      hdrInfo.ev3.signatureHex,
      hdrInfo.ev3.publicKeyHex || SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
      wasmMod,
    ));
  }
  if (ed25519Ok && typeof resolvePackBytesForVault === "function") {
    const binaryPack = await resolvePackBytesForVault(packLang, dataLayer);
    if (binaryPack instanceof Uint8Array && parseEkpackPreamble32Js(binaryPack)) {
      await verifyAndStoreEcoPack({
        lang: packLang,
        packBytes: binaryPack,
        expectedCrc32: signedPack.crc32Hex || "",
        expectedSha256: signedPack.ekpackSha256 || signedPack.sha256 || "",
        signatureHex: signedPack.ed25519SignatureHex,
        signingMessage: signedPack.signingMessage,
        publicKeyHex: signedPack.ed25519PublicKeyHex || SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
        wasmPlayerMod: wasmMod,
      }).catch(() => null);
    }
  }
  if (statusPanel) {
    const isFullVerified = Boolean(receipt.verified && ed25519Ok);
    statusPanel.setAttribute("data-audit-action", "verify-signature");
    statusPanel.setAttribute("data-verified", String(isFullVerified));
    statusPanel.setAttribute("data-ed25519-verified", String(ed25519Ok));
    statusPanel.setAttribute("data-ed25519-frame0", String(Boolean(ed25519Ok)));
    const isEn = !String(state.uiLocale || "es").trim().toLowerCase().startsWith("es");
    statusPanel.innerHTML = isFullVerified
      ? `<div class="audit-receipt" data-action="verify-signature" data-verified="true" data-ed25519="true" data-ed25519-frame0="true" data-merkle-root="${escapeHtml(receipt.merkleRootHex)}">` +
        `${svgIcon("check", { size: 14 })} <strong>${isEn ? "Authenticity verified (CC0 1.0)" : "Autenticidad verificada (CC0 1.0)"}:</strong> ` +
        `<span>${isEn ? `Local signature & package integrity verified (${receipt.artifactsChecked} files).` : `Integridad local comprobada en tu dispositivo (${receipt.artifactsChecked} archivos).`}</span>` +
        `</div>`
      : `<div class="audit-receipt" data-action="verify-signature" data-verified="false" data-ed25519="false" data-ed25519-frame0="false" data-ed25519-rejected="true" data-merkle-root="${escapeHtml(receipt.merkleRootHex)}">` +
        `⛔ ${isEn ? "Local signature not verified." : "Firma local no verificada."}` +
        `</div>`;
    state.lastEditorialAuditReceipt = {
      lang: packLang,
      verified: isFullVerified,
      ed25519Ok: Boolean(ed25519Ok),
      html: statusPanel.innerHTML,
    };
    const noticeEl = getEl("authenticityLicenseIsolationNotice", targetDoc);
    noticeEl?.setAttribute?.("data-authenticity-state", isFullVerified ? "verified" : "rejected");
    statusPanel.removeAttribute?.("hidden");
  }
}

// --- [share_card_panel.js] ---
// ============================================================================
// web/mostrador/share_card_panel.js — Subpanel de Tarjeta Social OpenGraph,
// Postal Imprimible A6, Enlace Directo y Banner de Obra (`SLICE-H17A-12`).
// ============================================================================

function renderShareCardAndPostcardSubpanel({
  ensureShareChildHost,
  state,
  targetDoc,
  getEl,
  activeVerseText,
  activeLang,
  hydrateShareAndAuditDrawer,
} = {}) {
  const ogHost = ensureShareChildHost("shareOpenGraphCardPanel", "graphics");
  if (ogHost) {
    const blk = resolveCanonicalBlockCode(state.book || "GEN", state.chapter || 1, state.verse || 1);
    const ogFilename = resolveSafeDownloadFilename(state, {
      kind: "opengraph_png",
      blockNumber: blk.blockNumber || 1,
    });
    mountShareOpenGraphSocialCardPanel({
      ogHost,
      state,
      activeVerseText,
      activeLang,
      targetDoc,
      getEl,
      ogFilename,
      rehydrateDrawer: hydrateShareAndAuditDrawer,
    });
  }
}

// --- [social_and_photocopy_cards.js] ---
// ============================================================================
// web/mostrador/social_and_photocopy_cards.js — Extracted LCOM4=1 Graphics Seam
// Decision D1-R2 / D5-R2: Kanungo+Sauvola 5th-gen Photocopy Oracle + OpenGraph 1200x630 SVG.
// Zero inline style="..." attributes.
// ============================================================================

function escHtml(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function wrapSvgTextLines(rawText, maxCharsPerLine = 40, maxLines = 4) {
  const words = String(rawText || "").trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) return [""];
  const lines = [];
  let current = "";
  let truncated = false;
  for (let i = 0; i < words.length; i += 1) {
    const word = words[i];
    const next = current ? `${current} ${word}` : word;
    if (next.length <= maxCharsPerLine || !current) {
      current = next.length <= maxCharsPerLine ? next : `${next.slice(0, Math.max(1, maxCharsPerLine - 1))}…`;
      continue;
    }
    if (lines.length + 1 >= maxLines) {
      truncated = true;
      break;
    }
    lines.push(current);
    current = word;
  }
  if (current) {
    lines.push(truncated ? `${current.replace(/[\s.,;:!?]+$/g, "")}…` : current);
  }
  return lines.slice(0, maxLines);
}

const RTL_OG_LANGS = new Set(["ar", "fa", "ur", "he"]);

function resolveOpenGraphCardSpec({
  book = "GEN",
  chapter = 1,
  verse = 1,
  text = "En el principio creó Dios los cielos y la tierra.",
  lang = "es",
  uiLocale = "es",
  framingPreset = "balanced",
  bookDisplayName = "",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanLang = String(lang || "es").trim().toLowerCase().split("-")[0];
  const isRtl = RTL_OG_LANGS.has(cleanLang);
  const refLabel = `${String(book || "GEN").toUpperCase()} ${Number(chapter) || 1}:${Number(verse) || 1}`;
  const presetKey = ["balanced", "bold_verse", "high_contrast"].includes(framingPreset) ? framingPreset : "balanced";
  const palette = presetKey === "high_contrast"
    ? { bg: "#000000", card: "#09090b", border: "#ffffff", accent: "#ffffff", ink: "#ffffff", meta: "#e4e4e7", size: 40, wrap: 40 }
    : presetKey === "bold_verse"
      ? { bg: "#12161f", card: "#181e29", border: "#d4a359", accent: "#f3c778", ink: "#ffffff", meta: "#cbd5e1", size: 44, wrap: 36 }
      : { bg: "#12161f", card: "#181e29", border: "#d4a359", accent: "#d4a359", ink: "#f8fafc", meta: "#cbd5e1", size: 38, wrap: 44 };
  const lines = wrapSvgTextLines(
    String(text || "En el principio creó Dios los cielos y la tierra."),
    palette.wrap,
    5,
  );
  const cleanDisplayName = String(bookDisplayName || "").trim();
  const headerText = cleanDisplayName
    ? `${cleanDisplayName} ${Number(chapter) || 1}:${Number(verse) || 1}`
    : `EKOVOZ · ${refLabel} (${String(lang).toUpperCase()})`;
  const footerText = isEn
    ? "Ekovoz · Public Domain CC0 · Offline Multilingual Bible"
    : "Ekovoz · Dominio Público CC0 · Lectura sin internet";
  return { isEn, isRtl, refLabel, presetKey, palette, lines, headerText, footerText };
}

export function buildOpenGraphSocialCardSvg1200x630(opts = {}) {
  const { presetKey, palette, lines, headerText, footerText } = resolveOpenGraphCardSpec(opts);
  const tspans = lines
    .map((line, idx) => `<tspan x="96" dy="${idx === 0 ? 0 : Math.round(palette.size * 1.28)}">${escHtml(line)}</tspan>`)
    .join("");
  const svgMarkup =
    `<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630" data-framing-preset="${presetKey}">` +
    `<rect width="1200" height="630" fill="${palette.bg}"/>` +
    `<rect x="48" y="48" width="1104" height="534" rx="24" fill="${palette.card}" stroke="${palette.border}" stroke-width="3"/>` +
    `<text x="96" y="135" fill="${palette.accent}" font-family="serif" font-size="38" font-weight="bold">${escHtml(headerText)}</text>` +
    `<text x="96" y="215" fill="${palette.ink}" font-family="serif" font-size="${palette.size}">${tspans}</text>` +
    `<text x="96" y="535" fill="${palette.meta}" font-family="sans-serif" font-size="26">${escHtml(footerText)}</text>` +
    `</svg>`;
  return {
    width: 1200,
    height: 630,
    dimensions: "1200x630",
    framingPreset: presetKey,
    svgMarkup,
    svgDataUrl: `data:image/svg+xml;utf8,${encodeURIComponent(svgMarkup)}`,
  };
}

export function renderOpenGraphSocialCardPng1200x630(opts = {}, targetDoc = null) {
  const { isRtl, presetKey, palette, lines, headerText, footerText } = resolveOpenGraphCardSpec(opts);
  const doc = targetDoc || (typeof document !== "undefined" ? document : null);
  const canvas = doc?.createElement?.("canvas");
  if (!canvas || typeof canvas.getContext !== "function") {
    return { width: 1200, height: 630, dimensions: "1200x630", framingPreset: presetKey, mime: "image/png", pngDataUrl: "" };
  }
  canvas.width = 1200;
  canvas.height = 630;
  const ctx = canvas.getContext("2d");
  if (!ctx || typeof canvas.toDataURL !== "function") {
    return { width: 1200, height: 630, dimensions: "1200x630", framingPreset: presetKey, mime: "image/png", pngDataUrl: "" };
  }
  ctx.fillStyle = palette.bg;
  ctx.fillRect(0, 0, 1200, 630);
  const x = 48, y = 48, w = 1104, h = 534, r = 24;
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
  ctx.fillStyle = palette.card;
  ctx.fill();
  ctx.lineWidth = 3;
  ctx.strokeStyle = palette.border;
  ctx.stroke();

  ctx.textBaseline = "alphabetic";
  ctx.fillStyle = palette.accent;
  ctx.font = "bold 38px Georgia, serif";
  ctx.textAlign = "left";
  if ("direction" in ctx) ctx.direction = "ltr";
  ctx.fillText(headerText, 96, 135);

  ctx.fillStyle = palette.ink;
  ctx.font = `${palette.size}px Georgia, serif`;
  if ("direction" in ctx) ctx.direction = isRtl ? "rtl" : "ltr";
  ctx.textAlign = isRtl ? "right" : "left";
  const textX = isRtl ? 1104 : 96;
  const lineStep = Math.round(palette.size * 1.28);
  lines.forEach((line, idx) => {
    ctx.fillText(line, textX, 215 + idx * lineStep);
  });

  if ("direction" in ctx) ctx.direction = "ltr";
  ctx.textAlign = "left";
  ctx.fillStyle = palette.meta;
  ctx.font = "26px system-ui, -apple-system, sans-serif";
  ctx.fillText(footerText, 96, 535);

  let pngDataUrl = "";
  try {
    pngDataUrl = canvas.toDataURL("image/png");
  } catch {
    pngDataUrl = "";
  }
  return {
    width: 1200,
    height: 630,
    dimensions: "1200x630",
    framingPreset: presetKey,
    mime: "image/png",
    pngDataUrl,
  };
}

function renderSocialCardFramingPresetSelectorHtml({
  framingPreset = "balanced",
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cur = ["balanced", "bold_verse", "high_contrast"].includes(framingPreset) ? framingPreset : "balanced";
  return (
    `<label class="ek-label-sm">${isEn ? "Card framing" : "Encuadre"} ` +
    `<select id="socialCardFramingPresetSelect" class="ek-select-compact" aria-label="${escHtml(isEn ? "Social card framing preset" : "Ajuste de encuadre de tarjeta")}">` +
    `<option value="balanced"${cur === "balanced" ? " selected" : ""}>${isEn ? "Balanced Serif" : "Equilibrado"}</option>` +
    `<option value="bold_verse"${cur === "bold_verse" ? " selected" : ""}>${isEn ? "Large Verse" : "Versículo amplio"}</option>` +
    `<option value="high_contrast"${cur === "high_contrast" ? " selected" : ""}>${isEn ? "High Contrast AAA" : "Alto contraste AAA"}</option>` +
    `</select></label>`
  );
}

export function mountShareOpenGraphSocialCardPanel({
  ogHost,
  state = {},
  activeVerseText = "",
  activeLang = "es",
  targetDoc = null,
  getEl = null,
  ogFilename = "ekovoz_1200x630.png",
  rehydrateDrawer = null,
} = {}) {
  if (!ogHost) return null;
  const resolve = typeof getEl === "function" ? (id) => getEl(id, targetDoc) : (id) => targetDoc?.getElementById?.(id) || null;
  const isEn = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const preset = state.socialCardFramingPreset || "balanced";
  const bookCode = String(state.book || "GEN").toUpperCase();
  const locBook = Array.isArray(state.localizedBookNames?.books)
    ? state.localizedBookNames.books.find((b) => String(b?.code || "").toUpperCase() === bookCode)
    : null;
  const rosettaBook = ROSETTA_66_BOOKS.find((b) => b.code === bookCode);
  const bookDisplayName = String(
    locBook?.name || (rosettaBook ? (isEn ? rosettaBook.en : rosettaBook.es) : bookCode),
  ).trim();
  const ogCardOpts = {
    book: bookCode,
    chapter: state.chapter || 1,
    verse: state.verse || 1,
    text: activeVerseText,
    lang: activeLang,
    uiLocale: state.uiLocale || "es",
    framingPreset: preset,
    bookDisplayName,
  };
  const ogCard = buildOpenGraphSocialCardSvg1200x630(ogCardOpts);
  const pngCard = renderOpenGraphSocialCardPng1200x630(ogCardOpts, targetDoc);
  const imgSrc = pngCard.pngDataUrl || ogCard.svgDataUrl;
  const captionLabel = isEn
    ? "Visual verse card ready to share:"
    : "Tarjeta del versículo lista para compartir:";
  const shareBtnLabel = isEn ? `${svgIcon("share", { size: 14 })} Share image` : `${svgIcon("share", { size: 14 })} Compartir imagen`;
  const downloadBtnLabel = isEn ? `${svgIcon("download", { size: 14 })} Download (PNG)` : `${svgIcon("download", { size: 14 })} Descargar (PNG)`;
  ogHost.innerHTML =
    `<div class="share-opengraph-card" data-social-card-dimensions="1200x630" data-framing-preset="${escHtml(preset)}">` +
    `<span class="share-opengraph-caption">${captionLabel}</span>` +
    `<div class="share-opengraph-framing-wrap">${renderSocialCardFramingPresetSelectorHtml({ framingPreset: preset, uiLocale: state.uiLocale || "es" })}</div>` +
    `<img class="share-opengraph-img" src="${imgSrc}" alt="${escHtml(`${bookDisplayName} ${state.chapter || 1}:${state.verse || 1}`)}" />` +
    `<div class="ek-row-wrap">` +
    `<button type="button" id="btnShareSocialCardImage" class="btn-modal-action">${shareBtnLabel}</button>` +
    `<a id="btnDownloadSocialCard1200x630" class="uls-chip share-opengraph-dl" href="${imgSrc}" download="${escHtml(ogFilename)}">${downloadBtnLabel}</a>` +
    `</div></div>`;
  const presetSel = resolve("socialCardFramingPresetSelect");
  if (presetSel?.addEventListener && !presetSel._presetBound) {
    presetSel._presetBound = true;
    presetSel.addEventListener("change", (e) => {
      state.socialCardFramingPreset = String(e?.target?.value || presetSel.value || "balanced");
      rehydrateDrawer?.(targetDoc);
    });
  }
  const shareImgBtn = resolve("btnShareSocialCardImage");
  if (shareImgBtn?.addEventListener && !shareImgBtn._shareImgBound) {
    shareImgBtn._shareImgBound = true;
    shareImgBtn.addEventListener("click", async () => {
      const dataUrl = pngCard.pngDataUrl;
      const commaIdx = String(dataUrl || "").indexOf(",");
      const bin = commaIdx >= 0 && typeof globalThis.atob === "function" ? globalThis.atob(dataUrl.slice(commaIdx + 1)) : "";
      let blob = null;
      if (bin && typeof Blob === "function") {
        const bytes = new Uint8Array(bin.length);
        for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
        blob = new Blob([bytes], { type: "image/png" });
      }
      if (blob && typeof File === "function" && typeof globalThis.navigator?.share === "function") {
        const file = new File([blob], ogFilename, { type: "image/png" });
        const canShareFiles = typeof globalThis.navigator.canShare !== "function" || globalThis.navigator.canShare({ files: [file] });
        if (canShareFiles) {
          try {
            await globalThis.navigator.share({ files: [file], title: `${bookDisplayName} ${state.chapter || 1}:${state.verse || 1}` });
            return;
          } catch { }
        }
      }
      if (blob && typeof ClipboardItem === "function" && typeof globalThis.navigator?.clipboard?.write === "function") {
        try {
          await globalThis.navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
          const tEl = resolve("toastNotification");
          if (tEl) {
            tEl.textContent = isEn ? "PNG image copied — paste directly into WhatsApp" : "Imagen PNG copiada — pégala directo en WhatsApp";
            tEl.classList?.add?.("show");
          }
          return;
        } catch { }
      }
      resolve("btnDownloadSocialCard1200x630")?.click?.();
    });
  }
  return { ogCard, pngCard };
}

// --- [offline_font_bundle.js] ---
// ============================================================================
// web/mostrador/offline_font_bundle.js — Empaquetado Offline EKF1 (.ekfonts),
// Verificación Authenticate-then-Decompress (SHA-256 pre-Zstd & pre-IDB) e Importador Local.
// Decisión D5-V2LH / GAP-V2LF-08 (web/ <= 30 MB intacto, 0 descargas automáticas sin opt-in).
// ============================================================================

const EKF1_VERSION = 1;
const EKF1_PREAMBLE_BYTES = 44;

/**
 * Calcula SHA-256 hex (64 caracteres minúsculas) usando WebCrypto cuando está disponible
 * con respaldo síncrono puro en JS para Workers o entornos headless mínimos.
 */
export async function sha256HexBytes(bytes) {
  const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes || 0);
  if (globalThis.crypto?.subtle?.digest) {
    try {
      return await computeSha256HexWebCrypto(u8);
    } catch {
      // Respaldo determinista JS puro
    }
  }
  return bytesToHexLower(sha256BytesSyncPureJs(u8));
}

function isZstdFrame(bytes) {
  return (
    bytes instanceof Uint8Array &&
    bytes.byteLength >= 4 &&
    bytes[0] === 0x28 &&
    bytes[1] === 0xb5 &&
    bytes[2] === 0x2f &&
    bytes[3] === 0xfd
  );
}

function isEkf1Bundle(bytes) {
  return (
    bytes instanceof Uint8Array &&
    bytes.byteLength >= EKF1_PREAMBLE_BYTES &&
    bytes[0] === 0x45 &&
    bytes[1] === 0x4b &&
    bytes[2] === 0x46 &&
    bytes[3] === 0x31
  );
}

function normalizeShaHex(hex) {
  return String(hex || "").trim().toLowerCase();
}

/**
 * Autentica un contenedor `.ekfonts` (`EKF1`) ANTES de descomprimir ningún frame `.ttf.zst`:
 * verifica magic `EKF1`, versión `1`, límites del JSON de índice, SHA-256 del payload completo
 * y SHA-256 individual de cada slice `.ttf.zst`.
 */
export async function parseAndVerifyEkfontsBundleJs(bundleBytes) {
  const u8 = bundleBytes instanceof Uint8Array ? bundleBytes : new Uint8Array(bundleBytes || 0);
  if (!isEkf1Bundle(u8)) {
    throw new Error("ERR_EKF1_INVALID_MAGIC: expected EKF1 bundle header");
  }
  const view = new DataView(u8.buffer, u8.byteOffset, u8.byteLength);
  const version = view.getUint16(4, true);
  if (version !== EKF1_VERSION) {
    throw new Error(`ERR_EKF1_UNSUPPORTED_VERSION: got ${version}, expected ${EKF1_VERSION}`);
  }
  const headerLen = view.getUint32(8, true);
  const payloadStart = EKF1_PREAMBLE_BYTES + headerLen;
  if (headerLen === 0 || payloadStart > u8.byteLength) {
    throw new Error("ERR_EKF1_INVALID_HEADER_LEN: JSON header exceeds container bounds");
  }
  const expectedPayloadSha = bytesToHexLower(u8.subarray(12, 44));
  const payloadBytes = u8.subarray(payloadStart);
  const actualPayloadSha = await sha256HexBytes(payloadBytes);
  if (actualPayloadSha !== expectedPayloadSha) {
    throw new Error(
      `ERR_EKF1_PAYLOAD_SHA_MISMATCH: expected ${expectedPayloadSha}, got ${actualPayloadSha}`,
    );
  }
  let index;
  try {
    index = JSON.parse(new TextDecoder("utf-8").decode(u8.subarray(EKF1_PREAMBLE_BYTES, payloadStart)));
  } catch (err) {
    throw new Error(`ERR_EKF1_CORRUPT_INDEX_JSON: ${err?.message || err}`);
  }
  const entries = Array.isArray(index?.entries) ? index.entries : [];
  if (entries.length === 0) {
    throw new Error("ERR_EKF1_EMPTY_ENTRIES");
  }
  const verifiedEntries = [];
  for (const entry of entries) {
    const file = String(entry?.file || "").trim();
    const offset = Number(entry?.offset);
    const zstBytes = Number(entry?.zstBytes);
    const expectedZstSha = normalizeShaHex(entry?.zstSha256);
    const expectedRawSha = normalizeShaHex(entry?.rawSha256);
    if (
      !file ||
      !Number.isInteger(offset) ||
      !Number.isInteger(zstBytes) ||
      offset < 0 ||
      zstBytes <= 0 ||
      offset + zstBytes > payloadBytes.byteLength
    ) {
      throw new Error(`ERR_EKF1_ENTRY_BOUNDS: invalid slice for '${file || "unknown"}'`);
    }
    const zstSlice = payloadBytes.subarray(offset, offset + zstBytes);
    if (expectedZstSha) {
      const actualZstSha = await sha256HexBytes(zstSlice);
      if (actualZstSha !== expectedZstSha) {
        throw new Error(
          `ERR_EKF1_ENTRY_ZST_SHA_MISMATCH: '${file}' expected ${expectedZstSha}, got ${actualZstSha}`,
        );
      }
    }
    verifiedEntries.push({
      file,
      zstFile: String(entry?.zstFile || `${file}.zst`),
      rawBytes: Number(entry?.rawBytes) || 0,
      zstSha256: expectedZstSha,
      rawSha256: expectedRawSha,
      zstSlice,
    });
  }
  return { version, payloadSha256: actualPayloadSha, entries: verifiedEntries };
}

async function resolveRuzstdWasmInstance(playerWasm, dataLayer) {
  let wasmMod = playerWasm || dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") || null;
  if (!wasmMod && typeof dataLayer?.loadWasmModule === "function") {
    try {
      wasmMod = await dataLayer.loadWasmModule("ekovoz_player_wasm");
    } catch {
      wasmMod = null;
    }
  }
  if (!wasmMod && typeof fetch === "function" && typeof WebAssembly === "object") {
    try {
      const wRes = await fetch(new URL("../wasm/ekovoz_player_wasm.wasm", import.meta.url));
      if (wRes?.ok) {
        wasmMod = (await WebAssembly.instantiate(await wRes.arrayBuffer(), {})).instance;
      }
    } catch {
      wasmMod = null;
    }
  }
  return wasmMod;
}

/**
 * Importa uno o múltiples archivos `.ekfonts`, `.ttf.zst` o `.ttf` hacia `ekovoz_vault_v2`,
 * validando integridad SHA-256 antes de descomprimir y antes de persistir cuando hay digest conocido.
 */
async function importLocalFontFilesToVault(
  fileList,
  {
    targetFontFile = "CharisSIL-Regular.ttf",
    manifestFonts = [],
    playerWasm = null,
    dataLayer = null,
    storeFont = storeFontBytesInVault,
    decodeZst = decodeRfc8878RawZstdFrameJs,
  } = {},
) {
  const files = Array.from(fileList || []).filter((f) => f && typeof f.arrayBuffer === "function");
  const manifestByKey = new Map();
  for (const item of Array.isArray(manifestFonts) ? manifestFonts : []) {
    if (item?.file) manifestByKey.set(String(item.file).trim(), item);
    if (item?.zstFile) manifestByKey.set(String(item.zstFile).trim(), item);
  }
  const importedFiles = [];
  const errors = [];
  let cachedWasm = null;

  const ensureWasm = async () => {
    if (!cachedWasm) {
      cachedWasm = await resolveRuzstdWasmInstance(playerWasm, dataLayer);
    }
    return cachedWasm;
  };

  for (const fileObj of files) {
    const fileName = String(fileObj.name || "").trim();
    try {
      const bytes = new Uint8Array(await fileObj.arrayBuffer());
      if (isEkf1Bundle(bytes) || fileName.toLowerCase().endsWith(".ekfonts")) {
        const bundle = await parseAndVerifyEkfontsBundleJs(bytes);
        const wasmMod = await ensureWasm();
        for (const entry of bundle.entries) {
          const rawTtf = decodeZst(entry.zstSlice, wasmMod);
          if (!(rawTtf instanceof Uint8Array) || rawTtf.byteLength < 64) {
            throw new Error(`ERR_EKF1_EMPTY_TTF: '${entry.file}'`);
          }
          const actualRawSha = await sha256HexBytes(rawTtf);
          if (entry.rawSha256 && actualRawSha !== entry.rawSha256) {
            throw new Error(
              `ERR_EKF1_RAW_SHA_MISMATCH: '${entry.file}' expected ${entry.rawSha256}, got ${actualRawSha}`,
            );
          }
          await storeFont(entry.file, rawTtf, { rawSha256: entry.rawSha256 || actualRawSha });
          importedFiles.push(entry.file);
        }
        continue;
      }

      const inferredName = fileName.replace(/\.zst$/i, "").trim() || targetFontFile;
      const mEntry =
        manifestByKey.get(fileName) ||
        manifestByKey.get(inferredName) ||
        manifestByKey.get(targetFontFile) ||
        null;

      let rawTtf = bytes;
      if (isZstdFrame(bytes)) {
        if (mEntry?.zstSha256) {
          const actualZstSha = await sha256HexBytes(bytes);
          if (actualZstSha !== normalizeShaHex(mEntry.zstSha256)) {
            throw new Error(`ERR_FONT_ZST_SHA_MISMATCH: '${inferredName}'`);
          }
        }
        const wasmMod = await ensureWasm();
        rawTtf = decodeZst(bytes, wasmMod);
      }

      if (rawTtf instanceof Uint8Array && rawTtf.byteLength >= 64) {
        const actualRawSha = await sha256HexBytes(rawTtf);
        if (mEntry?.rawSha256 && actualRawSha !== normalizeShaHex(mEntry.rawSha256)) {
          throw new Error(`ERR_FONT_RAW_SHA_MISMATCH: '${inferredName}'`);
        }
        const vaultKey =
          manifestByKey.has(inferredName) && fileName
            ? inferredName
            : fileName && fileName.toLowerCase().endsWith(".ttf") && !manifestByKey.size && targetFontFile === "CharisSIL-Regular.ttf"
              ? inferredName
              : targetFontFile || inferredName;
        await storeFont(vaultKey, rawTtf, { rawSha256: normalizeShaHex(mEntry?.rawSha256) || actualRawSha });
        importedFiles.push(vaultKey);
      }
    } catch (err) {
      errors.push(String(err?.message || err));
    }
  }
  return { importedFiles, errors };
}

/**
 * Monta el aviso no intrusivo de tipografía offline con importador multi-archivo
 * (`.ekfonts`, `.ttf`, `.ttf.zst`) validado antes de descomprimir y almacenar en IDB.
 */
export function mountOfflineFontNoticeWithLocalImporter(
  noticeEl,
  notice,
  { targetDoc, playerWasm = null, dataLayer = null, manifestFonts = [], onImported } = {},
) {
  if (!noticeEl || !notice) return;
  noticeEl.removeAttribute?.("hidden");
  noticeEl.setAttribute?.("data-font-fsm-state", notice.fontFsmState || "OFFLINE_CSS_FALLBACK");
  const targetFontFile = String(notice.fontFile || "").trim() || "CharisSIL-Regular.ttf";
  noticeEl.setAttribute?.("data-missing-font-file", targetFontFile);
  noticeEl.textContent = notice.message || "";
  const docRef = targetDoc || globalThis.document;
  if (typeof docRef?.createElement === "function" && typeof noticeEl.appendChild === "function") {
    let importerInput = noticeEl.querySelector?.('input[data-local-font-importer="1"]') || null;
    if (!importerInput) {
      const lbl = docRef.createElement("label");
      lbl.textContent = ` (${targetFontFile.replace(/\.ttf(?:\.zst)?$/i, "")} · paquete tipográfico local) `;
      importerInput = docRef.createElement("input");
      importerInput.type = "file";
      importerInput.multiple = true;
      importerInput.accept = ".ekfonts,.ttf,.ttf.zst";
      importerInput.setAttribute?.("accept", ".ekfonts,.ttf,.ttf.zst");
      importerInput.setAttribute?.("multiple", "multiple");
      importerInput.setAttribute?.("data-local-font-importer", "1");
      importerInput.setAttribute?.("data-font-file", targetFontFile);
      importerInput.addEventListener?.("change", async (ev) => {
        const selectedFiles = ev?.target?.files || importerInput.files || [];
        const res = await importLocalFontFilesToVault(selectedFiles, {
          targetFontFile,
          manifestFonts,
          playerWasm,
          dataLayer,
        });
        if (res.errors.length > 0 && res.importedFiles.length === 0) {
          noticeEl.setAttribute?.("data-local-font-import-error", res.errors[0]);
          return;
        }
        if (res.importedFiles.length > 0) {
          noticeEl.setAttribute?.(
            "data-local-font-imported",
            res.importedFiles.includes(targetFontFile) ? targetFontFile : res.importedFiles[0],
          );
          noticeEl.setAttribute?.("data-local-font-imported-count", String(res.importedFiles.length));
          noticeEl.setAttribute?.("hidden", "");
          await onImported?.(res);
        }
      });
      lbl.appendChild?.(importerInput);
      noticeEl.appendChild(lbl);
    } else {
      importerInput.setAttribute?.("data-font-file", targetFontFile);
    }
  }
}

/**
 * Resume el catálogo de la bóveda tipográfica `.ekfonts` (`fonts_zst_manifest.json`, 34 fuentes `.ttf.zst`)
 * para exposición soberana en la UI de Compartir/Offline.
 */
export function summarizeOfflineFontsVaultCatalog(manifestData = null) {
  const rawFonts = Array.isArray(manifestData?.fonts)
    ? manifestData.fonts
    : Array.isArray(manifestData)
      ? manifestData
      : [];
  const seen = new Set();
  const fonts = [];
  const scripts = new Set();

  for (const item of rawFonts) {
    const file = String(item?.file || "").trim();
    if (!file || seen.has(file)) continue;
    seen.add(file);
    const lower = file.toLowerCase();
    const scriptTag = lower.includes("hebrew") || lower.includes("cardo")
      ? "Hebr"
      : lower.includes("arabic") || lower.includes("naskh") || lower.includes("nastaliq")
        ? "Arab"
        : lower.includes("devanagari")
          ? "Deva"
          : lower.includes("bengali")
            ? "Beng"
            : lower.includes("cjk") || lower.includes("jp") || lower.includes("kr") || lower.includes("sc")
              ? "Hani"
              : lower.includes("garamond")
                ? "Grek"
                : "Latn";
    scripts.add(scriptTag);
    fonts.push({
      file,
      zstFile: String(item?.zstFile || `${file}.zst`),
      url: String(item?.url || `packs/fonts/${file}.zst`),
      rawBytes: Number(item?.rawBytes) || 0,
      zstBytes: Number(item?.zstBytes) || 0,
      rawSha256: normalizeShaHex(item?.rawSha256),
      zstSha256: normalizeShaHex(item?.zstSha256),
      scriptTag,
    });
  }

  return {
    bundleFile: String(manifestData?.bundleFile || "ekovoz_fonts_bundle_v1.ekfonts"),
    bundleUrl: String(manifestData?.bundleUrl || "packs/fonts/ekovoz_fonts_bundle_v1.ekfonts"),
    bundleBytes: Number(manifestData?.bundleBytes) || 0,
    bundleSha256: normalizeShaHex(manifestData?.bundleSha256),
    codec: String(manifestData?.codec || "RFC8878_ZSTD_LEVEL_22"),
    totalFonts: fonts.length,
    scriptCount: scripts.size,
    fonts,
  };
}

// --- [drawer_share.js] ---
// ============================================================================
// web/mostrador/drawer_share.js — Coordinador Delgado de Gaveta 4 (Compartir, Bóveda y Certificación)
// Particionado LCOM4 en 3 submódulos cohesivos (`SLICE-H17A-12..13` / `D-H17-10`):
//   1. `share_card_panel.js` (tarjeta OpenGraph, postal A6, enlace)
//   2. `offline_library_panel.js` (fuentes Zstd, IndexedDB .ekpack, Opt-In SW, Sneakernet)
//   3. `authenticity_sheet.js` (CC0 + Ed25519 Frame 0 L1 + puente a `/datos/#autenticidad`)
// Cero mutaciones directas de visibilidad y cero atributos inline.
// ============================================================================

export const HAREL_DOSIS_SUBTABS = ["card"];
 export { applyStaticChromeTranslations } from "./i18n.js";
async function resolvePackBytesForVault(langCode, dataLayer) {
  const clean = String(langCode || "es").trim();
  const base = clean === "es-1909" ? "es" : clean;
  const vaulted = await sliceVaultEkpackRange(base, 0, 64 * 1024 * 1024);
  if (vaulted && vaulted.byteLength >= 32) return vaulted;
  if (dataLayer && typeof dataLayer.loadBytes === "function") {
    const isSeed = ["es", "en", "stp", "he", "grc"].includes(base);
    const paths = isSeed
      ? [`data/packs/${base}.ekpack`, `packs/${base}.ekpack`]
      : [`packs/${base}.ekpack`, `data/packs/${base}.ekpack`];
    for (const p of paths) {
      const b = await dataLayer.loadBytes(p);
      if (b && b.byteLength >= 32) return b;
    }
  }
  return null;
}

/**
 * Hidrata la Gaveta 4 (Compartir, Bóveda Offline y Certificado Editorial) delegando a los 3 subpaneles cohesivos.
 */
export function hydrateShareAndAuditDrawerPanel(ctx = {}) {
  const { state, dataLayer, targetDoc, getEl, hydrateShareAndAuditDrawer } = ctx;
  const isEn = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const activeLang = String(state.lang || "es").trim() || "es";
  const packLang = activeLang;

  if (
    !state.offlinePacksCatalogLoaded &&
    dataLayer &&
    typeof dataLayer.loadOfflinePacksCatalog === "function"
  ) {
    state.offlinePacksCatalogLoaded = true;
    Promise.resolve(dataLayer.loadOfflinePacksCatalog())
      .then((cat) => {
        if (cat) {
          hydrateEcoPacksManifest(cat);
          if (cat.matrixTier0Url) state.matrixTier0Url = String(cat.matrixTier0Url);
          if (cat.matrixTier0Bytes) state.matrixTier0Bytes = Number(cat.matrixTier0Bytes) || 7562231;
          if (typeof hydrateShareAndAuditDrawer === "function" && !state._offlinePacksRehydratedOnce) {
            state._offlinePacksRehydratedOnce = true;
            hydrateShareAndAuditDrawer(targetDoc);
          }
        }
      })
      .catch(() => { });
  }

  const workCtx = resolveActiveWorkDrawerContext(state);
  const workAdapter = resolveWorkDrawerAdapter(state);
  const shareSheetEl = getEl("bibleShareAndAuditSheet", targetDoc);
  if (shareSheetEl) {
    shareSheetEl.setAttribute?.("data-work-share-target", workAdapter.shareTarget || "biblia_quine");
    shareSheetEl.setAttribute?.("data-unified-offline-vault", "true");
  }
  bindAuthenticitySheetIsolation({ targetDoc, getEl });
  const authHost = getEl("editorialProvenanceCardHost", targetDoc);
  if (authHost && typeof targetDoc?.createElement === "function") {
    const existingNotice = getEl("authenticityLicenseIsolationNotice", targetDoc);
    if (!existingNotice) {
      const notice = targetDoc.createElement("div");
      notice.innerHTML = renderAuthenticityAndLicenseSheetHtml({
        activeWork: workCtx.activeWork,
        activeLang: packLang,
        editorialProvenance: state.editorialProvenance || null,
        uiLocale: state.uiLocale || "es",
        userVerified: Boolean(state.userVerifiedEdition),
      });
      authHost.appendChild?.(notice);
    } else {
      existingNotice.setAttribute?.("data-authenticity-state", state.userVerifiedEdition ? "verified" : "ready");
    }
  }

  const packsPanel = getEl("offlinePacksCatalogPanel", targetDoc);
  if (packsPanel) {
    if (
      !state._vaultShareHydratedOnce &&
      !state._vaultShareHydratingPromise &&
      typeof listPacksFromIndexedDbAsync === "function"
    ) {
      state._vaultShareHydratingPromise = Promise.resolve().then(() =>
        listPacksFromIndexedDbAsync({ force: !Array.isArray(state._hydratedVaultPacks) }),
      )
        .then((vaultPacks) => {
          state._vaultShareHydratedOnce = true;
          state._hydratedVaultPacks = Array.isArray(vaultPacks) ? vaultPacks : [];
          state._vaultShareHydratingPromise = null;
          if (typeof hydrateShareAndAuditDrawer === "function" && packsPanel.isConnected !== false) {
            hydrateShareAndAuditDrawer(targetDoc);
          }
          return state._hydratedVaultPacks;
        })
        .catch(() => {
          state._vaultShareHydratingPromise = null;
          return [];
        });
    }

    const activeVerseText =
      state.lastNavResult?.chapter?.verses?.[String(state.verse)] ||
      "En el principio creó Dios los cielos y la tierra.";
    const activeOrdinal = canonicalOrdinalOf(state.book || "GEN", state.chapter || 1, state.verse || 1);
    const rawEcoMeshCardHtml = renderOfflineMeshEcoCardHtml({
      activeLang: packLang,
      activeVerseOrdinal: Math.max(0, (Number(activeOrdinal) || 1) - 1),
      activeVerseRef: `${state.book}.${state.chapter}.${state.verse}`,
      activeVerseText,
      uiLocale: state.uiLocale || "es",
      vaultPacks: Array.isArray(state._hydratedVaultPacks) ? state._hydratedVaultPacks : null,
    });
    const ecoMeshCardHtml = rawEcoMeshCardHtml.replace(
      /<div class="ek-row-wrap ek-mb-sm">(?:<a class="uls-chip eco-pack-download-link"[\s\S]*?)?<\/div>/,
      "",
    );
    const workBannerHtml = workCtx.isSisterWork
      ? `<aside class="work-context-drawer-banner" data-work-context="${escapeHtml(workCtx.activeWork)}"><strong>${escapeHtml(workCtx.bannerText)}</strong></aside>`
      : "";
    const vaultHostEl = getEl("vaultStorageManagerHost", targetDoc);
    if (shareSheetEl && typeof targetDoc?.createElement === "function" && typeof shareSheetEl.insertBefore === "function") {
      let topShareBanner = getEl("shareActiveWorkBanner", targetDoc);
      if (workCtx.isSisterWork) {
        if (!topShareBanner) {
          topShareBanner = targetDoc.createElement("aside");
          topShareBanner.id = "shareActiveWorkBanner";
          topShareBanner.className = "work-context-drawer-banner";
          shareSheetEl.insertBefore(topShareBanner, vaultHostEl || packsPanel);
        }
        topShareBanner.removeAttribute?.("hidden");
        topShareBanner.setAttribute?.("data-work-context", workCtx.activeWork);
        topShareBanner.innerHTML = `<strong>${escapeHtml(workCtx.bannerText)}</strong>`;
      } else if (topShareBanner) {
        topShareBanner.setAttribute?.("hidden", "");
      }
    }
    const llmsCleanLang = String(activeLang || "es").split("-")[0] || "es";
    const llmsHref =
      workCtx.activeWork === "felices"
        ? `llms/felices/${["ar", "bn", "en", "es", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "tr", "ur", "zh-Hans"].includes(activeLang) ? activeLang : "es"}.md`
        : workCtx.activeWork === "evangelios"
          ? `llms/evangelios/${llmsCleanLang === "stp" ? "stp" : "es"}.md`
          : ["ar", "bn", "en", "es", "fa", "fr", "hi", "id"].includes(llmsCleanLang)
            ? `llms/biblia/${llmsCleanLang}.md`
            : "llms.txt";
    if (!state._downloadsManifestRequested && typeof dataLayer?.loadJson === "function") {
      state._downloadsManifestRequested = true;
      Promise.resolve(dataLayer.loadJson("downloads_manifest.json"))
        .then((dlManifest) => {
          if (Array.isArray(dlManifest)) {
            state.downloadsManifestEntries = dlManifest;
            if (typeof hydrateShareAndAuditDrawer === "function" && packsPanel.isConnected !== false) {
              hydrateShareAndAuditDrawer(targetDoc);
            }
          }
        })
        .catch(() => { });
    }
    const portabilityCardHtml = renderPortabilityResearchCardHtml({
      dlEntries: state.downloadsManifestEntries || [],
      isEn,
    });
    const isStudioShare = resolveSurfacePlane(state) === "technical";
    const authCardForDossiers = getEl("shareAuthenticityUnifiedCard", targetDoc);
    const proDossiersHtml = isStudioShare
      ? `<section id="shareProBovedaDossiersDetails" class="ek-card ek-mt-xs" data-pro-boveda="true" data-technical-plane="true"><strong class="ek-title-sm">${isEn ? "Authenticity Center: Guides (llms) & Manifest (110 assets)" : "Centro de Autenticidad: Guías (llms) y Manifiesto (110 activos)"}</strong><div id="shareProBovedaDossiersBody" class="ek-stack-sm ek-mt-xs"><a id="linkActiveLlmsManifest" class="uls-chip ek-btn-link" href="${escapeHtml(llmsHref)}" data-work="${escapeHtml(workCtx.activeWork)}">${svgIcon("book", { size: 14 })} ${isEn ? "Open Text Guide (llms)" : "Índice textual limpio (llms)"}</a>${portabilityCardHtml}</div></section>`
      : "";
    if (authCardForDossiers && isStudioShare && typeof targetDoc?.createElement === "function") {
      const dHost = getEl("shareProBovedaDossiersHost", targetDoc) || Object.assign(targetDoc.createElement("div"), { id: "shareProBovedaDossiersHost" });
      if (!dHost.parentNode) authCardForDossiers.appendChild?.(dHost);
      dHost.innerHTML = proDossiersHtml;
      dHost.removeAttribute?.("hidden");
    }
    const primaryOfflineOwned = Boolean(vaultHostEl);
    if (primaryOfflineOwned) {
      packsPanel.innerHTML = workBannerHtml;
      if (workBannerHtml) packsPanel.removeAttribute?.("hidden");
      else packsPanel.setAttribute?.("hidden", "");
    } else {
      packsPanel.removeAttribute?.("hidden");
      packsPanel.innerHTML = `${workBannerHtml}<div class="mostrador-offline-packs" data-lang="${escapeHtml(activeLang)}" data-active-work="${escapeHtml(workCtx.activeWork)}" data-unified-offline="true">${ecoMeshCardHtml}</div>${authCardForDossiers ? "" : proDossiersHtml}`;
    }

    const ensureShareChildHost = (hostId) => {
      const existing = getEl(hostId, targetDoc);
      if (existing) return existing;
      const ownerSheet = hostId === "shareOpenGraphCardPanel"
        ? shareSheetEl
        : getEl("bibleOfflineLibrarySheet", targetDoc) || packsPanel?.parentNode;
      if (ownerSheet && typeof targetDoc?.createElement === "function") {
        const el = targetDoc.createElement("div"); el.id = hostId;
        ownerSheet.appendChild?.(el);
        return el;
      }
      return null;
    };

    mountOfflineFontVaultSubpanel({
      ensureShareChildHost,
      state,
      dataLayer,
      packsPanel,
      targetDoc,
      getEl,
      isEn,
      hydrateShareAndAuditDrawer,
    });
    renderShareCardAndPostcardSubpanel({
      ensureShareChildHost,
      state,
      targetDoc,
      getEl,
      activeVerseText,
      activeLang,
      isEn,
      hydrateShareAndAuditDrawer,
    });
    bindOfflineVaultAndSneakernetControls({
      ctx,
      state,
      dataLayer,
      targetDoc,
      getEl,
      packLang,
      resolvePackBytesForVault,
      resolveSignedPackReceipt,
      hydrateShareAndAuditDrawer,
    });
  }

  hydrateEditorialIntegritySubpanel({ state, dataLayer, targetDoc, getEl, activeLang });
  void hydrateVaultStorageManagerPanel({ state, targetDoc, getEl });
}

export function bindShareDrawerActionEvents(ctx = {}) {
  const { state, dataLayer, targetDoc, getEl, hydrateShareAndAuditDrawer } = ctx;
  const executeGaveta4Action = async (shareBtnId) => {
    hydrateShareAndAuditDrawer(targetDoc);
    const isEn = String(state?.uiLocale || "es").trim().toLowerCase().startsWith("en");
    const packLang = String(state.lang || "es").trim() || "es";
    const ensureInlineReceiptEl = (id, afterId, subtabName) => {
      let host = getEl(id, targetDoc);
      if (!host && typeof targetDoc?.createElement === "function") {
        const anchor = getEl(afterId, targetDoc);
        const parent = anchor?.parentNode || getEl("offlinePacksCatalogPanel", targetDoc)?.parentNode;
        if (parent) {
          host = targetDoc.createElement("div");
          host.id = id;
          host.className = "ek-status-panel";
          host.setAttribute?.("data-dosis-subtab-panel", subtabName);
          if (anchor?.nextSibling && typeof parent.insertBefore === "function") {
            parent.insertBefore(host, anchor.nextSibling);
          } else {
            parent.appendChild?.(host);
          }
        }
      }
      if (host) {
        host.removeAttribute?.("hidden");
        host.setAttribute?.("data-status-visible", "true");
      }
      return host;
    };

    if (shareBtnId === "btnCopyDirectShareLink") {
      const shareUrl = serializeMostradorRouteQuery(state);
      globalThis.navigator?.clipboard?.writeText?.(shareUrl)?.catch?.(() => { });
      const linkReceiptEl = ensureInlineReceiptEl("shareCardDirectLinkReceipt", "btnCopyDirectShareLink");
      if (linkReceiptEl) {
        linkReceiptEl.setAttribute("data-audit-action", "copy-link");
        linkReceiptEl.innerHTML = `<div class="audit-receipt" data-action="copy-link" data-share-url="${escapeHtml(shareUrl)}">${svgIcon("link", { size: 14 })} <strong>${isEn ? "Direct link copied:" : "Enlace directo copiado:"}</strong> <code>${escapeHtml(shareUrl)}</code></div>`;
      }
    } else if (shareBtnId === "btnVerifyEd25519Signature") {
      const statusPanel = getEl("editorialAuditStatusPanel", targetDoc);
      if (statusPanel) {
        statusPanel.removeAttribute?.("hidden");
        statusPanel.setAttribute?.("data-status-visible", "true");
      }
      await verifyPackSignatureInteractive({
        state,
        dataLayer,
        targetDoc,
        getEl,
        statusPanel,
        packLang,
        resolvePackBytesForVault,
      });
    }
  };

  for (const shareBtnId of ["btnCopyDirectShareLink", "btnVerifyEd25519Signature"]) {
    const sBtn = getEl(shareBtnId, targetDoc);
    sBtn?.addEventListener?.("click", async () => {
      sBtn.setAttribute("data-last-invoked", shareBtnId);
      await executeGaveta4Action(shareBtnId);
    });
  }

  return executeGaveta4Action;
}

export { selectBimodalAirgapChannel } from "./vault_and_offline_library.js";
export { bindSupportContactDialog } from "./workshop_inbox_and_support.js";
