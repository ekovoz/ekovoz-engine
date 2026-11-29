import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import {
  highlightSearchMatchHtml,
  normalizeSearchFold,
  parseExternalUsfmSnippet,
  runClientExternalAudit8Locks,
  searchBookVersesConcordance,
} from "../../web/mostrador/concordance_search.js";
import { renderChapterPreviewHtml } from "../../web/mostrador/bridge_and_chapter.js";
import {
  CRDT_WAL_SEMILATTICE,
  UNCERTAINTY_QUEUE_60,
  hydrateFieldWorkshopData,
  validateAllEightLocksPda,
} from "../../web/mostrador/mejorar_locks_pda.js";
import { renderCascadeAndLadderHtml, renderWorkshopSubmitTrayHtml } from "../../web/mostrador/mejorar_renderers.js";
import { bindStageDomEvents } from "../../web/mostrador/stage_dom_bindings.js";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE_R8A_05_concordance_fold_usfm_parser_and_8locks_audit", () => {
  assert.equal(normalizeSearchFold("  Creación  Biblíca  "), "creacion biblica");

  const ekpackBook = {
    book: "GEN",
    chapters: [
      [[1, 1, "En el principio creó Dios los cielos y la tierra."], [2, 2, "Y el Espíritu se movía."]],
      [[1, 1, "Fueron acabados los cielos."]],
    ],
  };
  const hits = searchBookVersesConcordance({ bookData: ekpackBook, book: "GEN", query: "espíritu" });
  assert.equal(hits.length, 1);
  assert.equal(hits[0].osis, "GEN.1.2");
  assert.equal(hits[0].kind, "concordance");

  const usfm = "\\id GEN\n\\c 1\n\\v 1 Tu'xich jumai jixdha' Jawatan Dios.";
  const parsed = parseExternalUsfmSnippet(usfm);
  assert.equal(parsed.length, 1);
  assert.equal(parsed[0].ref, "GEN.1.1");

  const passAudit = runClientExternalAudit8Locks({ rawText: usfm });
  assert.equal(passAudit.allPassed, true);
  assert.equal(passAudit.entriesCount, 1);

  const vetoAudit = runClientExternalAudit8Locks({
    rawText: "GEN.1.1|As an AI language model, «unclosed quote here",
  });
  assert.equal(vetoAudit.allPassed, false);
  assert.equal(vetoAudit.vetoCount, 1);

  const marked = highlightSearchMatchHtml("Dios &amp; cielos claros", "cielos");
  assert.match(marked, /<mark class="search-hit-mark">cielos<\/mark>/);
  assert.match(marked, /&amp;/);
});

test("SLICE_R8A_06_chapter_highlight_and_spotlight_concordance", async () => {
  const html = renderChapterPreviewHtml(
    "GEN",
    1,
    "es",
    { verses: { "1": "En el principio Dios creó.", "2": "La luz resplandeció." } },
    null,
    { selectedVerse: 1, searchHighlight: "resplandecio" },
  );
  assert.match(html, /<mark class="search-hit-mark">resplandeci[oó]/);

  const spotlightHost = {
    hidden: true,
    innerHTML: "",
    _listeners: {},
    addEventListener(ev, fn) { this._listeners[ev] = fn; },
    setAttribute() {},
  };
  const refInput = {
    value: "",
    _listeners: {},
    addEventListener(ev, fn) { this._listeners[ev] = fn; },
  };
  const els = new Map([
    ["spotlightSearchResults", spotlightHost],
    ["mostradorRefInput", refInput],
  ]);
  const state = { lang: "es", book: "GEN", chapter: 1, verse: 1, uiLocale: "es" };
  bindStageDomEvents({
    state,
    dataLayer: {
      loadJson: async () => [],
      loadBookText: async () => ({
        status: "ready",
        data: { chapters: [[[1, 1, "La esperanza permanece firme."]]] },
      }),
    },
    targetDoc: { getElementById: (id) => els.get(id) || null },
    getEl: (id) => els.get(id) || null,
    navigate: async () => {},
    hydrateBookAndChapterSelectors: () => {},
    syncUrlFromState: () => {},
    renderStateToDom: () => {},
    syncActiveChromeProjection: () => {},
  });
  refInput.value = "esperanza";
  await refInput._listeners.input();
  await new Promise((r) => setTimeout(r, 15));
  assert.equal(spotlightHost.hidden, false);
  assert.match(spotlightHost.innerHTML, /concordance-match-btn/);
  assert.match(spotlightHost.innerHTML, /GEN 1:1/);

  const trailsBtn = { attrs: {}, listeners: {}, setAttribute(k, v) { this.attrs[k] = v; }, addEventListener(ev, fn) { this.listeners[ev] = fn; } };
  const trailsPanel = { hidden: true };
  const searchRow = { hidden: false };
  const refInp2 = { value: "", hidden: false, closest: () => searchRow };
  els.set("btnCompassTabTrails", trailsBtn);
  els.set("compassPanelTrails", trailsPanel);
  els.set("mostradorRefInput", refInp2);
  bindStageDomEvents({ state, dataLayer: { loadJson: async () => [] }, targetDoc: { getElementById: (id) => els.get(id) || null }, getEl: (id) => els.get(id) || null, navigate: async () => {} });
  trailsBtn.listeners.click?.();
  assert.equal(searchRow.hidden, true, "SLICE-EKO-HIG15-22: search row hides on Planes de Lectura (8)");
});

test("SLICE_R8A_07_interactive_audit_60_pagination_and_tier3a_clicks", () => {
  const fullJson = JSON.parse(
    fs.readFileSync(path.join(ROOT, "web/data/field_workshop_stp.json"), "utf8"),
  );
  hydrateFieldWorkshopData(fullJson);
  assert.equal(UNCERTAINTY_QUEUE_60.length, 60);

  const auditResult = validateAllEightLocksPda({
    oldSurface: "\\id GEN\n\\c 1\n\\v 1 Tu'xich Dios.",
    newSurface: "\\id GEN\n\\c 1\n\\v 1 Tu'xich Dios.",
  });
  const datosHtml = fs.readFileSync(path.join(ROOT, "web/datos/index.html"), "utf8");
  const datosJs = fs.readFileSync(path.join(ROOT, "web/datos/datos.js"), "utf8");
  assert.equal(auditResult.locks.length, 8);
  assert.match(datosHtml, /id="datosDraftInput"/);
  assert.match(datosHtml, /id="datosDraftFileInput"/);
  assert.match(datosHtml, /id="btnRunDatosAudit"/);
  assert.match(datosHtml, /id="datosRelatedLangsHost"/);
  assert.match(datosJs, /TIER3A_CONTINUUMS/);
});

test("SLICE_R8A_08_purge_patch_stp_l2_test_9d", () => {
  const jsonText = fs.readFileSync(path.join(ROOT, "web/data/field_workshop_stp.json"), "utf8");
  assert.equal(jsonText.includes("PATCH-STP-L2-TEST-9D"), false);
  const parsed = JSON.parse(jsonText);
  assert.equal(parsed.crdt_wal_semilattice.folded_canonical_count, 4);
  assert.equal(
    CRDT_WAL_SEMILATTICE.canonical_patches.some((p) => p.patch_id === "PATCH-STP-L2-TEST-9D"),
    false,
  );
  const trayHtml = renderWorkshopSubmitTrayHtml({
    lang: "es",
    queue: [{ osis: "PSA.23.1", action: "approve" }],
  });
  assert.equal(trayHtml.includes("PATCH-STP-L2-TEST-9D"), false);
});

test("SLICE_R12_08: Compass exposes btnCompassTabConcordance, 66 Libros label, and multi-book vault search finds PSA 23:1 from GEN", async () => {
  const { searchMultiBookConcordance } = await import("../../web/mostrador/concordance_search.js");
  const indexHtml = fs.readFileSync(path.join(ROOT, "web/index.html"), "utf8");
  assert.match(indexHtml, /id="btnCompassTabBooks"[^>]*>📖 66 Libros<\/button>/);
  assert.match(indexHtml, /id="btnCompassTabConcordance"[^>]*>🔎 Concordancia<\/button>/);
  assert.match(indexHtml, /id="compassPanelConcordance"/);
  assert.match(indexHtml, /id="compassConcordanceScopeSelect"/);

  const vaultHits = await searchMultiBookConcordance({
    dataLayer: {
      async loadBookText(_lang, book) {
        if (book === "PSA") {
          return { status: "ready", data: { chapters: { 23: { verses: { 1: "Jehová es mi pastor; nada me faltará." } } } } };
        }
        return { status: "ready", data: { chapters: { 1: { verses: { 1: "En el principio creó Dios." } } } } };
      },
    },
    lang: "es",
    activeBook: "GEN",
    query: "pastor",
    scope: "vault",
    candidateBooks: ["GEN", "PSA"],
  });
  assert.equal(vaultHits.length, 1);
  assert.equal(vaultHits[0].osis, "PSA.23.1");
  assert.equal(vaultHits.scopeMode, "vault");
  assert.match(vaultHits.scopeSummary, /Multi-libro \(2 libros\)/);
});

test("SLICE_EKO_HIG3_07: testament regime rejects MT on ROM.8.28 and picks primary lexical token on MAT.1.23", async () => {
  const { resolveTestamentRegime, selectPrimaryLexicalToken, buildCompactVersificationSummary } = await import(
    "../../web/mostrador/study_verse_viewmodel.js"
  );
  const romRegime = resolveTestamentRegime("ROM", 8, 28, { regime: "ALIGNED", hasDivergence: false, label: "MT = Occidental (ROM.8.28)" }, "es");
  assert.equal(romRegime.isNt, true);
  assert.equal(romRegime.sourceTradition, "SBLGNT");
  assert.doesNotMatch(romRegime.label, /\bMT\b/);

  const matLex = selectPrimaryLexicalToken(
    [
      { c07_strong_id: "G3708", c09_macula_role: "FUNC:part", c08_morph_code: "V-AAM-2S" },
      { c07_strong_id: "G3933", c09_macula_role: "N-NSF", c08_morph_code: "N-NSF" },
    ],
    (r) => r.c07_strong_id === "G3933",
  );
  assert.equal(matLex.strongId, "G3933");

  const compact = buildCompactVersificationSummary({ mtRef: "PSA.3.2", occidentalRef: "PSA.3.1", hasDivergence: true }, null, "es");
  assert.match(compact.oneLineText, /PSA 3:1/);
});

test("SLICE_EKO_HIG5_11: docx_client_reader extracts word/document.xml via EOCD + deflate-raw and enforces 8 MiB cap", async () => {
  const zlib = await import("node:zlib");
  const { auditExternalFileClient } = await import("../../web/mostrador/concordance_search.js");
  const { MAX_DOCX_BYTES, extractDocxDocumentXmlText } = await import("../../web/mostrador/docx_client_reader.js");

  assert.equal(MAX_DOCX_BYTES, 8 * 1024 * 1024);
  const xml = '<?xml version="1.0"?><w:document><w:body><w:p><w:r><w:t>GEN.1.1|En el principio creó Dios los cielos y la tierra.</w:t></w:r></w:p></w:body></w:document>';
  const nameBuf = Buffer.from("word/document.xml", "utf8");
  const rawXml = Buffer.from(xml, "utf8");
  const compXml = zlib.deflateRawSync(rawXml);
  const lfh = Buffer.alloc(30);
  lfh.writeUInt32LE(0x04034b50, 0);
  lfh.writeUInt16LE(20, 4);
  lfh.writeUInt16LE(8, 8);
  lfh.writeUInt32LE(compXml.length, 18);
  lfh.writeUInt32LE(rawXml.length, 22);
  lfh.writeUInt16LE(nameBuf.length, 26);
  const cdOffset = lfh.length + nameBuf.length + compXml.length;
  const cdh = Buffer.alloc(46);
  cdh.writeUInt32LE(0x02014b50, 0);
  cdh.writeUInt16LE(20, 4);
  cdh.writeUInt16LE(20, 6);
  cdh.writeUInt16LE(8, 10);
  cdh.writeUInt32LE(compXml.length, 20);
  cdh.writeUInt32LE(rawXml.length, 24);
  cdh.writeUInt16LE(nameBuf.length, 28);
  cdh.writeUInt32LE(0, 42);
  const cdSize = cdh.length + nameBuf.length;
  const eocd = Buffer.alloc(22);
  eocd.writeUInt32LE(0x06054b50, 0);
  eocd.writeUInt16LE(1, 8);
  eocd.writeUInt16LE(1, 10);
  eocd.writeUInt32LE(cdSize, 12);
  eocd.writeUInt32LE(cdOffset, 16);
  const docxBytes = new Uint8Array(Buffer.concat([lfh, nameBuf, compXml, cdh, nameBuf, eocd]));

  const text = await extractDocxDocumentXmlText(docxBytes);
  assert.match(text, /GEN\.1\.1\|En el principio creó Dios los cielos y la tierra\./);
  const res = await auditExternalFileClient({ fileName: "borrador.docx", bytes: docxBytes });
  assert.equal(res.sourceKind, "docx-client-l0");
  assert.equal(res.audit.allPassed, true);
  assert.equal(res.audit.entriesCount, 1);
  assert.equal(res.audit.cliHint, "ekovoz audit-external");
});

test("SLICE_EKO_HIG8_13_14: qrBeam purged and cold GEN 1 leaves trails unpressed", async () => {
  const indexSrc = fs.readFileSync(path.join(ROOT, "web/index.html"), "utf8");
  assert.equal(indexSrc.includes('id="qrBeamMatrixCanvas"'), false);

  const { createMostradorController } = await import("../../web/mostrador.js");
  const trailCreacionBtn = { attrs: {}, setAttribute(k, v) { this.attrs[k] = v; }, getAttribute(k) { return this.attrs[k]; } };
  const fakeDoc = { getElementById: (id) => (id === "btnTrailCreacion" ? trailCreacionBtn : null) };
  const ctrl = createMostradorController({ doc: fakeDoc, book: "GEN", chapter: 1, lang: "es" });
  ctrl.renderStateToDom(fakeDoc);
  assert.equal(trailCreacionBtn.getAttribute("aria-pressed"), "false");
});

test("Compass 2-step Book -> Chapter drill-down grid opens chapters on multi-chapter books, shortcuts 1-chapter books, and allows back navigation", async () => {
  const { renderCompassBooksOrChaptersGridHtml, bindStageDomEvents } = await import(
    "../../web/mostrador/stage_dom_bindings.js"
  );
  const booksHtml = renderCompassBooksOrChaptersGridHtml({ state: { lang: "es", book: "RUT", chapter: 1 } });
  assert.match(booksHtml, /data-compass-book="RUT" data-chapters="4"/);
  assert.match(booksHtml, />Lamentaciones</);
  assert.match(booksHtml, />Eclesiastés</);

  const chHtml = renderCompassBooksOrChaptersGridHtml({
    state: { lang: "es", book: "RUT", chapter: 2, compassSelectedBook: "RUT" },
  });
  assert.match(chHtml, /id="btnCompassBackToBooks"/);
  assert.match(chHtml, /data-compass-chapter="1"/);
  assert.match(chHtml, /data-compass-chapter="2"[^>]*aria-current="true"/);
  assert.match(chHtml, /data-compass-chapter="4"/);
  assert.doesNotMatch(chHtml, /data-compass-chapter="5"/);

  const listeners = {};
  const openBtnListeners = {};
  const openBtn = { addEventListener(ev, fn) { openBtnListeners[ev] = fn; } };
  const gridEl = {
    attrs: {},
    innerHTML: "",
    scrollTop: 99,
    setAttribute(k, v) { this.attrs[k] = String(v); },
    addEventListener(ev, fn) { listeners[ev] = fn; },
  };
  const modalEl = {
    open: false,
    showModal() { this.open = true; },
    close() { this.open = false; },
    removeAttribute() {},
    setAttribute() {},
  };
  const els = { btnOpenCompass: openBtn, bibleCoordinateCompassGrid: gridEl, bibleCoordinateCompassModal: modalEl };
  const navigated = [];
  const state = { lang: "es", uiLocale: "es", book: "GEN", chapter: 1, verse: 1, activeWork: "biblia" };
  bindStageDomEvents({
    state,
    dataLayer: {},
    targetDoc: { getElementById: (id) => els[id] || null, body: { setAttribute() {} } },
    getEl: (id) => els[id] || null,
    navigate: async (coords) => { navigated.push(coords); state.book = coords.book; state.chapter = coords.chapter; },
    hydrateCompassGrid: () => {
      gridEl.setAttribute("data-compass-step", state.compassSelectedBook ? "chapters" : "books");
      gridEl.innerHTML = renderCompassBooksOrChaptersGridHtml({ state });
    },
    hydrateBookAndChapterSelectors: () => {},
  });

  openBtnListeners.click();
  assert.equal(modalEl.open, true);
  assert.equal(gridEl.attrs["data-compass-step"], "books");

  await listeners.click({ target: { getAttribute: (k) => (k === "data-compass-book" ? "RUT" : null) } });
  assert.equal(modalEl.open, true, "Clicking multi-chapter book keeps Compass open");
  assert.equal(state.compassSelectedBook, "RUT");
  assert.equal(gridEl.attrs["data-compass-step"], "chapters");
  assert.equal(gridEl.scrollTop, 0);
  assert.equal(navigated.length, 0);

  await listeners.click({ target: { getAttribute: (k) => (k === "data-compass-back" ? "books" : null) } });
  assert.equal(state.compassSelectedBook, null);
  assert.equal(gridEl.attrs["data-compass-step"], "books");

  await listeners.click({ target: { getAttribute: (k) => (k === "data-compass-book" ? "PSA" : null) } });
  await listeners.click({
    target: {
      getAttribute: (k) => (k === "data-compass-chapter" ? "23" : k === "data-compass-book-target" ? "PSA" : null),
    },
  });
  assert.equal(modalEl.open, false, "Selecting chapter navigates and closes Compass");
  assert.deepEqual(navigated[0], { book: "PSA", chapter: 23, verse: 1 });
  assert.equal(state.compassSelectedBook, null);

  openBtnListeners.click();
  await listeners.click({ target: { getAttribute: (k) => (k === "data-compass-book" ? "JUD" : null) } });
  assert.equal(modalEl.open, false, "1-chapter book shortcuts directly to chapter 1");
  assert.deepEqual(navigated[1], { book: "JUD", chapter: 1, verse: 1 });
});
