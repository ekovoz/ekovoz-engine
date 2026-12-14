// @req[BIB-V2-20] SLICE-EKO-V2LD-06: Desbloqueo del Taller para 24+ lenguas sin fallback silencioso a `stp`,
// sin clonar `currentVerseText` en `proposedSurface` y respetando dinámicamente el nivel L1..L5.
import assert from "node:assert/strict";
import test from "node:test";

import {
  bindImproveFormControlsInDrawer,
  hydrateImproveDrawerPanel,
} from "../../web/mostrador/drawer_workshop.js";

function createWorkshopMockDoc() {
  const els = new Map();
  const getEl = (id) => {
    if (!els.has(id)) {
      const attrs = {};
      const listeners = {};
      els.set(id, {
        id,
        value: "",
        innerHTML: "",
        textContent: "",
        hidden: false,
        attrs,
        listeners,
        setAttribute(k, v) {
          attrs[k] = String(v);
        },
        getAttribute(k) {
          return attrs[k] ?? null;
        },
        removeAttribute(k) {
          delete attrs[k];
        },
        addEventListener(evt, fn) {
          if (!listeners[evt]) listeners[evt] = [];
          listeners[evt].push(fn);
        },
        dispatchEvent(evt) {
          for (const fn of listeners[evt?.type || evt] || []) fn(evt);
        },
      });
    }
    return els.get(id);
  };
  return {
    els,
    getEl,
    doc: {
      getElementById: getEl,
      querySelectorAll: () => [],
    },
  };
}

test("SLICE_EKO_V2LD_06_no_silent_stp_fallback_empty_proposed_and_dynamic_level", async () => {
  const mod = await import("../../web/mostrador/mejorar.js");

  for (const activeLang of ["es", "en", "ar", "hi", "fr", "pt", "he", "grc"]) {
    const requestedWorkshopLangs = [];
    const { doc, getEl } = createWorkshopMockDoc();
    const state = {
      lang: activeLang,
      uiLocale: activeLang === "en" ? "en" : "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      lastNavResult: {
        chapter: {
          verses: {
            1: `Texto base (${activeLang}) GEN 1:1`,
          },
        },
      },
    };
    const dataLayer = {
      async loadFieldWorkshopData(l) {
        requestedWorkshopLangs.push(l);
        return null;
      },
      async loadElicitationLadder250() {
        return [];
      },
      async loadChapterMatrix() {
        return { rows: [] };
      },
    };

    await hydrateImproveDrawerPanel({
      state,
      dataLayer,
      targetDoc: doc,
      getEl,
      getI18n: () => null,
      loadImproveModule: async () => mod,
    });

    assert.deepEqual(
      requestedWorkshopLangs,
      [],
      `Non-stp active language ${activeLang} must NEVER fetch O'dam (stp) workshop artifacts`,
    );
    const sheet = getEl("socraticElicitorContainer");
    assert.equal(sheet.getAttribute("data-field-workshop-lang"), activeLang);
    assert.equal(sheet.getAttribute("data-field-workshop-fallback"), null);
    assert.match(
      sheet.innerHTML,
      /<textarea[^>]*id="improveNewSurfaceInput"[^>]*><\/textarea>/,
      `proposedSurface in ${activeLang} must start empty, never clone currentVerseText`,
    );
    assert.match(sheet.innerHTML, /id="btnApproveVerseReview"/);
    assert.match(sheet.innerHTML, /id="btnAddSuggestionToTray"/);
    assert.doesNotMatch(sheet.innerHTML, /Jawatan Dios|PATCH-STP-|local_wal|IndexedDB/);
    const submitHost = getEl("tallerArtifactsDynamicList") || getEl("tallerArtifactsCatalog");
    assert.match(submitHost.innerHTML, /id="workshopSubmitPanel"/);
  }
});

test("GAP_V2LE_06_09_stp_lexicon_visibility_and_self_signed_eco_patch_download", async () => {
  const mod = await import("../../web/mostrador/mejorar.js");
  const { clearWorkshopTray } = await import("../../web/mostrador/workshop_inbox_client.js");
  clearWorkshopTray();
  const { doc, getEl } = createWorkshopMockDoc();
  let capturedBlobText = "";
  const prevBlob = globalThis.Blob;
  const prevCreateObjectURL = globalThis.URL?.createObjectURL;
  if (globalThis.URL) {
    globalThis.URL.createObjectURL = (b) => {
      capturedBlobText = b._text || "";
      return "blob:mock-ecobatch";
    };
  }
  globalThis.Blob = class MockBlob {
    constructor(parts) {
      this._text = parts.join("");
    }
  };
  doc.createElement = (tag) => (tag === "a" ? { href: "", download: "", click() { } } : null);

  try {
    const requested = [];
    const state = {
      lang: "stp",
      uiLocale: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      activeSheet: "field",
      activeSubtabs: { field: "patch" },
      lastNavResult: { chapter: { verses: { 1: "Jawatan Dios jix duu." } } },
    };
    const dataLayer = {
      async loadFieldWorkshopData(l) {
        requested.push(l);
        return { root_notes: [] };
      },
      async loadElicitationLadder250() {
        return [{ rung_id: "Rung1SwadeshAndNsm65", osis: "GEN.1.1", prompt_es: "Principio" }];
      },
      async loadChapterMatrix() { return { rows: [] }; },
    };

    await hydrateImproveDrawerPanel({ state, dataLayer, targetDoc: doc, getEl, getI18n: () => null, loadImproveModule: async () => mod });
    assert.deepEqual(requested, [], "SLICE-HIG18A-12: L1 Taller evita descargas perezosas de lab L2");
    assert.match(getEl("cascadeImpactPreviewList").innerHTML, /datos\/#datosCascadeLadderDetails/);

    bindImproveFormControlsInDrawer(mod, { state, dataLayer, targetDoc: doc, getEl });
    getEl("improveNewSurfaceInput").value = "Jawatan Dios bha't ji";
    const addBtn = getEl("btnAddSuggestionToTray");
    for (const fn of addBtn.listeners.click || []) await fn({});

    const catalogHost = getEl("tallerArtifactsCatalog");
    const dlTarget = { closest: (s) => (s === "button" ? { id: "btnDownloadWorkshopBatch" } : null) };
    for (const fn of catalogHost.listeners.click || []) await fn({ target: dlTarget });

    const batchObj = JSON.parse(capturedBlobText);
    assert.equal(batchObj.version, "ekovoz-batch-v1");
    assert.equal(batchObj.lang, "stp");
    assert.equal(batchObj.items.length, 1);
    assert.equal(batchObj.items[0].new_text, "Jawatan Dios bha't ji");
    assert.equal("authority_tier" in batchObj, false);
    assert.equal("LOCAL_WORKSHOP_SELF_SIGNED" in batchObj, false);
  } finally {
    globalThis.Blob = prevBlob;
    if (globalThis.URL && prevCreateObjectURL) {
      globalThis.URL.createObjectURL = prevCreateObjectURL;
    }
  }
});

test("GAP_V2LF_06_stp_at_abstention_pill_in_chapter_and_diglossic_bridge", async () => {
  const {
    STP_AT_ABSTENTION_MARKER,
    renderChapterPreviewHtml,
    renderDiglossicParallelBridge,
  } = await import("../../web/mostrador/bridge_and_chapter.js");

  const chapHtml = renderChapterPreviewHtml(
    "JOS",
    15,
    "stp",
    {
      verses: {
        "22": STP_AT_ABSTENTION_MARKER,
        "23": "Jano' ba' gu oidha'",
      },
    },
    null,
    { selectedVerse: 22 },
  );
  assert.match(chapHtml, /class="stp-abstention-pill"/);
  assert.match(chapHtml, /data-epistemic-state="abstention-zero-roots"/);
  assert.match(chapHtml, /data-abstention-marker="true"/);
  assert.match(chapHtml, /Jano&#39; ba&#39; gu oidha&#39;|Jano' ba' gu oidha'/);

  const bridgeHtml = renderDiglossicParallelBridge({
    lang: "stp",
    book: "JOS",
    chapter: 15,
    sovereignTier: "TIER_2_NT_PLUS_OT_SYNTH",
    bridgeLang: "es",
    maternalVerses: { 22: STP_AT_ABSTENTION_MARKER },
    bridgeVerses: { 22: "Cina, Dimona y Adada." },
  });
  assert.match(bridgeHtml, /data-maternal-stratum="ABSTENTION_ZERO_ROOTS"/);
  assert.match(bridgeHtml, /data-epistemic-state="abstention-zero-roots"/);
  assert.match(bridgeHtml, /Cina, Dimona y Adada\./);
});

test("SLICE_R12_06: tallerArtifactsCatalog delegates [data-remove-tray-id] / clear and supersedes stale renders", async () => {
  const { hydrateImproveDrawerPanel, bindImproveFormControlsInDrawer } = await import("../../web/mostrador/drawer_workshop.js");
  const { loadWorkshopTray, enqueueWorkshopApproval, clearWorkshopTray } = await import("../../web/mostrador/workshop_inbox_client.js");
  const mod = await import("../../web/mostrador/mejorar.js");
  clearWorkshopTray();
  enqueueWorkshopApproval({ lang: "es", ref: "ROM.1.16", oldText: "No me avergüenzo." });
  const added = loadWorkshopTray();
  assert.equal(added.length, 1);

  const { doc, getEl } = createWorkshopMockDoc();
  const state = {
    lang: "es",
    uiLocale: "es",
    book: "ROM",
    chapter: 1,
    verse: 16,
    lastNavResult: { chapter: { verses: { 16: "No me avergüenzo del evangelio." } } },
  };
  await hydrateImproveDrawerPanel({
    state,
    targetDoc: doc,
    getEl,
    getI18n: () => null,
    loadImproveModule: async () => mod,
    dataLayer: { async loadChapterMatrix() { return { rows: [] }; } },
  });
  bindImproveFormControlsInDrawer(mod, { state, targetDoc: doc, getEl });
  const remBtn = {
    getAttribute: (k) => (k === "data-remove-tray-id" ? added[0].id : null),
    closest: (s) => (s === "[data-remove-tray-id]" ? remBtn : null),
  };
  const submitHost = getEl("tallerArtifactsCatalog");
  for (const fn of submitHost.listeners.click || []) await fn({ target: remBtn });
  assert.equal(loadWorkshopTray().length, 0);

  let releaseSlowFetch;
  const slowState = {
    lang: "stp",
    uiLocale: "es",
    book: "GEN",
    chapter: 1,
    verse: 1,
    lastNavResult: { chapter: { verses: { 1: "Jawatan Dios." } } },
  };
  const slowPending = hydrateImproveDrawerPanel({
    state: slowState,
    targetDoc: doc,
    getEl,
    getI18n: () => null,
    loadImproveModule: async () => mod,
    dataLayer: {
      async loadFieldWorkshopData() {
        await new Promise((r) => { releaseSlowFetch = r; });
        return null;
      },
      async loadElicitationLadder250() { return []; },
      async loadChapterMatrix() { return { rows: [] }; },
    },
  });
  await Promise.resolve();
  await hydrateImproveDrawerPanel({
    state,
    targetDoc: doc,
    getEl,
    getI18n: () => null,
    loadImproveModule: async () => mod,
    dataLayer: { async loadChapterMatrix() { return { rows: [] }; } },
  });
  releaseSlowFetch?.();
  await slowPending;
  assert.equal(getEl("socraticElicitorContainer").getAttribute("data-field-workshop-lang"), "es");
});

test("SLICE_EKO_EXIT_12: Workshop 3-tab UI avoids obsolete WAL/L1-L3/stp jargon and keeps drawer compact", async () => {
  const { renderImproveDrawerHtml, renderCascadeAndLadderHtml, renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar_renderers.js");
  const esForm = renderImproveDrawerHtml({ lang: "es", locale: "es", ref: "JHN.1.1", currentVerseText: "En el principio..." });
  const esQueue = renderCascadeAndLadderHtml({ lang: "es", uiLocale: "es" });
  const esTray = renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] });
  assert.doesNotMatch(esForm + esQueue + esTray, /CELF-250|PATCH-STP-|pre_sha256|Jawatan Dios|Votos de consenso/);
  assert.match(esTray, /id="workshopSubmitPanel"/);
  const fs = await import("node:fs");
  const workshopSrc = fs.readFileSync(new URL("../../web/mostrador/drawer_workshop.js", import.meta.url), "utf8");
  assert.ok(workshopSrc.split(/\r?\n/).length < 400, "drawer_workshop.js must stay slim (< 400 LOC)");
});

test("SLICE_WSH1_dedicated_datos_portal_renders_census_7164_and_cc0_downloads", async () => {
  const { renderCensusCard } = await import("../../web/datos/datos.js");
  const { validateAllEightLocksPda } = await import("../../web/mostrador/mejorar.js");
  const censusHtml = renderCensusCard(null);
  assert.match(censusHtml, /7,164 Lenguas/);
  assert.match(censusHtml, /380 (?:subclados Glottolog|ramas lingüísticas)/);

  const fs = await import("node:fs");
  const datosHtml = fs.readFileSync(new URL("../../web/datos/index.html", import.meta.url), "utf8");
  assert.match(datosHtml, /id="datosDraftFileInput"/);
  assert.match(datosHtml, /id="btnRunDatosAudit"/);
  assert.doesNotMatch(datosHtml, /ekovoz-cli audit-external/);
  assert.match(datosHtml, /id="berneVerifyHost"/);
  assert.match(datosHtml, /id="datosTallerLangSelect"/);

  const lockCheck = validateAllEightLocksPda({
    oldSurface: "En el principio creó Dios los cielos.",
    newSurface: "En el principio creó Dios los cielos.",
  });
  assert.equal(lockCheck.passed, true);
});

test("SLICE_H17B_01: lazy field_workshop_stp lexicon loader hydrates FIELD_WORKSHOP_STP_LEXICON on demand", async () => {
  const { FIELD_WORKSHOP_STP_LEXICON, hydrateFieldWorkshopStpLexicon } = await import("../../web/mostrador/mejorar_locks_pda.js");
  const count = hydrateFieldWorkshopStpLexicon([{ strong: "H0430", vernacular_stp: "Jawatan Dios" }]);
  assert.ok(count >= 1 && FIELD_WORKSHOP_STP_LEXICON.length >= 1);
});
