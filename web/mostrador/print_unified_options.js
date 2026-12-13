// ============================================================================
// web/mostrador/print_unified_options.js — Bloque unificado de Accesibilidad,
// Fotocopia legible (3ª generación) y Entrega Segura (Sigilo) (`SLICE-V3HIG-05`).
// ============================================================================

import { escapeHtml } from "./bridge_and_chapter.js";
import { bindSurfaceActions, patchStoreState } from "./dom_patch.js";
import { CANONICAL_14_PLUS_2_EDITIONS_CATALOG, simulateThirdGenPhotocopySauvola } from "./dosis.js";
import { summarizeOfflineFontsVaultCatalog } from "./offline_font_bundle.js";
import { svgIcon } from "./svg_icons.js";
import {
  bindPagedMediaPrintButton,
  formatPhotocopyPassageScopeNote,
  resolveUnifiedSauvolaState,
} from "./print_work_and_photocopy.js";
import {
  formatPhotocopySimBadgeText,
  renderPhotocopyResilienceAndSocialCardHtml,
  simulateKanungoSauvolaGeneration,
} from "./social_and_photocopy_cards.js";
import { buildClassCStealthSpec, isStealthFilenameActive, resolveSafeDownloadFilename } from "./stealth_filename.js";

/**
 * Conecta modo privado (sigilo Clase-C) y botón de impresión directa desde navegador (`SLICE-V3HIG-05` + `SLICE-EKO-HIG10-07`).
 */
export function bindStealthAndPagedMediaControls({
  ctx,
  state,
  targetDoc,
  getEl,
  stealthBlkNum,
  buildCssPagedMediaPrintHtml,
  renderPrintDrawerPanelsSyncInDrawer,
} = {}) {
  const stealthActive = isStealthFilenameActive(state);
  const uiLocale = state?.uiLocale || "es";
  const isClassCRegion = Boolean(stealthActive && !state.stealthMode);
  const chkStealth = getEl("chkStealthPackMode", targetDoc);
  if (chkStealth) {
    chkStealth.checked = Boolean(stealthActive);
    chkStealth.setAttribute?.("data-action", "toggle-stealth-mode");
    chkStealth.setAttribute?.("data-stealth-first-class", "true");
    chkStealth.setAttribute?.("data-class-c-locked", isClassCRegion ? "true" : "false");
    chkStealth.closest?.("label.hig-toggle-row")?.setAttribute?.("data-ergos-fitts-min", "48");
    bindSurfaceActions(chkStealth, {
      "toggle-stealth-mode": (ev) => {
        const nextStealth = Boolean(ev?.target?.checked ?? chkStealth.checked);
        const classCActive = isStealthFilenameActive({ ...state, stealthMode: false, stealthClassCUnlocked: false });
        if (classCActive && !nextStealth) {
          const confirmFn = targetDoc?.defaultView?.confirm || globalThis?.confirm;
          const promptText = String(uiLocale).toLowerCase().startsWith("en")
            ? "Protective stealth naming is enabled automatically for this language/region. Disable discreet filenames?"
            : "El modo discreto se activa automáticamente por seguridad en esta lengua/región. ¿Deseas desactivar los nombres neutrales?";
          if (typeof confirmFn === "function" && !confirmFn(promptText)) {
            chkStealth.checked = true;
            return;
          }
          patchStoreState(ctx, { stealthMode: false, stealthClassCUnlocked: true }, "stealth");
        } else {
          patchStoreState(ctx, { stealthMode: nextStealth, stealthClassCUnlocked: false }, "stealth");
        }
        const effectiveNow = isStealthFilenameActive(ctx?.store?.getState?.() || state);
        targetDoc?.documentElement?.setAttribute?.("data-stealth-mode", effectiveNow ? "true" : "false");
        renderPrintDrawerPanelsSyncInDrawer?.(ctx);
      },
    }, { scope: "print-stealth", events: ["change"] });
  }
  const receiptHost = getEl("stealthClassCReceiptHost", targetDoc);
  if (receiptHost) {
    if (stealthActive) {
      const spec = buildClassCStealthSpec({ blockNumber: stealthBlkNum, uiLocale, kind: "dosis1" });
      const receipt = spec.verifyCleanReceipt(spec.sanitizePdfMeta());
      state.lastStealthClassCReceipt = receipt;
      receiptHost.hidden = false;
      receiptHost.removeAttribute?.("hidden");
      receiptHost.setAttribute?.("data-class-c-verified", String(receipt.verified));
      receiptHost.textContent = state.lastStealthClassCReceipt?.label || receipt.label;
    } else {
      state.lastStealthClassCReceipt = null;
      receiptHost.hidden = true;
      receiptHost.setAttribute?.("hidden", "");
      receiptHost.removeAttribute?.("data-class-c-verified");
      receiptHost.textContent = "";
    }
  }
  if (stealthActive) {
    for (const [lid, kind] of [
      ["linkDose2BlockPdf", "dosis2"],
      ["linkDose3FullBiblePdf", "dosis3"],
    ]) {
      const lEl = getEl(lid, targetDoc);
      if (lEl) {
        lEl.setAttribute?.("download", resolveSafeDownloadFilename(state, { kind, blockNumber: stealthBlkNum }));
        lEl.setAttribute?.("data-stealth-mode", "true");
      }
    }
  }
  bindPagedMediaPrintButton({
    state,
    targetDoc,
    getEl,
    buildCssPagedMediaPrintHtml,
    stealthBlkNum,
  });
  renderAndBindContextualTypographyAndFontsVault({
    state,
    targetDoc,
    getEl,
    summarizeOfflineFontsVaultCatalog,
    renderPrintDrawerPanelsSyncInDrawer: () => renderPrintDrawerPanelsSyncInDrawer?.(ctx),
  });
}

/**
 * Proyecta opciones tipográficas contextuales (`Furigana`/`Kinsoku` en japonés, `ZWSP` en tai/jemer/lao/birmano)
 * y el resumen in-situ de la bóveda offline de 34 fuentes `.ttf.zst` dentro de `2. Imprimir`.
 */
export function renderAndBindContextualTypographyAndFontsVault({
  state,
  targetDoc,
  getEl,
  summarizeOfflineFontsVaultCatalog,
  renderPrintDrawerPanelsSyncInDrawer,
} = {}) {
  const isEn = String(state?.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanLang = String(state?.effectiveCorpusLang || state?.lang || "es").trim().toLowerCase();
  const isJpan = cleanLang === "ja" || cleanLang.startsWith("ja-");
  const isZwspScript = /^(th|lo|km|my)(?:-|$)/.test(cleanLang);

  const scriptHost = typeof getEl === "function" ? getEl("printScriptTypographyHost", targetDoc) : null;
  if (scriptHost) {
    if (isJpan || isZwspScript) {
      scriptHost.hidden = false;
      scriptHost.removeAttribute?.("hidden");
      const chips = [];
      if (isJpan) {
        chips.push(
          `<label class="hig-toggle-row"><input type="checkbox" id="chkScriptFurigana" class="hig-switch"${state?.printFurigana !== false ? " checked" : ""}><span>${isEn ? "Ruby Furigana annotations" : "Guía fonética Furigana (Ruby)"}</span></label>`,
          `<label class="hig-toggle-row"><input type="checkbox" id="chkScriptKinsoku" class="hig-switch"${state?.printKinsoku !== false ? " checked" : ""}><span>${isEn ? "Kinsoku line-break rules" : "Reglas de corte Kinsoku"}</span></label>`,
        );
      }
      if (isZwspScript) {
        chips.push(
          `<label class="hig-toggle-row"><input type="checkbox" id="chkScriptZwsp" class="hig-switch"${state?.printZwsp !== false ? " checked" : ""}><span>${isEn ? "Syllable ZWSP word breaks" : "Cortes de sílaba ZWSP sin espacios"}</span></label>`,
        );
      }
      scriptHost.innerHTML = `<div class="ek-row-wrap" data-script-typography="true">${chips.join("")}</div>`;
      const bindToggle = (id, key) => {
        const el = typeof getEl === "function" ? getEl(id, targetDoc) : null;
        if (el && typeof el.addEventListener === "function" && !el._boundScriptOpt) {
          el._boundScriptOpt = true;
          el.addEventListener("change", (ev) => {
            const val = Boolean(ev?.target?.checked);
            if (state) {
              if (key === "printFurigana") state.printFurigana = val;
              else if (key === "printKinsoku") state.printKinsoku = val;
              else if (key === "printZwsp") state.printZwsp = val;
            }
            renderPrintDrawerPanelsSyncInDrawer?.();
          });
        }
      };
      bindToggle("chkScriptFurigana", "printFurigana");
      bindToggle("chkScriptKinsoku", "printKinsoku");
      bindToggle("chkScriptZwsp", "printZwsp");
    } else {
      scriptHost.hidden = true;
      scriptHost.setAttribute?.("hidden", "");
      scriptHost.innerHTML = "";
    }
  }

  const vaultHost = typeof getEl === "function" ? getEl("printFontsVaultHost", targetDoc) : null;
  if (vaultHost && typeof summarizeOfflineFontsVaultCatalog === "function") {
    const summary = summarizeOfflineFontsVaultCatalog(state?.fontsZstManifest || { fonts: [] });
    const countFonts = summary.totalFonts > 0 ? summary.totalFonts : 34;
    vaultHost.setAttribute?.("data-fonts-vault-count", String(countFonts));
    vaultHost.innerHTML =
      `<div class="ek-row-between ek-card-muted ek-mt-xs">` +
      `<span class="ek-meta">${isEn ? `${countFonts} scripts ready for offline PDF` : `${countFonts} escrituras listas para impresión PDF`}</span>` +
      `<button type="button" id="btnPrintFontsOpenVault" class="uls-chip" data-open-vault-tab="offline">${svgIcon("offline", { size: 14 })} ${isEn ? "Offline Library" : "Biblioteca sin conexión"}</button>` +
      `</div>`;
    const vaultBtn = typeof getEl === "function" ? getEl("btnPrintFontsOpenVault", targetDoc) : null;
    if (vaultBtn && typeof vaultBtn.addEventListener === "function" && !vaultBtn._vaultLinkBound) {
      vaultBtn._vaultLinkBound = true;
      vaultBtn.addEventListener("click", () => {
        if (typeof ctx?.transitionSheet === "function") {
          ctx.transitionSheet("offline", targetDoc, { fromUser: true, mode: "open" });
        } else {
          getEl("btnOpenOfflineLibrarySheet", targetDoc)?.click?.();
        }
      });
    }
  }
}

export function renderUnified13Plus2SelectorHtml({
  state = {},
  activeProfileId = "02_2col_pastoral",
  archiveFullEditions = null,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const curId = String(activeProfileId || state?.activePrintProfileId || "02_2col_pastoral");
  const items = Array.isArray(CANONICAL_14_PLUS_2_EDITIONS_CATALOG)
    ? CANONICAL_14_PLUS_2_EDITIONS_CATALOG
    : [];
  const opts = items.map((ed) => {
    const sel = ed.id === curId ? " selected" : "";
    const title = isEn ? (ed.labelEn || ed.label || ed.id) : (ed.label || ed.id);
    return `<option value="${escapeHtml(ed.id)}"${sel}>${escapeHtml(title)}</option>`;
  }).join("");
  const archiveCount = Number(archiveFullEditions?.total_editions || archiveFullEditions?.items?.length || 0);
  const archiveNote = archiveCount > 0
    ? ` · Archive.org (${archiveCount})`
    : " · Archive.org";
  return (
    `<div id="printUnified13Plus2Card" class="ek-stack-xs ek-mt-xs" data-print-catalog-unified="13+2">` +
    `<label class="ek-label-sm" for="printEdition13Plus2Select">${svgIcon("sliders", { size: 14 })} ${isEn ? "Edition format (13 web + 2 field kits · Interlinear)" : "Formato editorial (13 web + 2 campo · Interlineal)"}</label>` +
    `<select id="printEdition13Plus2Select" class="ek-select-compact">${opts}</select>` +
    `<p id="printBrailleWebFallbackNote" class="ek-meta ek-m-0" data-braille-redirect="13_contraste_extremo_baja_vision" data-profile-id="13_baja_vision_18pt">` +
    `${isEn
      ? `High-visibility 18 pt high-contrast layout ready for web print${archiveNote}`
      : `Alta visibilidad: diseño web en 18 pt y alto contraste${archiveNote}`}</p>` +
    `</div>`
  );
}

export function mountUnified13Plus2ControlsInDrawer({
  state,
  targetDoc,
  getEl,
  hydratePrintDrawerPanels,
  onConfigChanged,
} = {}) {
  const host = typeof getEl === "function" ? getEl("printUnified13Plus2Host", targetDoc) : null;
  if (host) {
    host.innerHTML = renderUnified13Plus2SelectorHtml({
      state,
      activeProfileId: state?.activePrintProfileId || "02_2col_pastoral",
      archiveFullEditions: state?.archiveFullEditions || null,
      uiLocale: state?.uiLocale || "es",
    });
    const sel = getEl("printEdition13Plus2Select", targetDoc);
    if (sel && typeof sel.addEventListener === "function" && !sel._unified13Bound) {
      sel._unified13Bound = true;
      sel.addEventListener("change", async (e) => {
        const nextId = String(e?.target?.value || sel.value || "02_2col_pastoral");
        if (state) state.activePrintProfileId = nextId;
        await hydratePrintDrawerPanels?.(targetDoc);
        onConfigChanged?.();
      });
    }
  }
  const bannerEl = typeof getEl === "function" ? getEl("printActiveWorkBanner", targetDoc) : null;
  if (bannerEl && typeof bannerEl.addEventListener === "function" && !bannerEl._workPrintBound) {
    bannerEl._workPrintBound = true;
    bannerEl.addEventListener("click", (ev) => {
      const toggleBibleBtn = ev?.target?.closest?.("[data-work-print-toggle-bible]");
      if (toggleBibleBtn) {
        if (state) state.showBibleAnchorPrint = !state.showBibleAnchorPrint;
        const nextOpen = Boolean(state?.showBibleAnchorPrint);
        getEl("biblePrintEditionsSheet", targetDoc)?.setAttribute?.("data-show-bible-anchor", nextOpen ? "true" : "false");
        toggleBibleBtn.setAttribute?.("aria-expanded", nextOpen ? "true" : "false");
        return;
      }
      const pBtn = ev?.target?.closest?.("[data-work-print-paper]");
      if (pBtn) {
        const paper = pBtn.getAttribute?.("data-work-print-paper");
        if (paper === "letter" || paper === "a4") {
          if (state) state.paperFormat = paper;
          getEl(paper === "letter" ? "toggleCarta" : "toggleA4", targetDoc)?.click?.();
          onConfigChanged?.();
        }
        return;
      }
      const actBtn = ev?.target?.closest?.("[data-work-print-action]");
      const act = actBtn?.getAttribute?.("data-work-print-action");
      if (act === "felices-sheets") getEl("linkSheets", targetDoc)?.click?.();
      else if (act === "felices-booklet") getEl("linkBooklet", targetDoc)?.click?.();
      else if (act === "evangelios-1n" || act === "evangelios-4n") {
        const paper = state?.paperFormat === "letter" ? "letter" : "a4";
        const modeVal = `${act === "evangelios-4n" ? "4n" : "book"}-${paper}`;
        const hostedHost = getEl("evangeliosHostedPrintSheetHost", targetDoc);
        const modeBtn = hostedHost?.querySelector?.(`[data-eva-set="binding:${modeVal}"]`);
        if (modeBtn) modeBtn.click?.();
        else hostedHost?.querySelector?.('[data-eva-action="run-wasm-pdf"]')?.click?.();
      }
    });
  }
}

/**
 * Renderiza y conecta la simulación de fotocopia legible (hasta 3ª generación) (`SLICE-V3HIG-05`).
 */
export function renderAndBindPhotocopyPanel({
  ctx,
  state,
  targetDoc,
  getEl,
  renderPrintDrawerPanelsSyncInDrawer,
} = {}) {
  const unifiedSauvola = resolveUnifiedSauvolaState(state);
  const simLang = state.effectiveCorpusLang || state.lang || "es";
  const activeVerseForPhotocopy = String(
    state.lastNavResult?.chapter?.verses?.[String(state.verse)] ||
    "En el principio creó Dios los cielos y la tierra.",
  ).slice(0, 140);
  const simLive = simulateKanungoSauvolaGeneration(unifiedSauvola.genIndex, unifiedSauvola.sauvolaK, 300, {
    lang: simLang,
    text: activeVerseForPhotocopy,
    ttfBytes: state.activePrintTtfBytes || null,
  });
  const photocopyBadge = getEl("biblePhotocopySimBadge", targetDoc);
  const graphicsHost = getEl("editorialGraphicsPhotocopyHost", targetDoc);
  if (photocopyBadge) {
    const sim3rd = simulateThirdGenPhotocopySauvola({
      strokePt: (state.fontSizePt || 9.5) >= 9.0 ? 0.85 : 0.75,
      k: simLive.sauvolaK,
      R: 128,
      lang: simLang,
      text: activeVerseForPhotocopy,
      ttfBytes: state.activePrintTtfBytes || null,
    });
    const unifiedDelta = String(simLive.eulerCharacteristicDelta);
    photocopyBadge.textContent = formatPhotocopySimBadgeText(simLive);
    photocopyBadge.setAttribute("data-euler-delta", unifiedDelta);
    photocopyBadge.setAttribute("data-survives-3rd-gen", String(Boolean(simLive.wcagPassAaa && sim3rd.survives3rdGen)));
    photocopyBadge.setAttribute("data-photocopy-gen", String(simLive.genIndex));
    photocopyBadge.setAttribute("data-sauvola-k", String(simLive.sauvolaK));
    photocopyBadge.setAttribute("data-contrast-ratio", String(simLive.contrastLabel));
  }
  if (!graphicsHost) return;
  const scopeNote = formatPhotocopyPassageScopeNote({
    book: state.book,
    chapter: state.chapter,
    verse: state.verse,
    uiLocale: state.uiLocale || "es",
  });
  graphicsHost.innerHTML = `<p id="photocopyActivePassageBadge" class="ek-meta ek-m-0">${escapeHtml(scopeNote)}</p>` + renderPhotocopyResilienceAndSocialCardHtml({
    book: state.book,
    chapter: state.chapter,
    verse: state.verse,
    text: activeVerseForPhotocopy,
    lang: state.lang,
    activeGen: unifiedSauvola.genIndex,
    sauvolaK: unifiedSauvola.sauvolaK,
    uiLocale: state.uiLocale || "es",
    ttfBytes: state.activePrintTtfBytes || null,
    precomputedActiveSim: simLive,
    showHeaderContrastBadge: false,
  });
  if (typeof graphicsHost.addEventListener === "function" && !graphicsHost._photocopyBound) {
    graphicsHost._photocopyBound = true;
    graphicsHost.addEventListener("change", (e) => {
      if (e?.target?.id === "inputPhotocopyGenSlider") {
        state.photocopyGen = Number(e.target.value) || 0;
        renderPrintDrawerPanelsSyncInDrawer?.(ctx);
      }
    });
    graphicsHost.addEventListener("click", (e) => {
      if (e?.target?.id === "btnTogglePhotocopyLevels" || e?.target?.closest?.("#btnTogglePhotocopyLevels")) {
        const panel = getEl("photocopyAdvancedDetails", targetDoc);
        const btn = getEl("btnTogglePhotocopyLevels", targetDoc);
        if (panel) {
          panel.hidden = !panel.hidden;
          btn?.setAttribute?.("aria-expanded", panel.hidden ? "false" : "true");
        }
        return;
      }
      const genBtn = e?.target?.closest
        ? e.target.closest("[data-photocopy-gen]")
        : e?.target?.getAttribute?.("data-photocopy-gen")
          ? e.target
          : null;
      const genAttr = genBtn?.getAttribute?.("data-photocopy-gen");
      if (genAttr !== null && genAttr !== undefined) {
        state.photocopyGen = Number(genAttr) || 0;
        renderPrintDrawerPanelsSyncInDrawer?.(ctx);
      }
    });
  }
  const sauvolaInput = getEl("inputSauvolaK", targetDoc);
  if (sauvolaInput && typeof sauvolaInput.addEventListener === "function" && !sauvolaInput._sauvolaKBound) {
    sauvolaInput._sauvolaKBound = true;
    const onSauvolaChange = (ev) => {
      state.sauvolaK = Number(ev?.target?.value) || 0.25;
      renderPrintDrawerPanelsSyncInDrawer?.(ctx);
    };
    if (!sauvolaInput._sauvolaEventsBound) {
      sauvolaInput._sauvolaEventsBound = true;
      sauvolaInput.addEventListener("input", onSauvolaChange);
      sauvolaInput.addEventListener("change", onSauvolaChange);
    }
  }
}
