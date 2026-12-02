import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");
const INDEX_HTML = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
const MOSTRADOR_CSS = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"), "utf8");

test("SLICE_R8A_01: R9 flat <details> accordions (depth<=2, DEB-R9-01 jump bars purged) and Felices 32 PDFs promoted above fold", () => {
  assert.doesNotMatch(INDEX_HTML, /id="studyRosettaJumpBar"/);
  assert.doesNotMatch(INDEX_HTML, /id="studyCalibrateJumpBar"/);
  assert.doesNotMatch(INDEX_HTML, /id="printImpositionJumpBar"/);
  assert.match(INDEX_HTML, /id="studyStrataPanelsHost"[^>]*data-study-subtab-panel="rosetta"/);
  assert.match(INDEX_HTML, /id="studyOnomasticonAccordion"[^>]*class="r9-stratum-accordion"/);
  assert.match(INDEX_HTML, /id="studyFormulaicParallelsHost"/);
  assert.match(INDEX_HTML, /id="studyOrthographyAccordion"[^>]*class="r9-stratum-accordion"[^>]*data-study-subtab-panel="calibrate"/);

  const felStart = INDEX_HTML.indexOf('id="felicesSovereignSection"');
  const felEnd = INDEX_HTML.indexOf('id="evangeliosSovereignSection"');
  const felSlice = INDEX_HTML.slice(felStart, felEnd);
  assert.ok(felSlice.indexOf('id="linkSheets"') < felSlice.indexOf('id="felicesSocraticWonderCard"'));
  assert.match(felSlice, /id="felicesSocraticWonderCard"[^>]*\bhidden\b/);
  assert.doesNotMatch(felSlice, /id="btnFelicesOpticalShare"/);

  const cssBytes = Buffer.byteLength(MOSTRADOR_CSS, "utf8");
  assert.ok(cssBytes < 62000, `mostrador.css (${cssBytes} B) must stay < 62,000 B`);
  assert.equal(MOSTRADOR_CSS.includes("!important"), false);
  assert.match(INDEX_HTML, /id="bibleMainHeading"[^>]*>Holy Scriptures</);
  assert.doesNotMatch(INDEX_HTML, /id="printFirstStageRibbon"/);
  assert.doesNotMatch(INDEX_HTML, /id="btnQuickPrintStage"/);
  assert.match(INDEX_HTML, /id="btnCorpusTabBibles"/);
  assert.match(INDEX_HTML, /id="btnCorpusTabExplorer"/);
  assert.ok((INDEX_HTML.match(/<details\b/g) || []).length <= 10);
});

test("SLICE_R8A_02: UI Locale (#ulsTriggerBtn/#langSelect) decoupled in Top Bar, Register in Corpus Drawer & purified Aa Popover (HIG13)", () => {
  const topStart = INDEX_HTML.indexOf('id="sovereignTopBar"');
  const aaStart = INDEX_HTML.indexOf('id="appearancePopover"');
  const aaEnd = INDEX_HTML.indexOf('id="bibleLanguageAndRegisterDrawer"');
  const topSlice = INDEX_HTML.slice(topStart, aaStart);
  const aaSlice = INDEX_HTML.slice(aaStart, aaEnd);
  assert.match(topSlice, /id="btnAppearanceMenu"/);
  assert.doesNotMatch(topSlice, /id="workspaceModeSwitch"/);
  assert.doesNotMatch(topSlice, /id="ulsTriggerBtn"/);
  assert.match(aaSlice, /id="ulsTriggerBtn"/);
  assert.match(aaSlice, /id="langSelect"/);
  assert.doesNotMatch(aaSlice, /id="bibleRegisterSelector"/);
  assert.match(aaSlice, /id="btnThemeLight"/);
  assert.match(aaSlice, /id="toggleRollMode"/);

  const compStart = INDEX_HTML.indexOf('id="bibleCoordinateCompassModal"');
  const compEnd = INDEX_HTML.indexOf('id="felicesSovereignSection"');
  const compSlice = INDEX_HTML.slice(compStart, compEnd);
  assert.match(compSlice, /id="btnCompassTabBooks"/);
  assert.match(compSlice, /id="btnCompassTabTrails"/);
  assert.match(compSlice, /id="bibleLifeTrails"/);

  const corpusStart = aaEnd;
  const corpusEnd = INDEX_HTML.indexOf('id="bibleSovereignSection"');
  const corpusSlice = INDEX_HTML.slice(corpusStart, corpusEnd);
  assert.match(corpusSlice, /id="bibleRegisterSelector"/);
  assert.match(corpusSlice, /id="btnRegClasica"/);
  assert.match(corpusSlice, /id="bibleBridgeLangSelect"/);
  assert.doesNotMatch(corpusSlice, /id="langSelect"/);
  assert.doesNotMatch(corpusSlice, /id="bibleLifeTrails"/);
});

test("SLICE_R8A_03_04: Global drawers accessible across all 3 works and gn/quc/bn-BD/bn-IN exposed in Corpus", async () => {
  const compMod = await import("../../web/mostrador/surface_compositor.js");
  const sisterMod = await import("../../web/mostrador/sister_works_controller.js");

  const mk = (id) => ({ id, hidden: true, attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); }, getAttribute(k) { return this.attrs[k] ?? null; }, classList: { toggle() { } } });
  const fakeEls = new Map([
    ["bibleSovereignSection", mk("bibleSovereignSection")],
    ["felicesSovereignSection", mk("felicesSovereignSection")],
    ["evangeliosSovereignSection", mk("evangeliosSovereignSection")],
    ["sovereignGlobalDrawersHost", mk("sovereignGlobalDrawersHost")],
    ["tabWorkBiblia", mk("tabWorkBiblia")],
    ["tabWorkFelices", mk("tabWorkFelices")],
    ["tabWorkEvangelios", mk("tabWorkEvangelios")],
  ]);
  const fakeDoc = { getElementById: (id) => fakeEls.get(id) || null, querySelectorAll: () => [] };

  compMod.projectSurfaceLayoutFromState({ activeWork: "felices", activeSheet: null }, fakeDoc, (id) => fakeEls.get(id) || null);
  assert.equal(fakeEls.get("sovereignGlobalDrawersHost").hidden, true);
  compMod.projectSurfaceLayoutFromState({ activeWork: "felices", activeSheet: "share" }, fakeDoc, (id) => fakeEls.get(id) || null);
  assert.equal(fakeEls.get("sovereignGlobalDrawersHost").hidden, false);
  sisterMod.syncSisterWorksTabsDom("evangelios", (id) => fakeEls.get(id) || null);
  assert.equal(fakeEls.get("sovereignGlobalDrawersHost").hidden, false);

  assert.match(INDEX_HTML, /id="corpusWorkLanguagesBar"/);
  assert.match(INDEX_HTML, /data-corpus-lang="gn"/);
  assert.match(INDEX_HTML, /data-corpus-lang="bn-BD"/);
  assert.match(INDEX_HTML, /<option value="gn">/);
});

test("SLICE_R8A_09_10_11: Quine HTML CTA, SSOT A4/Letter parity, font-size readout, Sauvola open, Duplex promoted", async () => {
  assert.match(INDEX_HTML, /id="btnShareQuine"[^>]*>Export portable HTML copy \(USB \/ Bluetooth\)/);
  assert.match(INDEX_HTML, /<output[^>]*id="kindleFontSizeValue"/);
  assert.match(INDEX_HTML, /id="photocopyResilienceUnifiedSection"/);

  const duplexPos = INDEX_HTML.indexOf('id="duplexAssistantPanel"');
  const bookletPos = INDEX_HTML.indexOf('id="impositionBookletPreviewHost"');
  assert.ok(duplexPos > 0 && bookletPos > 0 && duplexPos < bookletPos, "duplexAssistantPanel must precede impositionBookletPreviewHost");

  const { ensureDirectEditionsAndGrambankControls } = await import("../../web/mostrador/print_config_projector.js");
  const { renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");

  const cfgEl = { innerHTML: "", children: [], appendChild(c) { this.children.push(c); } };
  const barWrap = { id: "direct14Plus2EditionBar", innerHTML: "", className: "" };
  const fakeEls = new Map([
    ["bibleKindleConfigurator", cfgEl],
    ["direct14Plus2EditionBar", barWrap],
  ]);
  ensureDirectEditionsAndGrambankControls({
    state: { uiLocale: "es", columns: 2, fontSizePt: 9.5, paperFormat: "letter", edition: "02_2col_pastoral" },
    getEl: (id) => fakeEls.get(id) || null,
    targetDoc: { createElement: () => ({ addEventListener() { }, setAttribute() { } }), getElementById: (id) => fakeEls.get(id) || null },
  });
  assert.match(barWrap.innerHTML, /Edición activa:/);
  assert.equal(barWrap.innerHTML.includes("btnGoPrintDosesCatalog"), false);

  const fontValEl = { textContent: "" };
  const catalogEl = { innerHTML: "", addEventListener() { }, setAttribute() { } };
  const printEls = new Map([
    ["kindleFontSizeValue", fontValEl],
    ["bibleEditionsCatalogGrid", catalogEl],
    ["bibleKindleConfigurator", cfgEl],
    ["direct14Plus2EditionBar", barWrap],
  ]);
  renderPrintDrawerPanelsSyncInDrawer({
    state: { uiLocale: "es", lang: "es", book: "GEN", chapter: 1, verse: 1, fontSizePt: 11.4, paperFormat: "letter", editionsCatalogHydrated: true },
    getEl: (id) => printEls.get(id) || null,
    targetDoc: { getElementById: (id) => printEls.get(id) || null, createElement: () => ({ addEventListener() { }, setAttribute() { } }) },
    dataLayer: {},
  });
  assert.equal(fontValEl.textContent, "11.4 pt");
  assert.match(catalogEl.innerHTML, /US-LETTER/);
});

test("SLICE_R8B_01_02: provenance localized without oral portico and corpus label uses uiLocale", async () => {
  const { renderEditorialProvenanceCardHtml } = await import("../../web/mostrador/provenance_and_support_panel.js");
  const { createMostradorController } = await import("../../web/mostrador.js");

  const provEs = renderEditorialProvenanceCardHtml(null, "es");
  assert.match(provEs, /Cero rastreadores/);
  assert.match(provEs, /<details class="tech-details/);
  assert.doesNotMatch(provEs, /Zero trackers/);

  const corpusLbl = { textContent: "" };
  const fakeDoc = { getElementById: (id) => (id === "sovereignActiveCorpusLabel" ? corpusLbl : null) };
  const ctrl = createMostradorController({
    doc: fakeDoc,
    uiLocale: "en",
    lang: "bn-BD",
  });
  ctrl.renderStateToDom(fakeDoc);
  assert.equal(corpusLbl.textContent, "বাংলা (BD) · 100 Bibles");
});

test("SLICE_R8B_07: Foveal bottom safe-zone in CSS, #btnRegEstudio purged, and #bibleEasyDrawer anchored", () => {
  assert.equal(INDEX_HTML.includes('id="btnRegEstudio"'), false);
  const uiCaps = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  assert.match(uiCaps, /\[capability\.study_14col_drawer\][\s\S]*?selector\s*=\s*"#bibleEasyDrawer"/);
  assert.match(MOSTRADOR_CSS, /body\[data-mobile-sheet-open="false"\] #sovereignGlobalDrawersHost/);
  assert.ok(Buffer.byteLength(MOSTRADOR_CSS, "utf8") < 65000);
});

test("SLICE_EKO_HIG3_10: drawer_share surfaces downloads_manifest 110 assets, llms-full.txt, and 34 web/llms/*.md dossiers in studio", async () => {
  const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_share.js");
  const packsPanelReader = { innerHTML: "", setAttribute() { }, addEventListener() { } };
  const elsReader = new Map([["offlinePacksCatalogPanel", packsPanelReader]]);
  hydrateShareAndAuditDrawerPanel({
    state: { lang: "es", uiLocale: "es", book: "GEN", chapter: 1, verse: 1 },
    dataLayer: {},
    targetDoc: { getElementById: (id) => elsReader.get(id) || null },
    getEl: (id) => elsReader.get(id) || null,
  });
  assert.doesNotMatch(packsPanelReader.innerHTML, /id="sharePortabilityResearchCard"/);

  const packsPanel = { innerHTML: "", setAttribute() { }, addEventListener() { } };
  const els = new Map([["offlinePacksCatalogPanel", packsPanel]]);
  hydrateShareAndAuditDrawerPanel({
    state: { lang: "es", uiLocale: "es", book: "GEN", chapter: 1, verse: 1, mode: "studio", surfacePlane: "technical" },
    dataLayer: {},
    targetDoc: { getElementById: (id) => els.get(id) || null },
    getEl: (id) => els.get(id) || null,
  });
  assert.match(packsPanel.innerHTML, /id="sharePortabilityResearchCard"/);
  assert.match(packsPanel.innerHTML, /data-downloads-manifest-count="110"/);
  assert.match(packsPanel.innerHTML, /data-llms-dossiers="34"/);
  assert.match(packsPanel.innerHTML, /href="llms-full\.txt"/);
  assert.match(packsPanel.innerHTML, /href="llms\.txt"/);
});

test("SLICE_EKO_RC21: Social card presets render, provenance documents 7 cli-ci-only commands, and R11 blocks evangelios without preview=1", async () => {
  const { buildOpenGraphSocialCardSvg1200x630 } = await import("../../web/mostrador/social_and_photocopy_cards.js");
  const { renderEditorialProvenanceCardHtml } = await import("../../web/mostrador/provenance_and_support_panel.js");
  const { resolvePublicOrPreviewWork } = await import("../../web/mostrador/projection_contract.js");

  const hcCard = buildOpenGraphSocialCardSvg1200x630({ framingPreset: "high_contrast", text: "En el principio" });
  assert.match(hcCard.svgMarkup, /data-framing-preset="high_contrast"/);
  assert.match(hcCard.svgMarkup, /fill="#000000"/);

  const provHtml = renderEditorialProvenanceCardHtml(null, "es");
  assert.match(provHtml, /id="cliCiOnlyCommandsReference"[^>]*data-cli-ci-count="7"/);
  for (const cmd of ["FetchSources", "BuildMatrix", "NewLang", "NewWork", "VerifyCanon", "CompleteBible", "SyncJsConstants"]) {
    assert.ok(provHtml.includes(cmd), `Provenance must document CLI/CI command ${cmd}`);
  }
  assert.equal(resolvePublicOrPreviewWork("evangelios", {}), "biblia");
  assert.equal(resolvePublicOrPreviewWork("evangelios", { preview: "1" }), "evangelios");
});
