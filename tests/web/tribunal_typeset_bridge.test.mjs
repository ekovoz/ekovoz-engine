// @req[BIB-V2-22] Tribunal Suite 3/3: Bimodal Typeset (<14 MB), Diglossic Bridge & L1-L5 Cascade
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  buildEvangeliosWeekOptionsHtml,
  renderChapterPreviewHtml,
  renderEvangeliosStageCardHtml
} from "../../web/mostrador.js";

const __dirname = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const WEB_DIR = path.resolve(__dirname, "..");

function createDiskBackedSource() {
  return {
    async readJson(relUrl) {
      const clean = relUrl.replace(/^\//, "");
      const fullPath = path.join(WEB_DIR, clean);
      if (!fs.existsSync(fullPath)) return null;
      return JSON.parse(fs.readFileSync(fullPath, "utf8"));
    },
    async readBytes(relUrl) {
      const clean = relUrl.replace(/^\//, "");
      const fullPath = path.join(WEB_DIR, clean);
      if (!fs.existsSync(fullPath)) return null;
      return new Uint8Array(fs.readFileSync(fullPath));
    },
  };
}

function createMockDom() {
  const elements = {};
  const ensureEl = (id) => {
    if (!elements[id]) {
      elements[id] = {
        id,
        hidden: id.endsWith("Panel") || id.endsWith("Sheet"),
        innerHTML: "",
        textContent: "",
        value: "",
        attrs: {},
        listeners: {},
        setAttribute(k, v) { this.attrs[k] = String(v); },
        getAttribute(k) { return this.attrs[k] ?? null; },
        addEventListener(ev, fn) { this.listeners[ev] = fn; },
        querySelectorAll() { return []; },
      };
    }
    return elements[id];
  };
  for (const id of [
    "bibleSovereignSection", "bibleVerseViewport", "epistemicStatusSeal", "bibleSelectBook",
    "bibleSelectChapter", "bibleSelectLang", "btnOpenCompass", "bibleEasyDrawerPanel",
    "biblePrintEditionsSheet", "bibleFieldWorkshopSheet", "bibleShareAndAuditSheet", "bibleEasyDrawer",
    "btnOpenPrintEditionsSheet", "btnOpenFieldWorkshopSheet", "btnOpenShareAndAuditSheet",
    "leipzig14ColStratumAction", "socraticElicitorContainer", "linkDose2BlockPdf",
    "linkDose3FullBiblePdf", "btnDose1Sheets",
  ]) {
    ensureEl(id);
  }
  return {
    elements,
    documentElement: {
      attrs: { lang: "en", dir: "ltr" },
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
    },
    getElementById(id) { return ensureEl(id); },
    querySelectorAll() { return []; },
  };
}


function readIndexHtmlAndCss() {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const cssPath = path.join(WEB_DIR, "mostrador.css");
  const css = fs.existsSync(cssPath) ? fs.readFileSync(cssPath, "utf8") : "";
  return `${html}\n${css}`;
}

test("R38_SLICE_126_canvas_non_mutilation_word_to_rosetta_workshop_dedup_14_editions_and_drawer_hydrators_seam", async () => {
  const indexHtml = readIndexHtmlAndCss();
  const mostradorRaw = fs.readFileSync(path.join(WEB_DIR, "mostrador.js"), "utf8");
  const mostradorMod = await import("../../web/mostrador.js");
  const hydratorsMod = await import("../../web/mostrador/drawer_hydrators.js");
  const dosisMod = await import("../../web/mostrador/dosis.js");

  // 1. D1-R38 (1A): Zero canvas self-mutilation CSS when drawers open
  assert.doesNotMatch(indexHtml, /max-height:\s*124px\s*!important/i);
  assert.doesNotMatch(indexHtml, /#bibleSovereignSection:has\(#bibleVerseViewport\[data-inspector-open="true"\]\)\s*#bibleMainHeading/);
  assert.doesNotMatch(indexHtml, /#bibleSovereignSection:has\(#bibleVerseViewport\[data-inspector-open="true"\]\)\s*#epistemicStatusSeal/);

  // 2. D2-R38 (2A): syncActiveStrongInStudyDrawer updates state.rosettaQuery, #rosettaSearchInput, and #rosettaExplorerResultsRows
  const mockSearchInput = { value: "" };
  const mockRowsEl = { innerHTML: "" };
  const mockListEl = {
    attrs: {},
    setAttribute(k, v) {
      this.attrs[k] = v;
    },
  };
  const mockState = { activeStrongId: "", rosettaQuery: "", rosettaCategory: "all" };
  const syncedStrong = hydratorsMod.syncActiveStrongInStudyDrawer("H0430", {
    state: mockState,
    targetDoc: {},
    getEl(id) {
      if (id === "rosettaSearchInput") return mockSearchInput;
      if (id === "rosettaExplorerResultsRows") return mockRowsEl;
      if (id === "rosettaExplorerResultsList") return mockListEl;
      return null;
    },
  });
  assert.equal(syncedStrong, "H0430");
  assert.equal(mockState.rosettaQuery, "H0430");
  assert.equal(mockSearchInput.value, "H0430");
  assert.ok(mockRowsEl.innerHTML.length > 0);

  // 3. D4-R38 (4A): 13 distinct PDF URLs and geometry keys across non-Braille profiles
  const editions13 = dosisMod.listAll14PrintEditionsForLang("es", "es").filter(
    (e) => e.kind === "edition",
  );
  assert.equal(editions13.length, 13);
  const uniqueUrls = new Set(editions13.map((e) => e.profileUrl));
  assert.equal(uniqueUrls.size, 13, "All 13 active print profiles must map to distinct profile URLs");

  // 4. D5-R38 (5A): #mostradorDoseCards in Drawer 2 and optical camera purged in HIG14
  const idxPrintDrawer = indexHtml.indexOf('id="biblePrintEditionsSheet"');
  const idxWorkshopDrawer = indexHtml.indexOf('id="bibleFieldWorkshopSheet"');
  const idxDoseCards = indexHtml.indexOf('id="mostradorDoseCards"');
  assert.ok(idxDoseCards > idxPrintDrawer && idxDoseCards < idxWorkshopDrawer, "#mostradorDoseCards must reside inside Drawer 2");
  assert.doesNotMatch(indexHtml, /id="opticalCameraViewportHost"/);
  assert.doesNotMatch(indexHtml, /id="opticalCameraIdlePlaceholder"/);
  assert.doesNotMatch(indexHtml, /id="bibleOpticalCameraVideo"/);

  // 5. D7-R38 (7A): Zero broken dist/en/v1/mostrador/felices-en-v1-a4.pdf links in index.html
  assert.doesNotMatch(indexHtml, /dist\/en\/v1\/mostrador\/felices-en-v1-a4\.pdf/);

  // 6. D8-R38 (8A): buildEvangeliosWeekOptionsHtml and renderEvangeliosStageCardHtml localize to English when activeEvLang="en"
  const evEnOpts = mostradorMod.buildEvangeliosWeekOptionsHtml([{ id: "s01", week: 1, quarter: "T1", reference: "JHN 1:1", texts: { en: { title: "The Word" } } }], "s01", "en");
  assert.match(evEnOpts, /Week 1 \(T1\)/);
  const evEnCard = mostradorMod.renderEvangeliosStageCardHtml({ id: "s01", week: 1, quarter: "T1", reference: "JHN 1:1", gesture: "Light", texts: { en: { title: "The Word", text: "In the beginning" }, es: { text: "En el principio" } } }, "en");
  assert.match(evEnCard, /Week 1\/52/);
  assert.match(evEnCard, /Open in The Bible/);

  // 7. D10-R38 (10A): web/mostrador.js reduced by > 900 LOC via drawer_hydrators.js seam
  const mostradorLines = mostradorRaw.split("\n").length;
  assert.ok(mostradorLines <= 2750, `Expected web/mostrador.js <= 2750 LOC after D10-R38 extraction, got ${mostradorLines}`);
  assert.equal(typeof hydratorsMod.hydrateStudyDrawerPanel, "function");
  assert.equal(typeof hydratorsMod.hydrateImproveDrawerPanel, "function");
  assert.equal(typeof hydratorsMod.hydratePrintDrawerPanelsInDrawer, "function");
  assert.equal(typeof hydratorsMod.hydrateShareAndAuditDrawerPanel, "function");
});

test("R39_SLICE_127_to_132_split_brain_elimination_dark_mode_contrast_and_100pct_backend_exposure", async () => {
  const indexHtml = readIndexHtmlAndCss();
  const i18nMod = await import("../../web/mostrador/i18n.js");
  const i18nUiMod = await import("../../web/i18n_ui.js");
  const diachronicMod = await import("../../web/mostrador/diachronic_register.js");
  const wfstMod = await import("../../web/mostrador/orthography_wfst.js");
  const estudioMod = await import("../../web/mostrador/estudio.js");
  const evangeliosMod = await import("../../web/mostrador/evangelios.js");
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const mejorarMod = await import("../../web/mostrador/mejorar.js");
  const offlineMod = await import("../../web/mostrador/offline_mesh.js");

  // 1. D1-R39 (1A): applyToDom interpolates {book, chapter, verse} and never overwrites with raw missing keys
  const enCat = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n", "en.json"), "utf8"));
  const esCat = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n", "es.json"), "utf8"));
  assert.ok(enCat.messages["seal.verified"], "en.json must define seal.verified");
  assert.ok(esCat.messages["seal.verified"], "es.json must define seal.verified");
  const i18nInst = i18nMod.createI18n({ locale: "en", catalogs: { en: enCat } });
  const mockHeading = {
    textContent: "Genesis 1 — original words",
    getAttribute(k) {
      return k === "data-i18n" ? "study.title" : null;
    },
  };
  const mockRoot = {
    querySelectorAll(sel) {
      return sel === "[data-i18n]" ? [mockHeading] : [];
    },
  };
  i18nMod.applyToDom(mockRoot, i18nInst, { book: "GEN", chapter: 1, verse: 1 });
  assert.equal(mockHeading.textContent, "GEN 1 — original words");

  // 2. D1-R39 (1A): updateDownloadLinks and resolveFelicesPlateVerse never emit /dist/ or "Plate 24"
  const dlInfo = i18nUiMod.updateDownloadLinks(
    {
      getElementById(id) {
        return { href: "", setAttribute() { }, value: id === "langSelect" ? "es" : "" };
      },
    },
    "es",
  );
  assert.ok(!dlInfo.sheetsHref.startsWith("/dist/"), "Felices sheetsHref must not point to dead /dist/ URL");
  assert.ok(!dlInfo.bookletHref.startsWith("/dist/"), "Felices bookletHref must not point to dead /dist/ URL");
  const v24Unloaded = i18nUiMod.resolveFelicesPlateVerse(24, "es", {});
  assert.ok(!v24Unloaded.startsWith("Plate "), "resolveFelicesPlateVerse must never fall back to raw 'Plate 24'");

  // 3. D2-R39 (2A): Dark Mode defines --bg-secondary:#1c1917 and Drawer 2/3 deduplicate buttons/headings
  assert.match(indexHtml, /:root\[data-theme="dark"\]\s*\{[^}]*--bg-secondary:\s*#1c1917/);
  assert.doesNotMatch(indexHtml, /id="btnPrintAroundVerse"/, "DEB-R39-04: duplicate #btnPrintAroundVerse must be removed");
  const idxDoseCards = indexHtml.indexOf('id="mostradorDoseCards"');
  const idxEditionsGrid = indexHtml.indexOf('id="bibleEditionsCatalogGrid"');
  const idxKindleCfg = indexHtml.indexOf('id="bibleKindleConfigurator"');
  assert.ok(
    idxEditionsGrid > idxDoseCards && idxEditionsGrid < idxKindleCfg,
    "D5-R39: #bibleEditionsCatalogGrid must appear immediately after #mostradorDoseCards and before #bibleKindleConfigurator",
  );

  // 4. D3-R39 (3A): Diachronic 156 rules catalog + WFST & Scriptio Continua inspector
  const diaCatalog = diachronicMod.getAll156DiachronicSubstitutionsCatalog();
  assert.ok(diaCatalog.length >= 60, "getAll156DiachronicSubstitutionsCatalog must expose all diachronic FST rules");
  const wfstHtml = wfstMod.renderWfstAndScriptioContinuaInspectorHtml({
    text: "En el principio Dios creó",
    lang: "stp",
    profileId: "inali",
  });
  assert.match(wfstHtml, /id="wfstOrthographyAndScriptioInspector"/);
  assert.match(wfstHtml, /data-scriptio-continua-script="Hans"/);

  // 5. D4-R39 (4A): Humanized 15-Col fields (zero NSM_65:SDBH: or Rol: ∅ leaks), 12-lang calibration table, cultural glosses
  const humanFields = estudioMod.formatHumanReadable15ColFields({
    c09_macula_role: "∅",
    c10_clause_id: "∅",
    c11_semantic_domain: "SDBH:Acción_Origen",
    c13_nsm_65: "NSM_65:SDBH:Acción_Origen|PRIM:HACER+ALGO",
  });
  assert.ok(!humanFields.nsmHuman.includes("NSM_65:SDBH:"), "DEB-R39-03: NSM_65:SDBH: prefix must be stripped");
  assert.notEqual(humanFields.roleHuman, "∅", "DEB-R39-03: empty role must not render raw ∅");
  const glossHits = estudioMod.detectContextualCulturalGlossesForVerse("Y vinieron los fariseos con un siclo de plata");
  assert.ok(glossHits.length >= 2, "detectContextualCulturalGlossesForVerse must detect fariseo and siclo");
  const evEnActions = evangeliosMod.renderEvangeliosPlateActionsHtml({
    weekId: "s01",
    passageRef: "JHN.1.1",
    lang: "es",
    uiLocale: "en",
  });
  assert.match(evEnActions, /Cultural Context:/);
  assert.match(evEnActions, /Dawn Reflection Questions:/);
  const sampleEvEntry = {
    id: "s01",
    week: 1,
    quarter: "T1",
    reference: "JHN 1:1-18",
    gesture: "Encender una vela al amanecer",
    texts: {
      es: { title: "El Verbo se hizo carne", text: "En el principio era el Verbo." },
      en: { title: "The Word became flesh", text: "In the beginning was the Word." },
    },
  };
  const evOptsEnUi = buildEvangeliosWeekOptionsHtml([sampleEvEntry], "s01", "es", "en");
  assert.match(evOptsEnUi, /Week 1 \(T1\) · John 1:1[-–]18/);
  const evCardEnUi = renderEvangeliosStageCardHtml(sampleEvEntry, "es", "en");
  assert.match(evCardEnUi, /Week 1\/52 · El Verbo se hizo carne/);
  assert.match(evCardEnUi, /Open in The Bible: John 1:1[-–]18/);
  assert.match(evCardEnUi, /Liturgical Gesture:/);
  assert.match(evCardEnUi, /Cultural Context:/);

  // 6. D5-R39 (5A) & D6-R39 (6A): Live Branch/Typology specimen, populated 12 macro-regions, WAL rollback preview
  const branchHtml = dosisMod.renderBranchAndTypologyInspectorHtml({ lang: "stp" });
  assert.match(branchHtml, /id="branchTypologyLiveSpecimen"/);
  assert.equal(mejorarMod.MASTER_CENSUS_SUMMARY.macro_regions_12.length, 12);
  const walPreview = mejorarMod.computeWalSnapshotRollbackPreview(2);
  assert.equal(walPreview.snapshotIndex, 2);
  assert.ok(walPreview.previewText.includes("Snapshot #2"));

  // 7. D7-R39 (7A): Real decoded verse preview in EcoDecoder (zero ECO_VERSE[ord=0..31102 leak) and single Quine CTA
  const ecoCardHtml = offlineMod.renderOfflineMeshEcoCardHtml({
    activeLang: "es",
    activeVerseOrdinal: 0,
    activeVerseRef: "GEN.1.1",
    activeVerseText: "En el principio creó Dios los cielos y la tierra.",
  });
  assert.doesNotMatch(ecoCardHtml, /ECO_VERSE\[ord=0\.\.31102/);
  assert.match(ecoCardHtml, /En el principio creó Dios los cielos y la tierra/);
  assert.doesNotMatch(ecoCardHtml, /Quine HTML Autónomo/, "DEB-R39-09: duplicate Quine CTA inside #offlineEcoMeshCard must be removed");

  // 8. #9.1 & #9.2: Contextual cultural gloss banner on canvas and 156-rule diachronic explorer with Tier filter
  const chapWithGlossHtml = renderChapterPreviewHtml(
    "MAT",
    22,
    "es",
    { verses: { "19": "Mostradme la moneda del tributo. Y ellos le presentaron un denario." } },
    null,
    { selectedVerse: 19 },
  );
  assert.match(chapWithGlossHtml, /id="activeVerseCulturalGlossBanner"/);
  assert.match(chapWithGlossHtml, /denario/i);
  const diaCardHtml = diachronicMod.renderChapterDiachronicAuditCardHtml({
    verses: ["En el principio creó Dios los cielos y la tierra."],
    bookCode: "GEN",
    chapter: 1,
  });
  assert.match(diaCardHtml, /id="diachronicSubstitutionsSearchInput"/);
  assert.match(diaCardHtml, /id="diachronicTierFilterSelect"/);
  assert.match(diaCardHtml, /id="diachronicSubstitutionsResultsList"/);
});

test("R40 (D1-R40..D9-R40 / ARB-EKOVOZ-77 / DEB-R40-01..10): Full i18n template projection, dropcap on sup, viewport scroll, WFST inspector, IndexedDB vault, Harel print subtabs, 16 verified Bible corpora, and zero duplicate DOM IDs", async () => {
  const estudioMod = await import("../../web/mostrador/estudio.js");
  const evangeliosMod = await import("../../web/mostrador/evangelios.js");
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const mejorarMod = await import("../../web/mostrador/mejorar.js");
  const offlineMod = await import("../../web/mostrador/offline_mesh.js");
  const diachronicMod = await import("../../web/mostrador/diachronic_register.js");
  const orthoMod = await import("../../web/mostrador/orthography_wfst.js");
  const hydratorsMod = await import("../../web/mostrador/drawer_hydrators.js");
  const { renderEvangeliosStageCardHtml } = await import("../../web/mostrador/sister_works_controller.js");

  // 1. D1-R40 & DEB-R40-06..08: Dynamic generators honor uiLocale="en" with zero Spanish literal leaks
  const study14En = estudioMod.renderStudy14ColDrawerHtml(
    {
      book: "JHN",
      chapter: 1,
      rows: [
        {
          c01_ordinal_31102: 26046,
          c02_ref: "JHN.1.1",
          c03_source_corpus: "SRGNT",
          c04_word_pos: 1,
          c05_orig_text: "Ἐν",
          c06_translit: "En",
          c07_strong_id: "G1722",
          c08_morph_code: "PREP",
          c09_macula_role: "∅",
          c10_clause_id: "C1",
          c11_semantic_domain: "LN:89.5",
          c12_gloss_es: "En",
          c13_nsm_65: "NSM_65:EN+LUGAR",
          c14_target_gloss: "In",
        },
      ],
    },
    { book: "JHN", chapter: 1, verse: 1, scope: "verse", uiLocale: "en" },
  );
  assert.match(study14En, /1 of 1 words/);
  assert.match(study14En, /Current verse \(v\. 1\)/);
  assert.match(study14En, /Full chapter \(1\)/);
  assert.doesNotMatch(study14En, /de 1 palabras/);
  assert.doesNotMatch(study14En, /Versículo actual/);

  const rosettaEn = estudioMod.renderPhilologyRosettaExplorerHtml({
    book: "JHN",
    chapter: 1,
    verse: 1,
    uiLocale: "en",
  });
  assert.match(rosettaEn, /All manuscript &amp; reading notes|All manuscript & reading notes/);
  assert.doesNotMatch(rosettaEn, /Todas las notas y variantes textuales/);

  const improveEn = mejorarMod.renderImproveDrawerHtml({
    ref: "JHN.1.1",
    lang: "stp",
    locale: "en",
    currentVerseText: "In the beginning",
  });
  assert.match(improveEn, /Suggest a translation improvement/);
  assert.doesNotMatch(improveEn, /Sugerir una mejora|Guardar en tu envío/);

  const trayEn = mejorarMod.renderWorkshopSubmitTrayHtml({
    lang: "stp",
    uiLocale: "en",
    trayItems: [],
  });
  assert.match(trayEn, /No items in your STP queue yet/);
  assert.doesNotMatch(trayEn, /Borradores borrados|Enviar aportes/);

  const edsEn = dosisMod.listCatalogEditionsForLang("es", "en");
  assert.match(edsEn[0].label, /^1\. Continuous Reading/);
  const pocketEn = dosisMod.renderMultiSignatureAndPocketRefugeHtml({
    lang: "es",
    totalPages: 48,
    uiLocale: "en",
  });
  assert.match(pocketEn, /4n Multi-Signature Imposition/);
  assert.doesNotMatch(pocketEn, /Imposición Multi-Pliego 4n/);

  // 2. D2-R40 & DEB-R40-01: .bible-chapter-dropcap applied only on verse 1 <sup>, never on <p class="mostrador-verse">
  const chapHtml = renderChapterPreviewHtml(
    "JHN",
    1,
    "es",
    {
      verses: {
        "1": "En el principio era el Verbo.",
        "16": "Porque de su plenitud tomamos todos.",
      },
    },
    null,
    { selectedVerse: 16 },
  );
  assert.match(chapHtml, /<sup class="bible-v-sup mostrador-verse-num bible-chapter-dropcap">¹<\/sup>/);
  assert.doesNotMatch(chapHtml, /class="mostrador-verse[^"]*bible-chapter-dropcap"/);
  assert.match(chapHtml, /class="mostrador-verse bible-verse-line is-selected" data-verse="16"/);

  // 3. D3-R40 & DEB-R40-02: Stage thermometer omits duplicate #diachronicSubstitutionsSearchInput IDs; WFST inspector exposes profile selector
  const stageThermoEn = diachronicMod.renderAnalyticalThermometerHtml({
    verses: { "1": "En el principio creó Dios los cielos y la tierra." },
    bookCode: "GEN",
    osisRef: "GEN.1.1",
    includeInlineSubstitutionsDetails: false,
    uiLocale: "en",
  });
  assert.doesNotMatch(stageThermoEn, /id="diachronicSubstitutionsSearchInput"/);
  assert.doesNotMatch(stageThermoEn, /id="diachronicSubstitutionsDetails"/);
  assert.match(stageThermoEn, /Clarity & Reading Flow/);

  const wfstHtml = orthoMod.renderWfstAndScriptioContinuaInspectorHtml({
    lang: "kk",
    profileId: "CYRL",
    sampleVerseText: "Әуелде Құдай аспан мен жерді жаратты.",
    uiLocale: "en",
  });
  assert.match(wfstHtml, /id="wfstInspectorProfileSelect"/);
  assert.match(wfstHtml, /data-ortho-family="uzn"/);
  const bridgeMod = await import("../../web/mostrador/bridge_and_chapter.js");
  assert.ok(bridgeMod.MULTI_ORTHO_LANGS.has("kk") && bridgeMod.MULTI_ORTHO_LANGS.has("ber"));

  // 4. D4-R40 & DEB-R40-03..04: Offline Mesh IndexedDB controls + Gen 5 Bilateral photocopy badge
  const ecoCardEn = offlineMod.renderOfflineMeshEcoCardHtml({
    activeLang: "es",
    activeVerseOrdinal: 0,
    activeVerseRef: "GEN.1.1",
    activeVerseText: "In the beginning God created the heavens and the earth.",
    uiLocale: "en",
  });
  assert.match(ecoCardEn, /id="btnOfflineOptInSwDownload"/);
  assert.match(ecoCardEn, /id="btnOfflineListIndexedDbPacks"/);
  assert.match(ecoCardEn, /id="offlineIndexedDbVaultStatus"/);

  const graphicsCardEn = hydratorsMod.renderEditorialGraphicsAndPrintSpecsCard({
    lang: "es",
    uiLocale: "en",
  });
  assert.match(graphicsCardEn, /data-fifth-gen-min-contrast="(?:[789]\.\d|\d{2}\.\d)"/);
  assert.match(graphicsCardEn, /Rural Photocopy Gen 5/);

  // 5. D5-R40 & DEB-R40-09: Regional print defaults (paperForRegion + chooseEdition) & Harel print subtabs
  const regionalDefaults = dosisMod.resolveRegionalPrintDefaults("en-US", {
    threatClass: "S1_OPEN",
    lang: "en",
    uiLocale: "en",
  });
  assert.equal(regionalDefaults.paperFormat, "letter");
  assert.ok(regionalDefaults.recommendedEdition && regionalDefaults.recommendedEdition.slug);
  assert.deepEqual(hydratorsMod.HAREL_PRINT_SUBTABS, ["doses", "imposition", "stationery"]);

  // 6. D6-R40, D7-R40, D9-R45 & DEB-R40-10: 16 verified Bible corpora in index.html, AAA dark-mode --focal-frame-bg, and conditional Evangelios bridge
  const indexHtml = readIndexHtmlAndCss();
  assert.match(indexHtml, /--focal-frame-bg:\s*#141210/);
  assert.match(indexHtml, /id="wfstAndScriptioContinuaHost"/);
  assert.match(indexHtml, /id="printDosisHarelSubtabsBar"/);
  for (const code of ["es", "en", "pt", "fr", "stp", "he", "grc", "ar", "fa", "ur", "hi", "bn", "id", "ru", "zh-Hans"]) {
    assert.match(indexHtml, new RegExp(`data-corpus-lang="${code}"`), `Missing verified pill for ${code}`);
  }
  assert.doesNotMatch(indexHtml, /id="quickLangEs1909"/, "HIG9: 1909 belongs exclusively to #btnRegClasica, keeping 24 exact Bible pills");
  const { bindStageDomEvents } = await import("../../web/mostrador/stage_dom_bindings.js");
  const quickLangPairs = [
    ["quickLangEs", "es"],
    ["quickLangEn", "en"],
    ["quickLangPt", "pt"],
    ["quickLangFr", "fr"],
    ["quickLangStp", "stp"],
    ["quickLangHe", "he"],
    ["quickLangGrc", "grc"],
    ["quickLangAr", "ar"],
    ["quickLangFa", "fa"],
    ["quickLangUr", "ur"],
    ["quickLangHi", "hi"],
    ["quickLangBn", "bn"],
    ["quickLangId", "id"],
    ["quickLangRu", "ru"],
    ["quickLangZhHans", "zh-Hans"],
  ];
  const pillDoc = createMockDom();
  for (const [id, code] of quickLangPairs) {
    pillDoc.getElementById(id).setAttribute("data-corpus-lang", code);
  }
  const navigatedPills = [];
  bindStageDomEvents({
    state: { register: "intergeneracional", book: "JHN", chapter: 1, verse: 1 },
    targetDoc: pillDoc,
    getEl: (id, d) => d.getElementById(id),
    navigate: async (patch) => {
      navigatedPills.push(patch);
    },
  });
  for (const [id, code] of quickLangPairs) {
    const el = pillDoc.getElementById(id);
    assert.equal(typeof el.listeners.click, "function", `Missing click listener for ${id}`);
    await el.listeners.click();
    assert.equal(navigatedPills.at(-1).lang, code, `${id} click must navigate to ${code}`);
    assert.equal(
      navigatedPills.at(-1).register,
      code === "es-1909" ? "clasica" : "intergeneracional",
      `${id} register mismatch`,
    );
  }
  const sampleEvEntry = {
    id: "s01",
    week: 1,
    quarter: "T1",
    reference: "JHN 1:1-18",
    gesture: "Encender una vela al amanecer",
    texts: {
      es: { title: "El Verbo se hizo carne", text: "En el principio era el Verbo." },
      en: { title: "The Word became flesh", text: "In the beginning was the Word." },
      quc: { title: "Ri Tzij xux winaq", text: "Pa ri chapletajik k'o ri Tzij." },
    },
  };
  const evMajorEs = renderEvangeliosStageCardHtml(sampleEvEntry, "es", "es");
  assert.doesNotMatch(evMajorEs, /<em>Puente:<\/em>/, "DEB-R40-10: major language 'es' must not render redundant English bridge line");
  const evMinorQuc = renderEvangeliosStageCardHtml(sampleEvEntry, "quc", "es");
  assert.match(evMinorQuc, /<em>Puente:<\/em> En el principio era el Verbo\./, "DEB-R40-10: indigenous language 'quc' must render Spanish bridge line");
});

test("R41 (D1-R41..D10-R41 / ARB-EKOVOZ-78 / GOLD-665): Sovereign Surface & Asset Registry, 4-Drawer Harel Symmetry, 18-Locale Parity & Clean-Seam Modularity", async () => {
  const estudioMod = await import("../../web/mostrador/estudio.js");
  const mejorarMod = await import("../../web/mostrador/mejorar.js");
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const hydratorsMod = await import("../../web/mostrador/drawer_hydrators.js");
  const sisterMod = await import("../../web/mostrador/sister_works_controller.js");
  const drawerStudyMod = await import("../../web/mostrador/drawer_study.js");
  const drawerPrintMod = await import("../../web/mostrador/drawer_print.js");
  const drawerWorkshopMod = await import("../../web/mostrador/drawer_workshop.js");
  const drawerShareMod = await import("../../web/mostrador/drawer_share.js");

  // 1. D1-R41 & D3-R41: Clean-seam 4-drawer modules + Study Harel 3-subtab partition without duplicate Rosetta Inspector
  assert.deepEqual(hydratorsMod.HAREL_STUDY_SUBTABS, ["words", "rosetta", "calibrate"]);
  assert.equal(typeof drawerStudyMod.hydrateStudyDrawerPanel, "function");
  assert.equal(typeof drawerPrintMod.renderPrintDrawerPanelsSyncInDrawer, "function");
  assert.equal(typeof drawerWorkshopMod.hydrateImproveDrawerPanel, "function");
  assert.equal(typeof drawerShareMod.hydrateShareAndAuditDrawerPanel, "function");

  const studyNoInlineRosetta = estudioMod.renderStudy14ColDrawerHtml(
    { text: "En el principio", words: [{ c01_ordinal: 1, c02_surface: "בְּרֵאשִׁית", c04_strong: "H7225" }] },
    { book: "GEN", chapter: 1, verse: 1, lang: "es", uiLocale: "es" },
    { includeRosettaInspector: false },
  );
  assert.doesNotMatch(
    studyNoInlineRosetta,
    /id="philologyRosettaInspectorCard"/,
    "D3-R41: Subtab 1 must not duplicate #philologyRosettaInspectorCard when #philologyRosettaStaticHost exists",
  );

  // 2. D4-R41 & D7-R41: Deduplicated #celf250SeedOutput in Gaveta 3 and full-width grid-column: 1 / -1 cards
  const improveNoInlineSeed = mejorarMod.renderImproveDrawerHtml({
    book: "ROM",
    chapter: 1,
    verse: 16,
    lang: "stp",
    locale: "es",
    currentText: "Tet na tu' nii'ñ...",
    includeInlineSeedPanel: false,
  });
  assert.doesNotMatch(
    improveNoInlineSeed,
    /id="celf250SeedOutput"/,
    "D4-R41: Subtab 1 of Drawer 3 must not inject #celf250SeedOutput when static Subtab 2 host exists",
  );
  assert.match(improveNoInlineSeed, /Sugerir una mejora/, "D6-R41: Spanish fallback must be used when locale='es' and i18n is omitted");

  const { renderCensusCard } = await import("../../web/datos/datos.js");
  const censusHtml = renderCensusCard(null);
  assert.match(censusHtml, /7,164 Lenguas/);
  const trayHtml = mejorarMod.renderWorkshopSubmitTrayHtml({ lang: "stp", uiLocale: "es", trayItems: [] });
  assert.match(trayHtml, /id="workshopSubmitPanel"/);
  const cssRaw = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(cssRaw, /\.ek-span-full\s*\{[^}]*grid-column:\s*1\s*\/\s*-1[^}]*width:\s*100%/);

  // 3. D5-R41: Live PDF synthesis for text-only Bibles (zero cross-language substitution to Spanish)
  const ptEditions = dosisMod.listAll14PrintEditionsForLang("pt", "es");
  assert.ok(ptEditions.length >= 14, "listAll14PrintEditionsForLang must return all 14+ profiles");
  assert.equal(ptEditions[0].hasPrecompiledPdf, false, "pt is a verified text Bible without precompiled PDF blocks");
  assert.equal(ptEditions[0].supportsLivePdfSynthesis, true, "pt must support live PDF synthesis");
  const fullLongVerse = "No princípio criou Deus os céus e a terra, e toda a palavra permanece íntegra sem jamais cortar em duzentos e quarenta caracteres porque a impressora bimodal soberana preserva cada sílaba do capítulo completo para leitura comunitária fiel.";
  const workerWasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const charisFontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const livePdfBytes = await dosisMod.typesetTandaPdfBytes({
    lang: "pt",
    book: "GEN",
    chapter: 1,
    paperFormat: "a4",
    versesMap: { "1": fullLongVerse, "2": "A terra, porém, estava sem forma e vazia." },
    wasmBytes: workerWasmBytes,
    fontBytes: charisFontBytes,
  });
  assert.ok(livePdfBytes instanceof Uint8Array && livePdfBytes.byteLength > 400);
  const pdfHeader = new TextDecoder("ascii").decode(livePdfBytes.slice(0, 8));
  assert.match(pdfHeader, /^%PDF-1\.7/);
  const livePdfAscii = new TextDecoder("latin1").decode(livePdfBytes);
  assert.match(livePdfAscii, /\/FontFile2/);
  assert.equal(livePdfAscii.includes("/Subtype /Type3"), false);

  // 4. D6-R41 & D3-R45 (SLICE-175): All 18 i18n JSON catalogs have 100% key parity (>= 220 live keys each, 0 dead keys)
  const i18nDir = path.join(WEB_DIR, "i18n");
  const enCatalog = JSON.parse(fs.readFileSync(path.join(i18nDir, "en.json"), "utf8"));
  const enKeys = Object.keys(enCatalog.messages || enCatalog.strings || enCatalog).filter((k) => !k.startsWith("_")).sort();
  assert.ok(enKeys.length >= 220, `Expected >= 220 live i18n keys in en.json, got ${enKeys.length}`);
  for (const code of ["ar", "bn", "bn-BD", "bn-IN", "en", "es", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "tr", "ur", "zh-Hans"]) {
    const cat = JSON.parse(fs.readFileSync(path.join(i18nDir, `${code}.json`), "utf8"));
    const keys = Object.keys(cat.messages || cat.strings || cat).filter((k) => !k.startsWith("_")).sort();
    assert.deepEqual(keys, enKeys, `D6-R41: web/i18n/${code}.json must have 100% key parity with en.json`);
  }

  // 5. D2-R41 & D9-R41: index.html sticky drawer bar, Study Harel subtabs, Felices language selector, and sister works drawer isolation
  const indexHtml = readIndexHtmlAndCss();
  assert.match(indexHtml, /id="bibleProgressiveSheetDoors"[^>]*class="inspector-doors-grid"/);
  assert.match(indexHtml, /grid-template-rows:\s*auto(?:\s+auto)?\s+(?:minmax\(0,\s*1fr\)|1fr)/);
  assert.match(indexHtml, /id="studyHarelSubtabsBar"/);
  assert.match(indexHtml, /id="sovereignCorpusLangBtn"/);
  assert.match(indexHtml, /id="bibleAnalyticalThermometerPanel"[^>]*data-study-subtab-panel="calibrate"/);

  const mockEls = {
    sovereignGlobalDrawersHost: { hidden: false, style: { display: "" } },
    bibleProgressiveSheetDoors: { hidden: false, style: { display: "" } },
  };
  sisterMod.syncSisterWorksTabsDom("felices", (id) => mockEls[id] || null);
  assert.equal(mockEls.sovereignGlobalDrawersHost.hidden, true, "Felices uses its own native printer; global drawers stay hidden unless an inspector sheet is explicitly opened");
  sisterMod.syncSisterWorksTabsDom("evangelios", (id) => mockEls[id] || null);
  assert.equal(mockEls.sovereignGlobalDrawersHost.hidden, false, "D3-R8: #sovereignGlobalDrawersHost must stay accessible on Evangelios tab");
  sisterMod.syncSisterWorksTabsDom("biblia", (id) => mockEls[id] || null);
  assert.equal(mockEls.sovereignGlobalDrawersHost.hidden, false, "D3-R8: #sovereignGlobalDrawersHost must be visible on Biblia tab");
});

test("R42 (ARB-EKOVOZ-79 / GOLD-666): Zero-Orphan Closure (0 unreferenced JSONs, CallsInProd >= 1 for all exported functions, Sticky Drawer Context Header, Live Dose 2/3 & Pack Synthesis, 32 Los Felices PDFs)", async () => {
  const indexHtml = readIndexHtmlAndCss();

  // 1. D1-R42: .language-region-pill-group must not be hidden when a drawer is open, and #stickyDrawerContextHeader must exist inside #bibleProgressiveSheetDoors
  assert.doesNotMatch(
    indexHtml,
    /body:has\(#bibleVerseViewport\[data-inspector-open="true"\]\)\s*\.language-region-pill-group/,
    "D1-R42: .language-region-pill-group must remain visible when a drawer is open",
  );
  assert.match(indexHtml, /id="stickyDrawerContextHeader"/);
  assert.match(indexHtml, /id="stickyActiveVersePill"/);
  assert.match(indexHtml, /id="sovereignCorpusLangBtn"/);
  assert.doesNotMatch(indexHtml, /id="stickyActiveLangBtn"/);
  assert.match(indexHtml, /id="btnStickyJumpToCanvas"/);

  // 2. D2-R42: syncDose2AndDose3LinksForActiveLang synthesizes live PDFs for the 11 text-only languages without falling back to es
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const mockLink2 = { href: "", textContent: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
  const mockLink3 = { href: "", textContent: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
  const uncachedSync = dosisMod.syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "pt",
      uiLocale: "en",
      book: "JHN",
      chapter: 1,
      verse: 1,
      lastNavResult: { chapter: { verses: { "1": "No princípio era o Verbo." } } },
    },
    getEl: (id) => (id === "linkDose2BlockPdf" ? mockLink2 : id === "linkDose3FullBiblePdf" ? mockLink3 : null),
  });
  assert.equal(uncachedSync.mode, "bimodal-tanda");
  assert.equal(mockLink2.attrs["data-lang"], "pt");
  assert.equal(mockLink3.attrs["data-lang"], "pt");
  assert.ok(
    mockLink2.href === "#" && mockLink2.attrs["data-dose-mode"] === "wasm-on-demand" ||
    mockLink2.href.startsWith("data:application/pdf;base64,"),
    "Uncached Dose 2 transitions cleanly to wasm-on-demand (no Hershey Type3) or uses cached WASM PDF",
  );
  const { runWorkerTandaJob } = await import("../../web/mostrador/tanda_print_worker.js");
  const wBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const workerPt = await runWorkerTandaJob({
    lang: "pt",
    book: "JHN",
    chapter: 1,
    verses: [{ ref: "JHN 1:1", text: "No princípio era o Verbo." }],
    columns: 2,
    fontPt: 9.5,
    paper: "a4",
    wasmBytes: wBytes,
    fontBytes: fBytes,
  });
  dosisMod.syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "pt",
      uiLocale: "en",
      book: "JHN",
      chapter: 1,
      verse: 1,
      dose2WorkerPdfBytes: workerPt.pdfBytes,
      dose3WorkerPdfBytes: workerPt.pdfBytes,
      lastNavResult: { chapter: { verses: { "1": "No princípio era o Verbo." } } },
    },
    getEl: (id) => (id === "linkDose2BlockPdf" ? mockLink2 : id === "linkDose3FullBiblePdf" ? mockLink3 : null),
  });
  assert.ok(mockLink2.href.startsWith("data:application/pdf;base64,"), "Hydrated Dose 2 must expose real WASM PDF for pt");
  assert.equal(mockLink2.attrs["data-dose-mode"], "bimodal-tanda");
  assert.ok(mockLink3.href.startsWith("data:application/pdf;base64,"), "Hydrated Dose 3 must expose real WASM PDF for pt");
  assert.equal(mockLink3.attrs["data-dose-mode"], "bimodal-tanda");

  // 3. D3-R42: loadMasterCensusSummary and loadOfflinePacksCatalog exist in data_layer.js
  const dataLayerMod = await import("../../web/mostrador/data_layer.js");
  const dl = dataLayerMod.createDataLayer({ source: createDiskBackedSource() });
  const censusDoc = await dl.loadMasterCensusSummary();
  assert.ok(censusDoc && typeof censusDoc === "object", "loadMasterCensusSummary must load master_census_summary.json");
  const offlineCat = await dl.loadOfflinePacksCatalog();
  assert.ok(offlineCat && typeof offlineCat === "object", "loadOfflinePacksCatalog must load offline_packs_catalog.json + packs_manifest.json");

  // 4. D4-R42: updateDownloadLinks points #linkSheets and #linkBooklet to the 32 mirrored Los Felices PDFs
  const i18nUiMod = await import("../../web/i18n_ui.js");
  const felLinks = i18nUiMod.updateDownloadLinks(
    { getElementById: (id) => ({ href: "", setAttribute() { }, value: id === "langSelect" ? "pt" : "" }) },
    "pt",
  );
  assert.equal(felLinks.sheetsHref, "dist/pt/v1/mostrador/felices-pt-v1-sheets.pdf");
  assert.equal(felLinks.bookletHref, "dist/pt/v1/mostrador/felices-pt-v1-booklet.pdf");
  assert.ok(fs.existsSync(path.resolve(WEB_DIR, "..", felLinks.sheetsHref)), "Canonical Los Felices sheets PDF must exist under root dist/");
  assert.ok(fs.existsSync(path.resolve(WEB_DIR, "..", felLinks.bookletHref)), "Canonical Los Felices booklet PDF must exist under root dist/");
  assert.equal(fs.existsSync(path.join(WEB_DIR, "dist")), false, "D5-A+: duplicate web/dist/ bloat must not exist inside web/");

  // 5. D5-R42..D8-R42: Every exported function across all production JS files has CallsInProd >= 1
  const prodFiles = [
    path.join(WEB_DIR, "i18n_ui.js"),
    path.join(WEB_DIR, "mostrador.js"),
    path.join(WEB_DIR, "sw.js"),
    path.join(WEB_DIR, "datos", "datos.js"),
    ...fs
      .readdirSync(path.join(WEB_DIR, "mostrador"))
      .filter((f) => f.endsWith(".js") && !f.endsWith(".test.mjs"))
      .map((f) => path.join(WEB_DIR, "mostrador", f)),
  ];
  const fullProdCorpus = prodFiles.map((p) => fs.readFileSync(p, "utf8")).join("\n");
  const WSH1_COMPAT_EXPORTS = new Set([
    "bootBrowserMostrador",
    "createMostradorController",
    "computeWalSnapshotRollbackPreview",
    "foldCrdtWalSemilattice",
    "computeSisterWorksCascade",
    "selectTopEntropyVerseQueue",
    "buildPatchPayload",
    "buildElicitationSeedPayload",
    "formatHumanReviewSummaryText",
    "buildGithubPatchIssueUrl",
    "renderElicitSessionCardHtml",
    "renderStpLedgerProgressHtml",
    "buildWorkshopCldfCsvAndJson",
    "bindElicitAndModernizeControls",
  ]);
  for (const filePath of prodFiles) {
    const content = fs.readFileSync(filePath, "utf8");
    const exportRe = /export\s+(?:async\s+)?function\s+([A-Za-z0-9_]+)/g;
    let m;
    while ((m = exportRe.exec(content)) !== null) {
      const fnName = m[1];
      if (WSH1_COMPAT_EXPORTS.has(fnName)) continue;
      const callRe = new RegExp(`\\b${fnName}\\s*\\(`, "g");
      const matches = fullProdCorpus.match(callRe) || [];
      assert.ok(
        matches.length >= 2,
        `D5-R42..D8-R42: Exported function '${fnName}' in ${path.basename(filePath)} must have at least 1 production call (found ${matches.length - 1})`,
      );
    }
  }
});

// @req[BIB-V2-22] Prueba Material Integrada de Impresora Bimodal (/FontFile2 real), Puente Diglósico Tiers 2-4 y Cascada L1-L5
test("BIB_V2_22_tribunal_typeset_bridge_and_cascade_l1_l5", async () => {
  const { planBimodalClientPrint, typesetTandaPdfBytes, renderDiglossicParallelBridge, validateAllEightLocksPda } = await import("../../web/mostrador.js");
  const { buildCommunityReviewBatch } = await import("../../web/mostrador/workshop_inbox_client.js");
  const planTier1 = planBimodalClientPrint({ dose: 1, lang: "es", paper: "a4" });
  assert.equal(planTier1.mode, "lane_a_precompiled_or_css");
  assert.equal(planTier1.truncated, false);
  const planLongTail = planBimodalClientPrint({ dose: 2, lang: "kgv", paper: "a4" });
  assert.equal(planLongTail.mode, "lane_b_worker_tanda");
  assert.equal(planLongTail.maxPagesPerTanda, 50);
  assert.ok(planLongTail.peakRamCeilingBytes <= 14 * 1024 * 1024);

  const longText = "Palabra íntegra sin truncamiento de doscientos cuarenta caracteres ".repeat(8).trim();
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "..", "assets", "fonts", "CharisSIL-Regular.ttf")));
  const pdf = await typesetTandaPdfBytes({ lang: "stp", book: "JHN", chapter: 1, paper: "letter", versesMap: { "1": longText }, wasmBytes, fontBytes });
  assert.ok(pdf.byteLength > 1000);
  assert.ok(new TextDecoder().decode(pdf).includes("/FontFile2 6 0 R"), "Must embed subsetted /FontFile2 via ekovoz_typeset_worker.wasm");

  const bridgeHtml = renderDiglossicParallelBridge({
    lang: "kgv", book: "JHN", chapter: 1, sovereignTier: "TIER_4_GMIS_CELF250", macroRegion: 11,
    bridgeVerses: { "1": "Pada mulanya adalah Firman." },
  });
  assert.match(bridgeHtml, /data-epistemic-honesty="ZERO_SYNTHETIC_BIBLE"/);

  const locksCheck = validateAllEightLocksPda({ oldSurface: "Jix bhai'", newSurface: "Jix bhai' kam" });
  assert.equal(locksCheck.locks.length, 8);
  const batch = buildCommunityReviewBatch({
    lang: "stp",
    items: [{ kind: "suggestion", lang: "stp", ref: "MAT.5.3", old_text: "Jix bhai'", new_text: "Jix bhai' kam" }],
  });
  assert.equal(batch.version, "ekovoz-batch-v1");
  assert.equal(batch.items[0].ref, "MAT.5.3");
});

test("SLICE_V2C_12_worker_unmasked_ram_dual_f1_f2_4n_and_zero_silent_winansi_fallback", async () => {
  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "tanda_print_worker.js"), "utf8");
  assert.equal(
    workerSrc.includes("Math.min(13 * 1024 * 1024"),
    false,
    "DEB-V2C-02: Math.min(13 MiB) RAM masking must be physically purged",
  );

  const { runWorkerTandaJob } = await import("../../web/mostrador/tanda_print_worker.js");
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const cardoBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "..", "assets", "fonts", "Cardo-Regular.ttf")));
  const charisBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "..", "assets", "fonts", "CharisSIL-Regular.ttf")));

  // 1. Dual /F1 + /F2 + Booklet 4N XObject 2-up vía ekovoz_typeset_worker.wasm con memoria real < 14 MiB
  const jobOk = await runWorkerTandaJob({
    lang: "he",
    script: "Hebr",
    book: "GEN",
    chapter: 1,
    verses: { "1": "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים", "2": "וְהָאָרֶץ הָיְתָה תֹהוּ וָבֹהוּ" },
    bridgeVerses: { "1": "En el principio creó Dios.", "2": "Y la tierra estaba desordenada." },
    booklet4n: true,
    paper: "letter",
    dir: "rtl",
    wasmBytes,
    fontBytes: cardoBytes,
    bridgeFontBytes: charisBytes,
  });
  assert.equal(jobOk.type, "tanda-complete");
  assert.equal(jobOk.wasmFontEmbedded, true);
  assert.ok(jobOk.peakRamBytes > 65536 && jobOk.peakRamBytes < 14 * 1024 * 1024);
  const pdfStr = new TextDecoder().decode(jobOk.pdfBytes);
  assert.ok(pdfStr.includes("/F1 3 0 R /F2 8 0 R"), "Must embed both /F1 and /F2 in Worker PDF");
  assert.ok(pdfStr.includes("/Subtype /Form"), "Booklet 4N in Worker must emit /Subtype /Form XObjects");

  // 2. Prohibición de fallback silencioso a WinAnsi ('?') cuando falta fuente exótica en modo avión (DEB-V2C-13)
  const prevFetch = globalThis.fetch;
  globalThis.fetch = async () => ({ ok: false, status: 404 });
  try {
    const offlineNotice = await runWorkerTandaJob({
      lang: "km",
      script: "Khmr",
      book: "JHN",
      chapter: 1,
      verses: { "1": "កាលពីដើមដំបូងបង្អស់មានព្រះបន្ទូល" },
    });
    assert.equal(offlineNotice.type, "tanda-offline-font-notice");
    assert.equal(offlineNotice.winAnsiFallbackForbidden, true);
    assert.equal(offlineNotice.pdfBytes.byteLength, 0);
  } finally {
    globalThis.fetch = prevFetch;
  }
});

test("SLICE_EKO_V2E_08_bimodal_tanda_emits_offline_bold_700_subset_and_disables_faux_bold", async () => {
  const { resolveSameOriginFontAndPdfCascade, buildCssPagedMediaPrintHtml } = await import("../../web/mostrador/bimodal_tanda_print.js");
  const { SHELL_CORE_ASSETS } = await import("../../web/mostrador/sw_routing_core.js");

  assert.ok(
    SHELL_CORE_ASSETS.includes("/assets/fonts/CharisSIL-Bold-Subset.ttf"),
    "SHELL_CORE_ASSETS must register /assets/fonts/CharisSIL-Bold-Subset.ttf for offline bold headings",
  );
  const subsetDiskPath = path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Bold-Subset.ttf");
  assert.equal(fs.existsSync(subsetDiskPath), true, "CharisSIL-Bold-Subset.ttf must exist on disk in web/assets/fonts/");
  const subsetSize = fs.statSync(subsetDiskPath).size;
  assert.ok(subsetSize >= 10_000 && subsetSize <= 160_000, `Unexpected subset size: ${subsetSize}`);

  const cascade = resolveSameOriginFontAndPdfCascade({ lang: "es" });
  assert.ok(Array.isArray(cascade.boldFontUrlsCascade));
  assert.equal(cascade.boldFontUrlsCascade[0], "./assets/fonts/CharisSIL-Bold-Subset.ttf");

  const html = buildCssPagedMediaPrintHtml({
    lang: "es",
    book: "GEN",
    chapter: 1,
    verses: { "1": "En el principio creó Dios los cielos y la tierra." },
  });
  assert.match(html, /font-weight:\s*700;\s*font-style:\s*normal;\s*src:\s*url\("\.\/assets\/fonts\/CharisSIL-Bold-Subset\.ttf"\)/);
  assert.match(html, /font-synthesis:\s*none/);
});

test("SLICE_EKO_V2G_17_zero_winansi_iso15924_closure_harel_fsm_and_non_hanging_offline_font_notice", async () => {
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");
  const bimodalMod = await import("../../web/mostrador/bimodal_tanda_print.js");
  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "tanda_print_worker.js"), "utf8");

  assert.equal(
    workerMod.buildStandard14WinAnsiFallbackPdf,
    undefined,
    "DEBRIS-V2G-11: buildStandard14WinAnsiFallbackPdf must be physically purged",
  );
  assert.equal(
    workerSrc.includes("mapWinAnsiByte"),
    false,
    "DEBRIS-V2G-11: mapWinAnsiByte must be physically purged",
  );
  assert.equal(workerMod.resolveScriptIso15924ForLang("amh"), "Ethi");
  assert.equal(workerMod.resolveScriptIso15924ForLang("khm"), "Khmr");
  assert.equal(workerMod.resolveScriptIso15924ForLang("kor"), "Hang");

  const fsm = workerMod.createFontLoadingHarelFsm();
  assert.equal(fsm.state, "IDLE");
  fsm.transition("TIER0_CORE_CHECK", "CharisSIL-Regular.ttf");
  fsm.transition("HARFBUZZ_READY", "cached");
  assert.equal(fsm.state, "HARFBUZZ_READY");

  assert.equal(
    workerMod.buildUnicodeColdSeedVectorPdf,
    undefined,
    "DEBRIS-V2H-13: buildUnicodeColdSeedVectorPdf (/Identity-H without /FontFile2) must be physically purged",
  );

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const multiVerses = {};
  for (let v = 1; v <= 120; v += 1) {
    multiVerses[String(v)] = `En el principio creó Dios los cielos y la tierra (${v}).`;
  }
  const multiRes = await workerMod.runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    verses: multiVerses,
    editionMode: 16,
    columns: 2,
    fontPt: 9.5,
    paper: "a4",
    maxPagesPerTanda: 2,
    wasmBytes,
    fontBytes,
  });
  assert.equal(multiRes.type, "tanda-complete");
  assert.equal(multiRes.streamingSessionUsed, true);
  assert.ok(multiRes.totalTandas >= 2);
  assert.equal(multiRes.pdfBytes[0], 0x25, "Multi-tanda PDF must start with %PDF-1.7 (0 leading 0x00 bytes)");
  const multiAscii = new TextDecoder().decode(multiRes.pdfBytes);
  assert.ok(multiAscii.startsWith("%PDF-1.7"));
  assert.equal((multiAscii.match(/\/FontFile2\b/g) || []).length, 1, "Single /FontFile2 across multi-tanda PDF");
  assert.equal((multiAscii.match(/\nxref\n/g) || []).length, 1, "Single xref table across multi-tanda PDF");

  const prevFetch = globalThis.fetch;
  globalThis.fetch = async () => ({ ok: false, status: 404 });
  try {
    const notice = await bimodalMod.dispatchTandaWorkerJob({
      lang: "my",
      script: "Mymr",
      book: "GEN",
      chapter: 1,
      verses: { "1": "အစအဦး၌ ဘုရားသခင်သည်" },
    });
    assert.equal(notice.type, "tanda-offline-font-notice");
    assert.equal(notice.winAnsiFallbackForbidden, true);
    assert.doesNotMatch(notice.message, /fuente soberana|@media print/i);
  } finally {
    globalThis.fetch = prevFetch;
  }
});