import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:test";
import * as _imp2 from "../../web/mostrador/mejorar.js";
import * as _imp3 from "../../web/mostrador/drawer_print.js";
import * as _imp4 from "node:fs";
import * as _imp5 from "node:path";
import * as _imp6 from "node:url";
import * as _imp7 from "../../scripts/probe_ooni_77.mjs";
import * as _imp8 from "../../scripts/sync_mapa_77.mjs";

// === [workshop_inbox_client.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const test = _imp1.default ?? _imp1;
const { COMMUNITY_REVIEW_BATCH_VERSION, buildCommunityReviewBatch, buildDirectGithubBatchIssueUrl, clearWorkshopTray, enqueueWorkshopApproval, enqueueWorkshopSuggestion, formatWorkshopBatchHumanText, loadWorkshopTray, removeWorkshopTrayItem, serializeWorkshopBatchJson, submitWorkshopBatch, validateWorkshopProposalInput } = _imp2;

function makeMockSessionStorage() {
  const map = new Map();
  return {
    getItem(k) {
      return map.has(k) ? map.get(k) : null;
    },
    setItem(k, v) {
      map.set(k, String(v));
    },
    removeItem(k) {
      map.delete(k);
    },
  };
}

test("SLICE-EKO-WSH1-01 validateWorkshopProposalInput rejects empty, identical, links, and unbalanced quotes", () => {
  assert.equal(validateWorkshopProposalInput({ oldText: "abc", newText: "   " }).code, "EMPTY_PROPOSAL");
  assert.equal(validateWorkshopProposalInput({ oldText: "En el principio", newText: "En el principio" }).code, "UNCHANGED_TEXT");
  assert.equal(
    validateWorkshopProposalInput({ oldText: "a", newText: "Mira https://spam.example ahora" }).code,
    "LINKS_NOT_ALLOWED",
  );
  assert.equal(
    validateWorkshopProposalInput({ oldText: "a", newText: 'Dijo "hola mundo' }).code,
    "UNBALANCED_DELIMITERS",
  );
  assert.equal(
    validateWorkshopProposalInput({ oldText: "En el principio", newText: "Al comienzo creó Dios los cielos." }).ok,
    true,
  );
});

test("SLICE-EKO-WSH1-01 ephemeral sessionStorage tray accumulates items and auto-clears on 201 relay success", async () => {
  const storage = makeMockSessionStorage();
  enqueueWorkshopApproval({ lang: "es", ref: "GEN.1.1", oldText: "En el principio..." }, storage);
  const resAdd = enqueueWorkshopSuggestion(
    {
      lang: "es",
      ref: "JHN.1.1",
      strongId: "G0746",
      oldText: "En el principio era el Verbo",
      newText: "Desde el comienzo existía la Palabra",
      reasonTag: "naturalness",
      note: "Más claro al oído actual",
    },
    storage,
  );
  assert.equal(resAdd.ok, true);
  assert.equal(loadWorkshopTray(storage).length, 2);

  const batch = buildCommunityReviewBatch({
    lang: "es",
    uiLocale: "es",
    items: loadWorkshopTray(storage),
    now: new Date("2026-11-28T18:00:00Z"),
  });
  assert.equal(batch.version, COMMUNITY_REVIEW_BATCH_VERSION);
  assert.equal(batch.created_at_day, "2026-11-28");
  assert.equal(batch.items.length, 2);
  assert.equal("ip" in batch, false);
  assert.equal("userAgent" in batch, false);

  let postedBody = null;
  const submitRes = await submitWorkshopBatch({
    endpoint: "https://ekovoz-inbox.example.workers.dev",
    batch,
    storage,
    fetchImpl: async (_url, opts) => {
      postedBody = JSON.parse(opts.body);
      return {
        status: 201,
        json: async () => ({ ok: true, issue_number: 42 }),
      };
    },
  });
  assert.equal(submitRes.ok, true);
  assert.equal(submitRes.issueNumber, 42);
  assert.equal(postedBody.website, "");
  assert.ok(postedBody.pow && Number.isInteger(postedBody.pow.nonce));
  assert.equal(loadWorkshopTray(storage).length, 0);

  // Allowlist: scriptureearth.org pasa mientras spam externo es bloqueado
  assert.equal(
    validateWorkshopProposalInput({ oldText: "a", newText: "Ver https://scriptureearth.org/data/stp/" }).ok,
    true,
  );
  // Fallback FIPS 180-4 cuando crypto.subtle no existe (Quine file:///)
  const { sha256HexClient, sha256SyncHex } = await import("../../web/mostrador/workshop_inbox_and_support.js");
  assert.equal(await sha256HexClient("ekovoz-test"), sha256SyncHex("ekovoz-test"));
});

test("SLICE-EKO-WSH1-01 preserves tray intact when offline or relay unreachable and builds offline backups", async () => {
  const storage = makeMockSessionStorage();
  enqueueWorkshopApproval({ lang: "es", ref: "PSA.23.1", oldText: "El Señor es mi pastor" }, storage);
  const batch = buildCommunityReviewBatch({ lang: "es", items: loadWorkshopTray(storage) });

  const failRes = await submitWorkshopBatch({
    endpoint: "https://ekovoz-inbox.example.workers.dev",
    batch,
    storage,
    fetchImpl: async () => {
      throw new Error("OFFLINE");
    },
  });
  assert.equal(failRes.ok, false);
  assert.equal(failRes.mode, "network_error");
  assert.equal(loadWorkshopTray(storage).length, 1);

  const textSummary = formatWorkshopBatchHumanText(batch, "es");
  assert.ok(textSummary.includes("PSA.23.1"));
  const jsonText = serializeWorkshopBatchJson(batch);
  assert.ok(jsonText.includes("ekovoz-batch-v1"));
  const ghUrl = buildDirectGithubBatchIssueUrl(batch);
  assert.ok(ghUrl.startsWith("https://github.com/ekovoz/ekovoz/issues/new"));

  removeWorkshopTrayItem("approved:es:PSA.23.1", storage);
  assert.equal(loadWorkshopTray(storage).length, 0);
  clearWorkshopTray(storage);
});

test("SLICE_HIG4_B08: OONI no_sample marca uncertain_no_sample+preferLocalMirror y soporte dispara 0 /health al abrir", async () => {
  const { hydrateOoniStateFromSnapshot } = await import("../../web/mostrador/data_layer_catalog.js");
  const { bindSupportContactDialog } = await import("../../web/mostrador/drawer_share.js");

  const stNoSample = {};
  const resNoSample = hydrateOoniStateFromSnapshot(stNoSample, { status: "no_sample", default_regime: "R1" }, "ZZ");
  assert.equal(resNoSample.ooniSeStatus, "uncertain_no_sample");
  assert.equal(resNoSample.preferLocalMirror, true);
  assert.equal(stNoSample.preferLocalMirror, true);

  let modalHealthHits = 0;
  const elements = new Map();
  const makeEl = (id) => {
    const ls = new Map();
    const el = {
      id,
      innerHTML: "",
      textContent: "",
      open: false,
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      removeAttribute(k) { delete this.attrs[k]; },
      addEventListener(type, fn) {
        if (!ls.has(type)) ls.set(type, []);
        ls.get(type).push(fn);
      },
      async trigger(type, ...args) {
        for (const fn of ls.get(type) || []) await fn(...args);
      },
    };
    elements.set(id, el);
    return el;
  };
  const btn = makeEl("footerContactBtn");
  makeEl("supportContactDialog");
  makeEl("supportContactDialogBody");
  makeEl("btnCloseSupportDialog");
  makeEl("supportRelayHealthStatus");
  makeEl("supportReportStatus");

  bindSupportContactDialog({
    state: { uiLocale: "es" },
    getEl: (id) => elements.get(id) || null,
    endpoint: "https://ekovoz-inbox.example.workers.dev",
    fetchImpl: async (url) => {
      modalHealthHits += 1;
      assert.match(String(url), /\/health$/);
      return { ok: true, status: 200, json: async () => ({ ok: true }) };
    },
  });
  assert.equal(modalHealthHits, 0, "No health probe on cold mount");
  await btn.trigger("click");
  await new Promise((r) => setTimeout(r, 15));
  assert.equal(modalHealthHits, 0, "SLICE-HIG17B-09: Opening modal fires 0 passive GET /health probes");
  assert.doesNotMatch(elements.get("supportContactDialogBody").innerHTML || "", /btnCheckRelayHealth|Modo sin conexi|Offline mode/);
});

test("SLICE_MA_B04: stp NT elicitation skips GEN.3.1, IDB vs PoW separation", async () => {
  const { renderStorageAndRelayBoundaryHtml } = await import("../../web/mostrador/workshop_inbox_and_support.js");
  const { filterElicitationItemsByCorpus, renderElicitSessionCardHtml } = await import("../../web/mostrador/mejorar.js");

  const filteredStp = filterElicitationItemsByCorpus([
    { verse_id: "GEN.3.1", rung: "R1" },
    { verse_id: "MAT.5.3", rung: "R1" },
  ], { lang: "stp" });
  assert.deepEqual(filteredStp.map((x) => x.verse_id), ["MAT.5.3"]);
  const stpHtml = renderElicitSessionCardHtml([{ verse_id: "GEN.3.1" }], "es", { lang: "stp", activeBook: "MAT" });
  assert.doesNotMatch(stpHtml, /GEN\.3\.1/);
  assert.match(stpHtml, /MAT\.5\.3/);

  const boundaryHtml = renderStorageAndRelayBoundaryHtml({ uiLocale: "es", empiricalRegime: "R4" });
  assert.match(boundaryHtml, /en tu dispositivo/i);
  assert.match(boundaryHtml, /data-storage-mode="idb-local-vs-pow-relay"/);
  assert.match(boundaryHtml, /R3–R5/);
});
}

// === [workshop_generic_return.test.mjs] ===
{
const test = _imp1.default ?? _imp1;
const assert = _imp0.default ?? _imp0;
const { buildGithubPatchIssueUrl, formatHumanReviewSummaryText, renderImproveDrawerHtml, renderWorkshopSubmitTrayHtml } = _imp2;
const { clearWorkshopTray, loadWorkshopTray } = _imp2;
const { bindImproveFormControlsInDrawer } = _imp3;

test("buildGithubPatchIssueUrl emits [EKOVOZ-PATCH] title and valid TOML body", () => {
  const url = buildGithubPatchIssueUrl({
    lang: "ron",
    ref: "JHN.3.16",
    strongId: "G26",
    oldSurface: "iubire veche",
    newSurface: "dragoste curată",
    note: "Natural Romanian register",
    uiLocale: "en",
  });
  assert.ok(url.startsWith("https://github.com/ekovoz/ekovoz/issues/new?"));
  const parsed = new URL(url);
  assert.equal(parsed.searchParams.get("labels"), "community-batch");
  assert.equal(parsed.searchParams.get("title"), "[EKOVOZ-BATCH] [ron] (1 items)");
  const body = parsed.searchParams.get("body") || "";
  assert.match(body, /"version": "ekovoz-batch-v1"/);
  assert.match(body, /"lang": "ron"/);
  assert.match(body, /"ref": "JHN\.3\.16"/);
  assert.match(body, /"strong_id": "G26"/);
  assert.match(body, /"old_text": "iubire veche"/);
  assert.match(body, /"new_text": "dragoste curată"/);
  assert.match(body, /"note": "Natural Romanian register"/);
});

test("formatHumanReviewSummaryText renders anonymous batch review summary", () => {
  const summary = formatHumanReviewSummaryText({
    lang: "stp",
    reviews: [{ ref: "MAT.5.3", status: "approved", oldText: "Ji'x kai'ñ" }],
    uiLocale: "es",
  });
  assert.match(summary, /STP/);
  assert.match(summary, /MAT\.5\.3/);
});

test("renderImproveDrawerHtml and renderWorkshopSubmitTrayHtml expose WSH1 tray and direct GitHub link", () => {
  const drawerHtml = renderImproveDrawerHtml({
    lang: "vie",
    locale: "en",
    ref: "JHN.1.1",
    osis: "JHN.1.1",
    strongId: "G3056",
    currentSurface: "Ngôi Lời",
    newSurface: "Lời Hằng Sống",
  });
  assert.match(drawerHtml, /id="improveOldSurfaceInput"/);
  assert.match(drawerHtml, /id="improveNewSurfaceInput"/);
  assert.match(drawerHtml, /id="btnAddSuggestionToTray"/);

  const trayHtml = renderWorkshopSubmitTrayHtml({
    lang: "vie",
    uiLocale: "en",
    trayItems: [
      {
        id: "wsh_1",
        kind: "suggestion",
        lang: "vie",
        ref: "JHN.1.1",
        old_text: "Ngôi Lời",
        new_text: "Lời Hằng Sống",
        reason_tag: "naturalness",
        note: "Natural wording",
      },
    ],
  });
  assert.match(trayHtml, /id="btnSubmitWorkshopBatch"/);
  assert.doesNotMatch(trayHtml, /id="linkWorkshopDirectGithub"/);
  assert.match(trayHtml, /id="linkWorkshopOpenDataPortal"/);
});

test("bindImproveFormControlsInDrawer enqueues anonymous suggestion into session tray", () => {
  clearWorkshopTray();
  const listeners = new Map();
  const makeEl = (id, extras = {}) => ({
    id,
    attrs: {},
    hidden: false,
    textContent: "",
    ...extras,
    setAttribute(k, v) {
      this.attrs[k] = String(v);
      if (k === "hidden") this.hidden = true;
    },
    removeAttribute(k) {
      delete this.attrs[k];
      if (k === "hidden") this.hidden = false;
    },
    addEventListener(type, fn) {
      listeners.set(`${id}:${type}`, fn);
    },
  });
  const docElements = new Map([
    ["improveOldSurfaceInput", makeEl("improveOldSurfaceInput", { value: "staré znění" })],
    ["improveNewSurfaceInput", makeEl("improveNewSurfaceInput", { value: "nové znění" })],
    ["improveReasonSelect", makeEl("improveReasonSelect", { value: "naturalness" })],
    ["improveNoteInput", makeEl("improveNoteInput", { value: "Claridad pastoral" })],
    ["workshopValidationNotice", makeEl("workshopValidationNotice")],
    ["btnAddSuggestionToTray", makeEl("btnAddSuggestionToTray")],
    ["btnApproveVerseReview", makeEl("btnApproveVerseReview")],
  ]);
  const targetDoc = {
    getElementById: (id) => docElements.get(id) || null,
  };
  let refreshedStatus = null;
  const state = {
    lang: "es",
    book: "ROM",
    chapter: 8,
    verse: 28,
    uiLocale: "es",
    activeStrongId: "G26",
    refreshWorkshopSubmitTray(msg) {
      refreshedStatus = msg;
    },
  };
  try {
    bindImproveFormControlsInDrawer(null, { state, targetDoc, getEl: (id, d) => d.getElementById(id) });
    const addHandler = listeners.get("btnAddSuggestionToTray:click");
    assert.equal(typeof addHandler, "function");
    addHandler();
    const tray = loadWorkshopTray().filter((it) => it.lang === "es" && it.ref === "ROM.8.28");
    assert.equal(tray.length, 1);
    assert.equal(tray[0].new_text, "nové znění");
    assert.equal(refreshedStatus, "");
  } finally {
    clearWorkshopTray();
  }
});
}

// === [workshop_multilang_v2ld.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const test = _imp1.default ?? _imp1;
const { bindImproveFormControlsInDrawer, hydrateImproveDrawerPanel } = _imp3;

// @req[BIB-V2-20] SLICE-EKO-V2LD-06: Desbloqueo del Taller para 24+ lenguas sin fallback silencioso a `stp`,
// sin clonar `currentVerseText` en `proposedSurface` y respetando dinámicamente el nivel L1..L5.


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
  const { clearWorkshopTray } = await import("../../web/mostrador/mejorar.js");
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
  const { STP_AT_ABSTENTION_MARKER, renderChapterPreviewHtml, renderDiglossicParallelBridge } = await import("../../web/mostrador/bridge_and_chapter.js");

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
  const { hydrateImproveDrawerPanel, bindImproveFormControlsInDrawer } = await import("../../web/mostrador/drawer_print.js");
  const { loadWorkshopTray, enqueueWorkshopApproval, clearWorkshopTray } = await import("../../web/mostrador/mejorar.js");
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
  const { renderImproveDrawerHtml, renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar.js");
  const { renderCascadeAndLadderHtml } = await import("../../web/datos/validator_and_census_lab.js");
  const esForm = renderImproveDrawerHtml({ lang: "es", locale: "es", ref: "JHN.1.1", currentVerseText: "En el principio..." });
  const esQueue = renderCascadeAndLadderHtml({ lang: "es", uiLocale: "es" });
  const esTray = renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] });
  assert.doesNotMatch(esForm + esQueue + esTray, /CELF-250|PATCH-STP-|pre_sha256|Jawatan Dios|Votos de consenso/);
  assert.match(esTray, /id="workshopSubmitPanel"/);
  const fs = await import("node:fs");
  const workshopSrc = fs.readFileSync(new URL("../../web/mostrador/mejorar.js", import.meta.url), "utf8");
  assert.ok(workshopSrc.split(/\r?\n/).length <= 1400, "mejorar.js must stay <= 1400 LOC");
});

test("SLICE_WSH1_dedicated_datos_portal_renders_census_7164_and_cc0_downloads", async () => {
  const { renderCensusCard } = await import("../../web/datos/datos.js");
  const { validateAllEightLocksPda } = await import("../../web/mostrador/mejorar.js");
  const censusHtml = renderCensusCard(null);
  assert.match(censusHtml, /7,164 (?:Lenguas|idiomas)/);
  assert.match(censusHtml, /380 (?:subclados Glottolog|ramas lingüísticas|grupos de habla)/);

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
  const { FIELD_WORKSHOP_STP_LEXICON } = await import("../../web/mostrador/mejorar.js");
  const { hydrateFieldWorkshopStpLexicon } = await import("../../web/mostrador/mejorar_locks_pda.js");
  const count = hydrateFieldWorkshopStpLexicon([{ strong: "H0430", vernacular_stp: "Jawatan Dios" }]);
  assert.ok(count >= 1 && FIELD_WORKSHOP_STP_LEXICON.length >= 1);
});
}

// === [mapa_77_campo_v2.test.mjs] ===
{
const test = _imp1.default ?? _imp1;
const assert = _imp0.default ?? _imp0;
const fs = _imp4.default ?? _imp4;
const path = _imp5.default ?? _imp5;
const { fileURLToPath } = _imp6;
const { classifyOoniBucket, OONI_SNAPSHOT_PATH, R3_TO_R5_TERRITORIES } = _imp7;
const { MAPA_JSON_PATH, MAPA_MD_PATH, buildIso2ToRegimeMap } = _imp8;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..", "..");

test("S_C77_01_classifyOoniBucket_determinism", () => {
  assert.equal(classifyOoniBucket({ ok_count: 0, anomaly_count: 0, confirmed_count: 0, failure_count: 0 }), "no_sample");
  assert.equal(classifyOoniBucket({ ok_count: 100, anomaly_count: 3, confirmed_count: 0, failure_count: 1 }), "ok");
  assert.equal(classifyOoniBucket({ ok_count: 20, anomaly_count: 15, confirmed_count: 0, failure_count: 5 }), "partial_isp");
  assert.equal(classifyOoniBucket({ ok_count: 2, anomaly_count: 25, confirmed_count: 10, failure_count: 0 }), "blocked");
  assert.equal(classifyOoniBucket({ ok_count: 5, anomaly_count: 50, confirmed_count: 0, failure_count: 2 }), "blocked");
});

test("S_C77_02_mapa_v2_bijection_zero_vanity_ui_and_63_olt_audit", () => {
  const mapa = JSON.parse(fs.readFileSync(MAPA_JSON_PATH, "utf8"));
  assert.equal(mapa.schema_version, "2.0.0");
  assert.equal(mapa.policy_zero_push_zero_vanity, true);
  assert.equal("outreach_status_counts" in mapa.summary, false);

  const reg = mapa.summary.empirical_regimes;
  assert.equal(reg.R1_abierto_movil.count, 19);
  assert.equal(reg.R2_abierto_rural.count, 16);
  assert.equal(reg.R3_restringido_activo.count, 32);
  assert.equal(reg.R4_demanda_domestica.count, 1);
  assert.equal(reg.R5_aislamiento_conflicto.count, 9);

  const regimeMap = buildIso2ToRegimeMap();
  assert.equal(mapa.territories.length, 77);
  assert.equal(regimeMap.size, 77);

  const byIso = new Map(mapa.territories.map((t) => [t.iso2, t]));
  assert.equal(byIso.size, 77);
  assert.equal(byIso.get("PK").ui_coverage_tier, "native_full");
  assert.equal(byIso.get("BD").ui_coverage_tier, "native_full");
  assert.equal(byIso.get("BJ").ui_locale_resolved, "fr");
  for (const bridgeIso of ["AF", "SO", "ER", "EG", "UZ", "RW"]) {
    assert.equal(byIso.get(bridgeIso).ui_coverage_tier, "bridge_official", `${bridgeIso} must be bridge_official`);
  }
  for (const t of mapa.territories) {
    assert.equal("field_tracking" in t, false, `${t.iso2} must not retain vanity field_tracking`);
    assert.ok(["not_applicable_open", "ok", "partial_isp", "blocked", "no_sample"].includes(t.ooni_github_io_status));
  }

  const audit = mapa.summary.readiness_summary.missing_heart_langs_audit;
  assert.equal(audit.total_unique, 62);
  assert.ok(audit.nd_legal_barrier_top10_count >= 8);
  assert.ok(mapa.summary.readiness_summary.diglossic_ready_count >= 41);
  assert.equal(mapa.summary.readiness_summary.direct_pdfs_24_count, 24);
  assert.equal(mapa.summary.readiness_summary.indexing_health.total_portals, 262);

  const md = fs.readFileSync(MAPA_MD_PATH, "utf8");
  assert.doesNotMatch(md, /sembrado_verificado|outreach_status/);
  assert.match(md, /schema 2\.0\.0/);
});

test("S_C77_04_ooni_snapshot_covers_all_42_r3_r5_territories", () => {
  const snap = JSON.parse(fs.readFileSync(OONI_SNAPSHOT_PATH, "utf8"));
  assert.equal(snap.domain, "github.io");
  assert.equal(snap.self_domain, "ekovoz.github.io");
  assert.equal(snap.territories_checked, 42);
  for (const cc of Object.keys(R3_TO_R5_TERRITORIES)) {
    assert.ok(snap.territories[cc], `OONI snapshot missing ${cc}`);
    assert.ok(["ok", "partial_isp", "blocked", "no_sample"].includes(snap.territories[cc].status));
    assert.ok(["direct_verified", "proxy_only", "no_sample_uncertain"].includes(snap.territories[cc].evidence_grade));
  }
  assert.ok(fs.existsSync(path.join(ROOT, "scripts", "probe_ooni_77.mjs")));
});

test("S_C77C_08_10_multi_channel_ooni_zips_freshness_and_top20_bridge_table", () => {
  const snap = JSON.parse(fs.readFileSync(OONI_SNAPSHOT_PATH, "utf8"));
  assert.ok(snap.channel_redundancy_counts, "OONI snapshot must record channel_redundancy_counts");
  for (const cc of Object.keys(R3_TO_R5_TERRITORIES)) {
    const row = snap.territories[cc];
    assert.ok(row.channels && "archive_org" in row.channels, `${cc} missing 3-channel breakdown`);
    assert.ok("scriptureearth_org" in row.channels, `${cc} missing 4th OONI channel scriptureearth_org`);
    assert.ok(
      ["both_reachable", "github_only", "archive_only", "both_blocked", "no_sample"].includes(row.channel_redundancy),
      `${cc} invalid channel_redundancy`
    );
  }

  const mapa = JSON.parse(fs.readFileSync(MAPA_JSON_PATH, "utf8"));
  const rs = mapa.summary.readiness_summary;
  assert.equal(rs.regional_zips_count, 7, "regional_zips_count must equal 7");
  assert.ok(rs.telemetry_freshness && rs.telemetry_freshness.window_days === 14);
  assert.ok(rs.next_wave_gate && rs.next_wave_gate.window_days === 28 && rs.next_wave_gate.freeze_speculative_features === true);
  assert.equal(rs.missing_heart_langs_audit.heart_langs_51_classification.total_classified, 51);
  assert.equal(rs.missing_heart_langs_audit.heart_langs_51_classification.with_active_bridge_count, 51);
  assert.ok(rs.scriptureearth_bridge_summary && rs.scriptureearth_bridge_summary.total_se_isos >= 3900);
  assert.equal(rs.scriptureearth_bridge_summary.scott_reciprocal_offer_lote1_count, 22);
  assert.ok(Array.isArray(rs.scriptureearth_bridge_summary.true_absolute_deserts));
  assert.equal(rs.scriptureearth_bridge_summary.true_absolute_deserts.includes("pus"), false);
  assert.equal(rs.scriptureearth_bridge_summary.true_absolute_deserts.includes("ful"), false);

  const zips = JSON.parse(fs.readFileSync(path.join(ROOT, "obras/biblia/campo/regional_zips_manifest.json"), "utf8"));
  assert.equal(zips.packs.length, 7);
  for (const z of zips.packs) {
    assert.ok(z.bytes <= 2621440, `${z.filename} exceeds 2.5 MiB (${z.bytes} B)`);
  }

  const md = fs.readFileSync(MAPA_MD_PATH, "utf8");
  assert.match(md, /Top-20 `Tier 1` Sin Suministro/);
  assert.match(md, /Ekovoz ↔ ScriptureEarth/);
});

test("SLICE_AHIG26B_B3_workshop_clean_subtab_numbering_without_jargon", async () => {
  const { IMPROVE_I18N_FALLBACKS, IMPROVE_I18N_FALLBACKS_ES } = await import("../../web/mostrador/mejorar.js");
  assert.notEqual(IMPROVE_I18N_FALLBACKS_ES["workshop.subtab.ladder"], IMPROVE_I18N_FALLBACKS_ES["workshop.subtab.audit"]);
  assert.doesNotMatch(IMPROVE_I18N_FALLBACKS_ES["workshop.subtab.ladder"], /^2\./);
  assert.doesNotMatch(IMPROVE_I18N_FALLBACKS["workshop.subtab.ladder"], /^2\./);
});
}
