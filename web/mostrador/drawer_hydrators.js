// ============================================================================
// web/mostrador/drawer_hydrators.js — Fachada de Costura Limpia ∂(C)=0 para las 4 Gavetas Harel
// Decisiones D1-R41, D3-R41, D4-R41, D8-R41 · Delega a drawer_study.js, drawer_print.js, drawer_workshop.js, drawer_share.js
// ============================================================================

import {
  resolveRegionalPrintDefaults,
  simulateFifthGenPhotocopySauvolaBilateral,
} from "./dosis.js";
import { createLatestSlotRunner } from "./dom_patch.js";
import {
  HAREL_PRINT_SUBTABS,
  formatPhotocopySimBadgeText as formatPhotocopySimBadgeTextImpl,
  hydratePrintDrawerPanelsInDrawer as hydratePrintDrawerPanelsInDrawerImpl,
  renderEditorialGraphicsAndPrintSpecsCard as renderEditorialGraphicsAndPrintSpecsCardImpl,
  renderPhotocopyResilienceAndSocialCardHtml,
  renderPrintDrawerPanelsSyncInDrawer as renderPrintDrawerPanelsSyncInDrawerImpl,
  simulateKanungoSauvolaGeneration,
} from "./drawer_print.js";
import {
  applyStaticChromeTranslations as applyStaticChromeTranslationsImpl,
  HAREL_DOSIS_SUBTABS,
  hydrateShareAndAuditDrawerPanel as hydrateShareAndAuditDrawerPanelImpl,
} from "./drawer_share.js";
import {
  HAREL_STUDY_SUBTABS,
  bindLifeTrailsNavigation,
  hydrateBookNamesSourceBadge,
  hydrateLifeTrailsFromPericopesArtifact,
  hydrateStudyDrawerPanel as hydrateStudyDrawerPanelImpl,
  hydrateWasmManifestStatus,
  mountCardHtmlIntoHost,
  resolvePrimaryStrongForVerse,
  syncActiveStrongInStudyDrawer as syncActiveStrongInStudyDrawerImpl,
} from "./drawer_study.js";
import {
  HAREL_WORKSHOP_SUBTABS,
  bindImproveFormControlsInDrawer,
  hydrateImproveDrawerPanel as hydrateImproveDrawerPanelImpl,
  resolveOverlayEntryForOsis,
  resolveVerseWithOverlay,
} from "./drawer_workshop.js";
import {
  exportBundleAsFile,
  importBundleFromFile,
  listPacksFromIndexedDb,
  loadPackFromIndexedDb,
  savePackToIndexedDb,
} from "./offline_mesh.js";

export {
  HAREL_DOSIS_SUBTABS,
  HAREL_PRINT_SUBTABS,
  HAREL_STUDY_SUBTABS,
  HAREL_WORKSHOP_SUBTABS,
  bindImproveFormControlsInDrawer,
  bindLifeTrailsNavigation,
  createLatestSlotRunner,
  exportBundleAsFile,
  hydrateBookNamesSourceBadge,
  hydrateLifeTrailsFromPericopesArtifact,
  hydrateWasmManifestStatus,
  importBundleFromFile,
  listPacksFromIndexedDb,
  loadPackFromIndexedDb,
  mountCardHtmlIntoHost,
  renderPhotocopyResilienceAndSocialCardHtml,
  resolveOverlayEntryForOsis,
  resolvePrimaryStrongForVerse,
  resolveRegionalPrintDefaults,
  resolveVerseWithOverlay,
  savePackToIndexedDb,
  simulateFifthGenPhotocopySauvolaBilateral,
  simulateKanungoSauvolaGeneration
};

export function formatPhotocopySimBadgeText(simResult = null) {
  return formatPhotocopySimBadgeTextImpl(simResult);
}

export function normalizeRootNotesEntries(rootNotesRaw) {
  if (Array.isArray(rootNotesRaw)) return rootNotesRaw;
  if (rootNotesRaw && typeof rootNotesRaw === "object") {
    const inner = rootNotesRaw.notes || rootNotesRaw.roots || rootNotesRaw;
    return Object.entries(inner)
      .filter(([k, v]) => /^[HG]\d+/i.test(k) && v && typeof v === "object")
      .map(([k, v]) => ({
        strong_id: k.toUpperCase(),
        ref: (Array.isArray(v.verse_refs) && v.verse_refs[0]) || v.ref || "GEN.1.1",
        surface_stp: v.surface_stp || v.lemma_stp || v.gloss_es || k,
        note: v.note || v.rationale_es || v.semantic_note || "",
      }));
  }
  return [];
}

export function renderEditorialGraphicsAndPrintSpecsCard(opts = {}) {
  return renderEditorialGraphicsAndPrintSpecsCardImpl(opts);
}

export function syncActiveStrongInStudyDrawer(strongId, ctx = {}) {
  return syncActiveStrongInStudyDrawerImpl(strongId, ctx);
}

export async function hydrateStudyDrawerPanel(ctx = {}) {
  return hydrateStudyDrawerPanelImpl(ctx);
}

export async function hydrateImproveDrawerPanel(ctx = {}) {
  return hydrateImproveDrawerPanelImpl(ctx);
}

export function renderPrintDrawerPanelsSyncInDrawer(ctx = {}) {
  return renderPrintDrawerPanelsSyncInDrawerImpl(ctx);
}

export async function hydratePrintDrawerPanelsInDrawer(ctx = {}) {
  return hydratePrintDrawerPanelsInDrawerImpl(ctx);
}

export function hydrateShareAndAuditDrawerPanel(ctx = {}) {
  return hydrateShareAndAuditDrawerPanelImpl(ctx);
}

export function applyStaticChromeTranslations(targetDoc, uiLocale = "es", state = null) {
  return applyStaticChromeTranslationsImpl(targetDoc, uiLocale, state);
}
