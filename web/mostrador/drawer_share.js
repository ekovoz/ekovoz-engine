// ============================================================================
// web/mostrador/drawer_share.js — Coordinador Delgado de Gaveta 4 (Compartir, Bóveda y Certificación)
// Particionado LCOM4 en 3 submódulos cohesivos (`SLICE-H17A-12..13` / `D-H17-10`):
//   1. `share_card_panel.js` (tarjeta OpenGraph, postal A6, enlace)
//   2. `offline_library_panel.js` (fuentes Zstd, IndexedDB .ekpack, Opt-In SW, Sneakernet)
//   3. `authenticity_sheet.js` (CC0 + Ed25519 Frame 0 L1 + puente a `/datos/#autenticidad`)
// Cero mutaciones directas de visibilidad y cero atributos inline.
// ============================================================================

import { serializeMostradorRouteQuery } from "./url_route_lens.js";
import { escapeHtml } from "./bridge_and_chapter.js";
import { canonicalOrdinalOf } from "./canonical_versification.js";
import {
  buildFullCorpusDeflateQuineHtml,
  decodeRfc8878RawZstdFrameJs,
  hydrateEcoPacksManifest,
  listPacksFromIndexedDbAsync,
  parseEkpackContainerJs,
  renderOfflineMeshEcoCardHtml,
  sliceVaultEkpackRange,
} from "./offline_mesh.js";
import { resolveActiveWorkDrawerContext, resolveSurfacePlane, resolveWorkDrawerAdapter } from "./projection_contract.js";
import {
  bindAuthenticitySheetIsolation,
  hydrateEditorialIntegritySubpanel,
  renderAuthenticityAndLicenseSheetHtml,
  resolveSignedPackReceipt,
  verifyManifestAndMerkleAudit,
  verifyPackSignatureInteractive,
} from "./authenticity_sheet.js";
import { resolveSafeDownloadFilename } from "./stealth_filename.js";
import { svgIcon } from "./svg_icons.js";
import { hydrateVaultStorageManagerPanel, renderPortabilityResearchCardHtml } from "./vault_manager_panel.js";
import { renderShareCardAndPostcardSubpanel } from "./share_card_panel.js";
import {
  bindOfflineVaultAndSneakernetControls,
  mountOfflineFontVaultSubpanel,
  selectBimodalAirgapChannel,
} from "./offline_library_panel.js";

export const HAREL_DOSIS_SUBTABS = ["card"];
export { selectBimodalAirgapChannel, verifyManifestAndMerkleAudit };
export { applyStaticChromeTranslations } from "./chrome_static_i18n.js";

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
  const packMode = "kleene-quine-on-demand";
  const quineFilename = resolveSafeDownloadFilename(state, { kind: "quine_html", lang: activeLang });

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
  const sharePacksDetailsEl = getEl("shareOfflinePacksDetails", targetDoc);
  sharePacksDetailsEl?.setAttribute?.("data-vault-unified", "true");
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
    const quineBtnEl = getEl("btnShareQuine", targetDoc);
    if (quineBtnEl && typeof quineBtnEl.setAttribute === "function") {
      quineBtnEl.setAttribute("data-quine-download", "true");
      quineBtnEl.setAttribute("data-quine-ready", "on-demand");
      quineBtnEl.textContent = isEn
        ? "Export portable HTML copy (USB / Bluetooth)"
        : "Exportar copia HTML portable (USB / Bluetooth)";
    }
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
    packsPanel.innerHTML = `${workBannerHtml}<div class="mostrador-offline-packs" data-lang="${escapeHtml(activeLang)}" data-active-work="${escapeHtml(workCtx.activeWork)}" data-pack-mode="${packMode}" data-quine-filename="${escapeHtml(quineFilename)}">${ecoMeshCardHtml}</div>${authCardForDossiers ? "" : proDossiersHtml}`;

    const ensureShareChildHost = (hostId) => {
      const existing = getEl(hostId, targetDoc);
      if (existing) return existing;
      const ownerSheet = hostId === "shareOpenGraphCardPanel" || hostId === "stationeryCardPanel"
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

    if (shareBtnId === "btnShareQuine") {
      const packBytes = await resolvePackBytesForVault(packLang, dataLayer);
      const playerWasm =
        dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") ||
        (typeof dataLayer?.loadWasmModule === "function" ? await dataLayer.loadWasmModule("ekovoz_player_wasm") : null);
      const quinePayload = await buildFullCorpusDeflateQuineHtml(packLang, "Ekovoz Offline Quine", {
        packBytes,
        parseEkpackContainerJs,
        decodeRfc8878RawZstdFrameJs,
        playerWasm: playerWasm?.exports ? playerWasm : null,
        liveOverlays: state.liveCascadeOverlays || null,
        fallbackChapterDoc: {
          book: state.book || "GEN",
          chapter: state.chapter || 1,
          verses: state.lastNavResult?.chapter?.verses || {},
        },
      });
      const quineUrl =
        typeof Blob === "function" && typeof URL !== "undefined" && typeof URL.createObjectURL === "function"
          ? URL.createObjectURL(new Blob([quinePayload], { type: "text/html;charset=utf-8" }))
          : `data:text/html;charset=utf-8,${encodeURIComponent(quinePayload)}`;
      const safeQuineName = resolveSafeDownloadFilename(state, { kind: "quine_html", lang: packLang });
      if (typeof targetDoc?.createElement === "function" && typeof quineUrl === "string" && quineUrl.startsWith("blob:")) {
        const dlLink = targetDoc.createElement("a");
        dlLink.href = quineUrl;
        dlLink.download = safeQuineName;
        dlLink.click?.();
      }
      const quineReceiptEl = ensureInlineReceiptEl("shareQuineReceiptStatus", "btnShareQuine");
      if (quineReceiptEl) {
        const bookCountMatch = quinePayload.match(/data-(?:book-count|quine-books)="(\d+)"/);
        const quineBookCount = bookCountMatch ? Number(bookCountMatch[1]) : 1;
        quineReceiptEl.setAttribute("data-audit-action", "share-quine");
        quineReceiptEl.setAttribute("data-book-count", String(quineBookCount));
        quineReceiptEl.innerHTML =
          `<div class="audit-receipt" data-action="share-quine" data-quine-lang="${escapeHtml(packLang)}" data-quine-bytes="${quinePayload.length}" data-book-count="${quineBookCount}" data-kleene-quine="true">` +
          `${svgIcon("check", { size: 14 })} <strong>Paquete Offline Listo (${escapeHtml(packLang.toUpperCase())}):</strong> ` +
          `<a href="${escapeHtml(quineUrl)}" download="${escapeHtml(safeQuineName)}">Descargar ${escapeHtml(safeQuineName)}</a> ` +
          `(${quinePayload.length} B · ${quineBookCount} ${quineBookCount === 1 ? "libro" : "libros"} · 100% offline).</div>`;
      }
    } else if (shareBtnId === "btnCopyDirectShareLink") {
      const shareUrl = serializeMostradorRouteQuery(state);
      globalThis.navigator?.clipboard?.writeText?.(shareUrl)?.catch?.(() => { });
      const linkReceiptEl = ensureInlineReceiptEl("shareCardDirectLinkReceipt", "btnCopyDirectShareLink");
      if (linkReceiptEl) {
        linkReceiptEl.setAttribute("data-audit-action", "copy-link");
        linkReceiptEl.innerHTML = `<div class="audit-receipt" data-action="copy-link" data-share-url="${escapeHtml(shareUrl)}">${svgIcon("link", { size: 14 })} <strong>Enlace directo copiado:</strong> <code>${escapeHtml(shareUrl)}</code></div>`;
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

  for (const shareBtnId of ["btnShareQuine", "btnCopyDirectShareLink", "btnVerifyEd25519Signature"]) {
    const sBtn = getEl(shareBtnId, targetDoc);
    sBtn?.addEventListener?.("click", async () => {
      sBtn.setAttribute("data-last-invoked", shareBtnId);
      await executeGaveta4Action(shareBtnId);
    });
  }

  return executeGaveta4Action;
}
