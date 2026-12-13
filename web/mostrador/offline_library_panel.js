// ============================================================================
// web/mostrador/offline_library_panel.js — Subpanel de Bóveda Offline,
// Fuentes Zstd, IndexedDB .ekpack, Opt-In SW y Quine/Sneakernet (`SLICE-H17A-12`).
// ============================================================================

import { escapeHtml } from "./bridge_and_chapter.js";
import {
  findDirectSimplexForLang,
  hydrateReactiveMirrorAndOoniContext,
  listRegionalDiasporaZips,
} from "./distribution_and_ooni_client.js";
import {
  SEED_FONTS_FALLBACK_BYTES,
  SEED_FONTS_FALLBACK_COUNT,
  formatFontsSummaryLabel,
} from "./catalog_counts_ssot.js";
import { mountOfflineFontNoticeWithLocalImporter, summarizeOfflineFontsVaultCatalog } from "./offline_font_bundle.js";
import {
  SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
  commitVerifiedPackToIndexedDb,
  exportBundleAsFile,
  importBundleFromFile,
  listPacksFromIndexedDbAsync,
  loadPackFromIndexedDb,
  parseEkpackPreamble32Js,
  savePackToIndexedDb,
  triggerOptInOfflinePackDownload,
} from "./offline_mesh.js";

export function selectBimodalAirgapChannel(payloadByteLength) {
  const bytes = Math.max(0, Number(payloadByteLength) || 0);
  return {
    mode: "file-or-quine-html",
    opticalProfile: "file-or-quine-html",
    payloadBytes: bytes,
    transferSeconds: Number((bytes / 50000).toFixed(2)),
  };
}

export function mountOfflineFontVaultSubpanel({
  ensureShareChildHost,
  state,
  dataLayer,
  packsPanel,
  targetDoc,
  getEl,
  isEn,
  hydrateShareAndAuditDrawer,
} = {}) {
  if (!state._fontsZstManifestRequested && typeof dataLayer?.loadJson === "function") {
    state._fontsZstManifestRequested = true;
    Promise.resolve(dataLayer.loadJson("data/fonts_zst_manifest.json"))
      .then((fontsManifest) => {
        if (fontsManifest) {
          state.fontsZstManifest = fontsManifest;
          if (typeof hydrateShareAndAuditDrawer === "function" && packsPanel.isConnected !== false) {
            hydrateShareAndAuditDrawer(targetDoc);
          }
        }
      })
      .catch(() => { });
  }

  const fontVaultHost = ensureShareChildHost("editorialFontPackVaultPanel");
  if (!fontVaultHost) return;
  const fm = state.fontsZstManifest || null;
  const fontSummary = summarizeOfflineFontsVaultCatalog(fm);
  const effectiveFontCount = Number(fontSummary.totalFonts || fm?.total_fonts || SEED_FONTS_FALLBACK_COUNT);
  const rawFontBytes = Number(fm?.total_raw_bytes) || 12175164;
  const zstFontBytes = Number(fm?.tier0_offline_bundle_bytes || fm?.total_zst_bytes || SEED_FONTS_FALLBACK_BYTES);
  const zstFontMb = (zstFontBytes / (1024 * 1024)).toFixed(2);
  const zstSavedPct = Math.max(1, Math.round((1 - zstFontBytes / rawFontBytes) * 100));
  const fontsHeadingLabel = formatFontsSummaryLabel(
    { fontsCount: effectiveFontCount, fontsBytes: zstFontBytes },
    state.uiLocale || "es",
  );
  // Cero sondas automáticas de red/OONI al abrir la gaveta (`SLICE-HIG17B-08`, Censored Planet 2020):
  // únicamente bajo clic explícito del usuario en `#btnCheckMirrorAvailability`.
  const diasporaZips = listRegionalDiasporaZips(state?.distributionMirrors).slice(0, 2);
  const ooniStatus = String(state?.ooniSeStatus || "").trim();
  const empiricalRegime = String(state?.empiricalRegime || "R1").trim().toUpperCase();
  const activeWorkNow = String(state?.activeWork || "biblia").trim().toLowerCase();
  const showOoniDiag =
    activeWorkNow !== "evangelios" &&
    Boolean(ooniStatus) &&
    ooniStatus !== "uncertain_no_sample" &&
    (empiricalRegime !== "R1" || Boolean(state?.preferLocalMirror));
  const ooniBadge = showOoniDiag
    ? `<span class="uls-badge" data-ooni-status="${escapeHtml(ooniStatus)}">${escapeHtml(empiricalRegime)} · ${isEn ? (state.preferLocalMirror ? "Local mirror preferred" : "Direct access available") : (state.preferLocalMirror ? "Espejo local preferido" : "Acceso directo disponible")}</span>`
    : "";
  const diasporaHtml = diasporaZips.length > 0
    ? diasporaZips
        .map((z) => {
          const zUrl = String(z?.release_url || z?.archive_url || z?.url || "").trim();
          const zLabel = String(z?.region || z?.name || z?.filename || "ZIP").trim();
          return zUrl
            ? `<a class="uls-chip ek-mt-xs" href="${escapeHtml(zUrl)}" target="_blank" rel="noopener">${escapeHtml(zLabel)}</a>`
            : "";
        })
        .filter(Boolean)
        .join("")
    : "";
  fontVaultHost.innerHTML =
    `<div id="ekfontsVaultSummaryCard" class="ekfonts-vault-summary-card" data-ekfonts-bundle="${escapeHtml(fontSummary.bundleFile)}" data-fonts-count="${fontSummary.totalFonts}" data-zst-saved-pct="${zstSavedPct}">` +
    `<div class="photocopy-header-row">` +
    `<strong>${isEn ? "Offline Typography Pack" : "Paquete tipográfico sin conexión"} (${escapeHtml(fontsHeadingLabel)})</strong>` +
    `<span class="uls-badge" data-zst-savings-badge="true">${isEn ? "Compressed" : "Comprimido"} −${zstSavedPct}% (${zstFontMb} MB)</span>` +
    `<span class="uls-badge" data-license-clarity="true">${isEn ? "Engine: CC0 · Editions: per-pack SPDX (e.g. CC-BY-SA-4.0)" : "Motor: CC0 · Textos: licencia por edición (ej. CC-BY-SA-4.0)"}</span>` +
    `<a class="uls-chip ekfonts-download-chip" href="${escapeHtml(fontSummary.bundleUrl)}" download="${escapeHtml(fontSummary.bundleFile)}" data-tech-key="${escapeHtml(fontSummary.bundleFile)}" data-ekfonts-bundle-url="${escapeHtml(fontSummary.bundleUrl)}">${isEn ? "Download typography pack" : "Descargar paquete tipográfico"} (${effectiveFontCount})</a>` +
    `</div>` +
    `<div id="shareOfflineFontImporterHost"></div>` +
    `</div>` +
    `<section id="offlineSimplexAndDiasporaZipsSummary" class="ek-card-muted ek-mt-xs" data-offline-package-tiers="true">` +
    `<div class="ek-row-wrap"><strong class="ek-title-sm">${isEn ? "Quick offline downloads" : "Descargas rápidas sin conexión"}</strong> ${ooniBadge}</div>` +
    `<p class="ek-meta ek-m-0">${isEn
      ? `Gospel of John (≤ 2.5 MB, ${escapeHtml(String(state?.lang || "es").toUpperCase())}) · 7 regional ZIPs · ${effectiveFontCount} offline fonts`
      : `Evangelio de Juan (≤ 2.5 MB, ${escapeHtml(String(state?.lang || "es").toUpperCase())}) · 7 ZIPs regionales · ${effectiveFontCount} fuentes sin conexión`}</p>` +
    `<div class="ek-row-wrap ek-mt-xs"><button type="button" id="btnCheckMirrorAvailability" class="uls-chip">${isEn ? "Check mirror status" : "Verificar espejos"}</button></div>` +
    (state?.distributionMirrors?.direct_simplex_pdfs
      ? (() => {
        const sHit = findDirectSimplexForLang(state.distributionMirrors, state.lang || "es");
        return sHit?.release_url
          ? `<div class="ek-row-wrap ek-mt-xs"><a class="uls-chip" href="${escapeHtml(sHit.release_url)}" target="_blank" rel="noopener">${isEn ? "Download Gospel of John (≤ 2.5 MB)" : "Descargar Evangelio de Juan (≤ 2.5 MB)"}</a>${diasporaHtml}</div>`
          : (diasporaHtml ? `<div class="ek-row-wrap ek-mt-xs">${diasporaHtml}</div>` : "");
      })()
      : (diasporaHtml ? `<div class="ek-row-wrap ek-mt-xs">${diasporaHtml}</div>` : "")) +
    `</section>`;
  const checkMirrorBtn = getEl("btnCheckMirrorAvailability", targetDoc);
  if (checkMirrorBtn && typeof checkMirrorBtn.addEventListener === "function" && !checkMirrorBtn._mirrorCheckBound) {
    checkMirrorBtn._mirrorCheckBound = true;
    checkMirrorBtn.addEventListener("click", async () => {
      await hydrateReactiveMirrorAndOoniContext({
        state,
        countryCode: state.countryIso2 || "",
        userInitiated: true,
      }).catch(() => { });
      if (typeof hydrateShareAndAuditDrawer === "function" && packsPanel?.isConnected !== false) {
        hydrateShareAndAuditDrawer(targetDoc);
      }
    });
  }
  const importerHost = getEl("shareOfflineFontImporterHost", targetDoc);
  if (importerHost) {
    mountOfflineFontNoticeWithLocalImporter(
      importerHost,
      {
        targetFontFile: "CharisSIL-Regular.ttf",
        fontsManifest: fontSummary.fonts,
      },
      {
        targetDoc,
        onImported: () => hydrateShareAndAuditDrawer?.(targetDoc),
      },
    );
  }
}

export function bindOfflineVaultAndSneakernetControls({
  ctx,
  state,
  dataLayer,
  targetDoc,
  getEl,
  packLang,
  resolvePackBytesForVault,
  resolveSignedPackReceipt,
  hydrateShareAndAuditDrawer,
} = {}) {
  const installEcoBtn = getEl("btnInstallEcoPackOffline", targetDoc);
  if (installEcoBtn && typeof installEcoBtn.addEventListener === "function" && !installEcoBtn._ecoInstallBound) {
    installEcoBtn._ecoInstallBound = true;
    installEcoBtn.addEventListener("click", async () => {
      const packBytes = await resolvePackBytesForVault(packLang, dataLayer);
      if (packBytes && packBytes.byteLength >= 32) {
        const playerWasm = dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") || null;
        const packReceipt = resolveSignedPackReceipt(packLang, state, dataLayer);
        await commitVerifiedPackToIndexedDb(
          {
            lang: packLang,
            packBytes,
            expectedCrc32: packReceipt?.crc32Hex || "",
            expectedSha256: packReceipt?.ekpackSha256 || packReceipt?.sha256 || "",
          },
          SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
          playerWasm,
        );
      }
      hydrateShareAndAuditDrawer?.(targetDoc);
    });
  }

  const optInSwBtn = getEl("btnOfflineOptInSwDownload", targetDoc);
  if (optInSwBtn && typeof optInSwBtn.addEventListener === "function" && !optInSwBtn._optInSwBound) {
    optInSwBtn._optInSwBound = true;
    optInSwBtn.addEventListener("click", async () => {
      const swRes = await triggerOptInOfflinePackDownload({
        uiLocale: state.uiLocale || "es",
        lang: packLang,
        books: [state.book || "GEN", "PSA", "MAT", "JHN", "ROM"],
      });
      const packBytes = await resolvePackBytesForVault(packLang, dataLayer);
      let saved = await loadPackFromIndexedDb(packLang);
      if (packBytes && packBytes.byteLength >= 32) {
        const packReceipt = resolveSignedPackReceipt(packLang, state, dataLayer);
        saved = await savePackToIndexedDb(packLang, {
          packBytes,
          expectedCrc32: packReceipt?.crc32Hex || "",
          expectedSha256: packReceipt?.ekpackSha256 || packReceipt?.sha256 || "",
        });
      }
      const allPacks = await listPacksFromIndexedDbAsync({ force: true });
      state._hydratedVaultPacks = Array.isArray(allPacks) ? allPacks : [];
      state._vaultShareHydratedOnce = true;
      const vaultEl = getEl("offlineIndexedDbVaultStatus", targetDoc);
      if (vaultEl) {
        vaultEl.setAttribute("data-vault-packs-count", String(allPacks.length));
        vaultEl.textContent = `Guardado en este dispositivo (${allPacks.length}): ${allPacks.map((p) => p.lang).join(", ")}`;
      }
      const statusPanel = getEl("editorialAuditStatusPanel", targetDoc);
      if (statusPanel) {
        statusPanel.classList?.add("is-visible");
        statusPanel.setAttribute?.("data-status-visible", "true");
        statusPanel.textContent = `Copia sin conexión guardada (${saved?.file || `${packLang}.ekpack`})`;
      }
    });
  }

  const listVaultBtn = getEl("btnOfflineListIndexedDbPacks", targetDoc);
  if (listVaultBtn && typeof listVaultBtn.addEventListener === "function" && !listVaultBtn._listVaultBound) {
    listVaultBtn._listVaultBound = true;
    listVaultBtn.addEventListener("click", async () => {
      let loaded = await loadPackFromIndexedDb(packLang);
      if (!loaded) {
        const packBytes = await resolvePackBytesForVault(packLang, dataLayer);
        if (packBytes && packBytes.byteLength >= 32) {
          const packReceipt = resolveSignedPackReceipt(packLang, state, dataLayer);
          loaded = await commitVerifiedPackToIndexedDb({
            lang: packLang,
            packBytes,
            expectedCrc32: packReceipt?.crc32Hex || "",
            expectedSha256: packReceipt?.ekpackSha256 || packReceipt?.sha256 || "",
          });
        }
      }
      const allPacks = await listPacksFromIndexedDbAsync({ force: true });
      state._hydratedVaultPacks = Array.isArray(allPacks) ? allPacks : [];
      state._vaultShareHydratedOnce = true;
      const vaultEl = getEl("offlineIndexedDbVaultStatus", targetDoc);
      if (vaultEl) {
        vaultEl.setAttribute("data-vault-packs-count", String(allPacks.length));
        vaultEl.textContent = `Guardado en este dispositivo (${allPacks.length}): ${allPacks.map((p) => p.lang).join(", ")}`;
      }
      const statusPanel = getEl("editorialAuditStatusPanel", targetDoc);
      if (statusPanel) {
        statusPanel.classList?.add("is-visible");
        statusPanel.setAttribute?.("data-status-visible", "true");
        statusPanel.textContent = `Edición sin conexión disponible (${allPacks.length}): ${loaded?.file || `${packLang}.ekpack`}`;
      }
    });
  }

  const exportSneakernetBtn = getEl("btnExportSneakernetBundle", targetDoc);
  if (exportSneakernetBtn && typeof exportSneakernetBtn.addEventListener === "function" && !exportSneakernetBtn._sneakernetExpBound) {
    exportSneakernetBtn._sneakernetExpBound = true;
    exportSneakernetBtn.addEventListener("click", async () => {
      const packBytes = await resolvePackBytesForVault(packLang, dataLayer);
      if (!(packBytes instanceof Uint8Array) || packBytes.byteLength < 32) {
        exportSneakernetBtn.setAttribute("data-sneakernet-error", "missing-pack-bytes");
        const statusPanel = getEl("editorialAuditStatusPanel", targetDoc);
        if (statusPanel) {
          statusPanel.classList?.add("is-visible");
          statusPanel.setAttribute?.("data-status-visible", "true");
          statusPanel.textContent = `No hay paquete ${packLang}.ekpack guardado todavía para exportar.`;
        }
        return;
      }
      const channel = selectBimodalAirgapChannel(packBytes.byteLength);
      const jsonBundle = exportBundleAsFile({ lang: packLang, packBytes });
      state.lastExportedSneakernetBundle = jsonBundle;
      exportSneakernetBtn.setAttribute("data-exported-bytes", String(jsonBundle.length));
      exportSneakernetBtn.setAttribute("data-airgap-channel", channel.mode);
      let sharedViaOs = false;
      if (
        packBytes &&
        typeof navigator !== "undefined" &&
        typeof navigator.share === "function" &&
        typeof File === "function"
      ) {
        const shareFile = new File([packBytes], `${packLang}.ekpack`, {
          type: "application/octet-stream",
        });
        if (!navigator.canShare || navigator.canShare({ files: [shareFile] })) {
          sharedViaOs = true;
          navigator.share({ files: [shareFile], title: `Ekovoz ${packLang}.ekpack` }).catch(() => { });
        }
      }
      if (
        !sharedViaOs &&
        typeof targetDoc?.createElement === "function" &&
        typeof Blob === "function" &&
        typeof URL !== "undefined" &&
        typeof URL.createObjectURL === "function"
      ) {
        const dlBlob = new Blob([jsonBundle], { type: "application/json;charset=utf-8" });
        const dlUrl = URL.createObjectURL(dlBlob);
        const anchor = targetDoc.createElement("a");
        anchor.href = dlUrl;
        anchor.download = `${packLang}.sneakernet.json`;
        if (typeof anchor.click === "function") anchor.click();
        if (typeof URL.revokeObjectURL === "function") {
          setTimeout(() => URL.revokeObjectURL(dlUrl), 1000);
        }
      }
    });
  }

  const importSneakernetInput = getEl("inputImportSneakernetBundle", targetDoc);
  if (importSneakernetInput && typeof importSneakernetInput.addEventListener === "function" && !importSneakernetInput._sneakernetImpBound) {
    importSneakernetInput._sneakernetImpBound = true;
    importSneakernetInput.addEventListener("change", async (evt) => {
      const commitBundleText = async (rawText) => {
        const imported = importBundleFromFile(rawText);
        const candidateBin =
          imported.payloadBytes instanceof Uint8Array && imported.payloadBytes.byteLength >= 32
            ? imported.payloadBytes
            : null;
        if (!imported.valid || !candidateBin || !parseEkpackPreamble32Js(candidateBin)) return null;
        const playerWasm = dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") || null;
        return commitVerifiedPackToIndexedDb(
          {
            lang: imported.lang || packLang,
            packBytes: candidateBin,
            expectedCrc32: imported.crc32Hex || "",
            expectedSha256: imported.sha256 || "",
          },
          SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
          playerWasm,
        );
      };
      const selectedFile = evt?.target?.files?.[0] || importSneakernetInput.files?.[0] || null;
      if (selectedFile && typeof selectedFile.arrayBuffer === "function") {
        const fileBytes = new Uint8Array(await selectedFile.arrayBuffer());
        if (parseEkpackPreamble32Js(fileBytes)) {
          const nameStem = String(selectedFile.name || `${packLang}.ekpack`).replace(/\.ekpack$/i, "").trim() || packLang;
          const playerWasm = dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") || null;
          const fileReceipt = resolveSignedPackReceipt(nameStem, state, dataLayer);
          const committed = await commitVerifiedPackToIndexedDb(
            {
              lang: nameStem,
              packBytes: fileBytes,
              expectedCrc32: fileReceipt?.crc32Hex || "",
              expectedSha256: fileReceipt?.ekpackSha256 || fileReceipt?.sha256 || "",
            },
            SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
            playerWasm,
          );
          importSneakernetInput.setAttribute("data-imported-valid", String(Boolean(committed.verified)));
          importSneakernetInput.setAttribute("data-imported-lang", committed.lang);
          await ctx.navigate?.({ lang: committed.lang }, targetDoc);
          return;
        }
        const committed = await commitBundleText(new TextDecoder("utf-8").decode(fileBytes));
        const verifiedOk = Boolean(committed?.verified);
        importSneakernetInput.setAttribute("data-imported-valid", String(verifiedOk));
        if (verifiedOk) await ctx.navigate?.({ lang: committed.lang || packLang }, targetDoc);
        return;
      }
      if (state.lastExportedSneakernetBundle) {
        const committed = await commitBundleText(state.lastExportedSneakernetBundle);
        if (committed) {
          importSneakernetInput.setAttribute("data-imported-valid", String(Boolean(committed.verified)));
          return;
        }
      }
      importSneakernetInput.setAttribute("data-imported-valid", "false");
    });
  }
}
