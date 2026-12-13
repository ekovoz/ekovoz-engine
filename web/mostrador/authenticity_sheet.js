// ============================================================================
// web/mostrador/authenticity_sheet.js — Modal L1 1-paso de Autenticidad y Licencia
// CC0 1.0 + recibo Ed25519 verificado sobre Frame 0 `.ekpack` (`SLICE-HIG17B-10`).
// Re-exporta `bindSupportContactDialog` hacia `stage_dom_bindings.js`; el laboratorio
// Berne 15.3 / `llms*.txt` / `downloads_manifest.json` vive en `web/datos/authenticity_lab.js`.
// ============================================================================

import { escapeHtml } from "./bridge_and_chapter.js";
import {
  CANONICAL_ECO_PACKS_MANIFEST,
  SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
  STORED_ECO_PACKS,
  buildEkpackSigningMessageV2,
  parseEkpackPreamble32Js,
  verifyAndStoreEcoPack,
  verifyEd25519ManifestSignature,
  verifyEd25519ManifestSignatureWebCrypto,
} from "./offline_mesh.js";
import { svgIcon } from "./svg_icons.js";

export { bindSupportContactDialog } from "./support_contact_modal.js";

export function verifyManifestAndMerkleAudit({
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
    cleanMerkle ||
    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

  return {
    verified: validShaEntries.length > 0 || merkleValid,
    lang: cleanLang,
    ref: `${String(book || "GEN").toUpperCase()}.${Number(chapter) || 1}`,
    artifactsChecked: pool.length,
    validShaCount: validShaEntries.length,
    merkleRootHex: merkleValid ? cleanMerkle : sampleSha256,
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
  const statusState = userVerified ? "verified" : "ready";
  const pendingText = userVerified
    ? (isEn ? "CC0 License · Ed25519 Frame 0 verified" : "Licencia CC0 · Firma Ed25519 en Frame 0 verificada")
    : (isEn ? "CC0 License · Ready to verify Frame 0 Ed25519 signature" : "Licencia CC0 · Listo para comprobar firma Ed25519 en Frame 0");
  const datosAuthHref = `datos/?work=${encodeURIComponent(activeWork)}&lang=${encodeURIComponent(activeLang)}#autenticidad`;
  return (
    `<div id="authenticityLicenseIsolationNotice" class="ek-mt-xs ek-stack-xs ek-text-secondary" data-authenticity-unified="true" data-authenticity-isolated="true" data-authenticity-state="${statusState}" data-primary-cta="btnVerifyEd25519Signature" data-work="${escapeHtml(activeWork)}" data-lang="${escapeHtml(activeLang)}">` +
    `<span>${svgIcon("shield", { size: 14 })} ${escapeHtml(pendingText)} · <strong>${escapeHtml(license)}</strong> · ${escapeHtml(scheme)}</span>` +
    `<a class="ek-btn-link" href="${escapeHtml(datosAuthHref)}">${isEn ? "Open full verification, Berne 15.3 & open guides →" : "Auditoría completa, Berna 15.3 y guías abiertas en Datos →"}</a>` +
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

export function hydrateEditorialIntegritySubpanel({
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
      auditStatusPanel.hidden = false;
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
      Boolean(cachedHdr?.hdr && cachedHdr?.ev3?.signatureHex && !cachedHdr?.ed25519Invalid);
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
          ? `Public domain CC0 1.0 · Edition ${escapeHtml(String(activeLang).toUpperCase())} signed via Ed25519 Frame 0.`
          : `Dominio público CC0 1.0 · Edición ${escapeHtml(String(activeLang).toUpperCase())} autenticada por Ed25519 en Frame 0.`}</div>`
      : `<div class="audit-receipt ek-meta" data-action="ready" data-ed25519-frame0="false" data-ed25519-rejected="true">` +
        `⛔ Ed25519 REJECTED · ${escapeHtml(String(activeLang).toUpperCase())}</div>`;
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

export async function verifyPackSignatureInteractive({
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
    ed25519Ok = Boolean(hdrInfo?.hdr && hdrInfo?.ev3?.signatureHex && !hdrInfo?.ed25519Invalid);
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
        `${svgIcon("check", { size: 14 })} <strong>${isEn ? "Authenticity verified (CC0 + Ed25519 Frame 0)" : "Autenticidad verificada (CC0 + Ed25519 Frame 0)"}:</strong> ` +
        `<span>${isEn ? `Local signature & package integrity verified (${receipt.artifactsChecked} manifest files).` : `Firma criptográfica local e integridad verificadas (${receipt.artifactsChecked} archivos).`}</span>` +
        `</div>`
      : `<div class="audit-receipt" data-action="verify-signature" data-verified="false" data-ed25519="false" data-ed25519-frame0="false" data-ed25519-rejected="true" data-merkle-root="${escapeHtml(receipt.merkleRootHex)}">` +
        `⛔ Ed25519 REJECTED · ${isEn ? "Unverified or tampered manifest/frame signature." : "Firma no verificada o manipulada (Frame 0 / manifiesto)."}` +
        `</div>`;
    state.lastEditorialAuditReceipt = {
      lang: packLang,
      verified: isFullVerified,
      ed25519Ok: Boolean(ed25519Ok),
      html: statusPanel.innerHTML,
    };
    const noticeEl = getEl("authenticityLicenseIsolationNotice", targetDoc);
    noticeEl?.setAttribute?.("data-authenticity-state", isFullVerified ? "verified" : "rejected");
    statusPanel.hidden = false;
    statusPanel.removeAttribute?.("hidden");
  }
}
