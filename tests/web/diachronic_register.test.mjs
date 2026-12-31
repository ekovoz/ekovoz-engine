import * as _imp0 from "node:test";
import * as _imp1 from "node:assert/strict";
import * as _imp2 from "../../web/mostrador/diachronic_register.js";
import * as _imp3 from "node:fs";
import * as _imp4 from "node:path";
import * as _imp5 from "node:url";

// === [diachronic_register.test.mjs] ===
{
const test = _imp0.default ?? _imp0;
const assert = _imp1.default ?? _imp1;
const { modernizeVerseDiachronic, countSpanishSyllables, computeAnalyticalRegisterMetrics, renderUnifiedDiachronicContextHtml } = _imp2;

test("D2-B+: Modernizador diacrónico ejecuta las 3 capas (Tier 1 léxico, Tier 2 morfología, Tier 3 inversión de enclíticos)", () => {
  const archaic =
    "Y díjoles Jehová: Si guardare el mancebo mi pacto, santificólo en su heredad, como habéis dicho.";
  const res = modernizeVerseDiachronic(archaic);

  assert.ok(res.text.includes("les dijo"), `Esperaba inversión enclítica 'les dijo' en: ${res.text}`);
  assert.ok(res.text.includes("lo santificó"), `Esperaba inversión enclítica 'lo santificó' en: ${res.text}`);
  assert.ok(res.text.includes("el Señor"), "Debe reemplazar Jehová -> el Señor (Tier 1)");
  assert.ok(res.text.includes("joven"), "Debe reemplazar mancebo -> joven (Tier 1)");
  assert.ok(res.text.includes("herencia"), "Debe reemplazar heredad -> herencia (Tier 1)");
  assert.ok(res.text.includes("guarda"), "Debe reescribir futuro de subjuntivo guardare -> guarda (Tier 2)");
  assert.ok(res.text.includes("dijeron"), "Debe reescribir habéis dicho -> dijeron (Tier 2)");
  assert.equal(res.encliticInversionsCount, 2);
  assert.equal(res.appliedTiers.length, 3);
});

test("D2-B+: Termómetro analítico calcula AoA <= 11, P_prev >= 0.96, MDD <= 2.6 y Eipen L en [80, 88] tras modernizar", () => {
  assert.equal(countSpanishSyllables("luz"), 1);
  assert.equal(countSpanishSyllables("principio"), 3);

  const archaicVerse =
    "Díjoles el mancebo: menester es ofrecer holocausto en el tabernáculo como habéis visto.";
  const modernVerse = modernizeVerseDiachronic(archaicVerse).text;

  const beforeMetrics = computeAnalyticalRegisterMetrics(archaicVerse, "GEN.2.3");
  const afterMetrics = computeAnalyticalRegisterMetrics(modernVerse, "GEN.2.3");

  assert.ok(afterMetrics.aoaYears < beforeMetrics.aoaYears, "AoA debe disminuir tras modernizar arcaísmos");
  assert.ok(afterMetrics.aoaYears <= 11.0, `AoA moderno (${afterMetrics.aoaYears}) debe ser <= 11.0`);
  assert.ok(afterMetrics.lexicalPrevalence >= 0.96, `Prevalencia (${afterMetrics.lexicalPrevalence}) >= 0.96`);
  assert.ok(afterMetrics.mdd <= 2.6, `MDD (${afterMetrics.mdd}) <= 2.6`);
  assert.ok(
    afterMetrics.eipenL >= 80.0 && afterMetrics.eipenL <= 88.0,
    `Eipen L (${afterMetrics.eipenL}) debe ubicarse en [80, 88]`
  );
  assert.equal(afterMetrics.passesAllGates, true);
});

test("R37_SLICE_117_renderUnifiedDiachronicContextHtml_unifies_pulse_and_substitutions_in_stage_action", () => {
  const html = renderUnifiedDiachronicContextHtml({
    verses: ["Y díjoles Jehová: Si guardare el mancebo mi pacto, santificólo en su heredad."],
    bookCode: "GEN",
    chapter: 2,
    osisRef: "GEN.2.3",
  });
  assert.match(html, /id="diachronicSubstitutionsDetails"/);
  assert.match(html, /id="diachronicRegisterAuditPanel"/);
  assert.match(html, /id="diachronicChapterAuditBadge"/);
  assert.match(html, /Ver sustituciones 1909 → Siglo XXI en este capítulo/);
});

test("R45_SLICE_182_diachronic_internal_tables_demoted_and_public_contracts_preserved", async () => {
  const ns = await import("../../web/mostrador/diachronic_register.js");
  for (const sym of [
    "TIER_1_ARCHAIC_LEXICON",
    "TIER_2_MORPHOLOGICAL_RULES",
    "TIER_3_POSTVERBAL_ENCLITICS",
    "REGISTER_AUDIT_ES_BASELINE",
    "INTERGENERATIONAL_CORE_RULES",
    "CORPUS_SUMMARY",
    "TOTAL_VERSES_AUDITED",
    "CORE_SUBSTITUTIONS",
    "DIACHRONIC_SUPPORTED_LANGS",
  ]) {
    assert.equal(ns[sym], undefined, `DEB-R45-08: ${sym} must be module-private`);
  }
  assert.equal(typeof ns.syncDiachronicRegisterOrthogonality, "function");
  assert.equal(typeof ns.resolveEffectiveCorpusTarget, "function");
});

test("test_v2e_diachronic_js_parity_chapter_lead_caps_hase_de_con_and_receipt_lookup", async () => {
  const res = modernizeVerseDiachronic(
    "Y FUÉ la vida de Sara; HE aquí que hase apartado de con Abraham como yo fuí para oir en aquesta tierra."
  );
  assert.ok(res.text.startsWith("Y fue la vida de Sara"), `got: ${res.text}`);
  assert.ok(res.text.includes("Miren que se ha apartado del lado de Abraham"), `got: ${res.text}`);
  assert.ok(res.text.includes("como yo fui para oír en esta tierra"), `got: ${res.text}`);
});

test("SLICE_EKO_V2E_10_drawer_share_uses_mejorar_barrel_and_projects_pericope_constructive_receipt", async () => {
  const fs = await import("node:fs");
  const path = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const baseDir = path.dirname(fileURLToPath(import.meta.url));
  const drawerSharePath = path.resolve(baseDir, "../../web/mostrador/drawer_share.js");
  const provenancePath = path.resolve(baseDir, "../../web/datos/authenticity_lab.js");
  const drawerShareSrc = fs.readFileSync(drawerSharePath, "utf8");
  const provenanceSrc = fs.readFileSync(provenancePath, "utf8");
  assert.equal(
    drawerShareSrc.includes("./mejorar_locks_pda.js"),
    false,
    "DEBRIS-V2E-06: drawer_share.js imports from barrel ./mejorar.js",
  );
  assert.equal(
    provenanceSrc.includes('from "../shared/editorial_locks.js"'),
    true,
  );

  const diachronicJson = JSON.parse(
    fs.readFileSync(path.resolve(baseDir, "../../web/data/diachronic_register_es.json"), "utf8"),
  );
  const { renderEditorialAuditAttestationHtml } = await import("../../web/datos/authenticity_lab.js");
  const attHtml = renderEditorialAuditAttestationHtml({
    uiLocale: "es",
    surfacePlane: "technical",
    pericopeReceipt: {
      batchId: "BLK-0001",
      mattr: diachronicJson?.corpus_summary?.mean_mattr_50 || 0.72,
      sha256Prefix: "abcdef123456",
    },
  });
  assert.match(attHtml, /data-pericope-constructive-receipt="true"/);
  assert.match(attHtml, /MATTR=/);
});

test("SLICE_EKO_V2F_09_10_diachronic_register_es_json_262_igc_rules_and_bicanonical_pericopes", async () => {
  const fs = await import("node:fs");
  const path = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const baseDir = path.dirname(fileURLToPath(import.meta.url));
  const diachronicJson = JSON.parse(
    fs.readFileSync(path.resolve(baseDir, "../../web/data/diachronic_register_es.json"), "utf8"),
  );
  assert.equal(diachronicJson.intergenerational_core_rules.length, 262);
  assert.equal(diachronicJson.corpus_summary.eight_locks_all_passed, true);
  assert.ok(diachronicJson.corpus_summary.mean_aoa_years <= 11.0);
  assert.ok(diachronicJson.corpus_summary.mean_mdd <= 2.6);
  assert.ok(diachronicJson.corpus_summary.mean_mattr_50 >= 0.62);
  assert.ok(Array.isArray(diachronicJson.pericope_receipts_compact));
  assert.ok(diachronicJson.pericope_receipts_compact.length >= 1500);
});

test("SLICE_EKO_HIG3_07: L2 analytical study panels live in /datos/#estudio and L1 Study keeps concise WFST accordion", async () => {
  const fs = await import("node:fs");
  const indexPath = new URL("../../web/index.html", import.meta.url);
  const html = fs.readFileSync(indexPath, "utf8");
  const wfstIdx = html.indexOf('id="studyOrthographyAccordion"');
  assert.ok(wfstIdx > 0);
  assert.doesNotMatch(html, /id="bibleAnalyticalThermometerPanel"/);
  assert.doesNotMatch(html, /id="philologyRosettaStaticHost"/);
  assert.doesNotMatch(html, /id="studyOrthographyAccordion"[^>]*\bopen\b/);
  const labSrc = fs.readFileSync(new URL("../../web/datos/validator_and_census_lab.js", import.meta.url), "utf8");
  assert.match(labSrc, /id="bibleAnalyticalThermometerPanel"/);
  assert.match(labSrc, /id="rosettaSearchInput"/);
});
}

// === [register_control_mode_badge.test.mjs] ===
{
const assert = _imp1.default ?? _imp1;
const fs = _imp3.default ?? _imp3;
const path = _imp4.default ?? _imp4;
const test = _imp0.default ?? _imp0;
const { fileURLToPath } = _imp5;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE-HIG17B-06 / OPT-B08: Passive register indicator prevents mode confusion and opens languagePickerDialog on register details", async () => {
  const { formatRegisterModeBadgeState, syncRegisterModeBadgeDom, bindRegisterAndBridgeControls } = await import("../../web/mostrador/polyglot_picker_view.js");

  const normal = formatRegisterModeBadgeState({ register: "intergeneracional", lang: "es", bridgeLang: "", uiLocale: "es" });
  assert.equal(normal.hidden, true);
  assert.equal(normal.text, "");

  const classic = formatRegisterModeBadgeState({ register: "clasica", lang: "es", bridgeLang: "", uiLocale: "es" });
  assert.equal(classic.hidden, false);
  assert.equal(classic.text, "Clásica 1909");

  const bilingual = formatRegisterModeBadgeState({ register: "bilingue", lang: "stp", bridgeLang: "es", uiLocale: "en" });
  assert.equal(bilingual.hidden, false);
  assert.equal(bilingual.text, "Bilingual (STP+ES)");

  const mkEl = (id) => ({
    id,
    hidden: false,
    textContent: "",
    innerHTML: "",
    value: "",
    attrs: {},
    listeners: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    removeAttribute(k) { delete this.attrs[k]; },
    addEventListener(ev, fn) { this.listeners[ev] = fn; },
  });
  const nodes = new Map([
    ["activeRegisterModeBadge", mkEl("activeRegisterModeBadge")],
    ["registerBridgeChipSlot", mkEl("registerBridgeChipSlot")],
    ["btnRegIntergeneracional", mkEl("btnRegIntergeneracional")],
    ["btnRegClasica", mkEl("btnRegClasica")],
    ["btnRegBilingue", mkEl("btnRegBilingue")],
    ["bibleBridgeLangSelect", mkEl("bibleBridgeLangSelect")],
  ]);
  const doc = { getElementById: (id) => nodes.get(id) || null };
  const state = { lang: "stp", register: "intergeneracional", bridgeLang: "", availableBooksCount: 27, ssotEntry: { country: "MX" }, uiLocale: "es" };
  let popOpened = false;
  let lastNav = null;

  bindRegisterAndBridgeControls({
    state,
    targetDoc: doc,
    getEl: (id) => nodes.get(id) || null,
    navigate: async (patch) => {
      lastNav = patch;
      Object.assign(state, patch);
    },
    openAppearancePopover: () => { popOpened = true; },
  });

  assert.equal(nodes.get("activeRegisterModeBadge").hidden, true);
  assert.equal(nodes.get("btnRegIntergeneracional").attrs["aria-pressed"], "true");
  assert.equal(nodes.get("btnRegClasica").attrs["aria-pressed"], "false");
  assert.match(nodes.get("registerBridgeChipSlot").innerHTML, /data-bridge-recommend="es"/);

  await nodes.get("btnRegClasica").listeners.click();
  assert.equal(lastNav.register, "clasica");
  assert.equal(nodes.get("activeRegisterModeBadge").hidden, false);
  assert.match(nodes.get("activeRegisterModeBadge").textContent, /Clásica 1909/);
  assert.equal(nodes.get("btnRegClasica").attrs["aria-pressed"], "true");
  assert.equal(nodes.get("btnRegIntergeneracional").attrs["aria-pressed"], "false");
  assert.equal(popOpened, false);

  syncRegisterModeBadgeDom(doc, (id) => nodes.get(id) || null, {
    lang: "es",
    register: "intergeneracional",
    bridgeLang: "",
    availableBooksCount: 66,
    uiLocale: "es",
  });
  assert.equal(nodes.get("activeRegisterModeBadge").hidden, true);
  assert.equal(nodes.get("registerBridgeChipSlot").hidden, true);

  const html = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const appPopStart = html.indexOf('id="appearancePopover"');
  const langDialogStart = html.indexOf('id="languagePickerDialog"');
  const regSelIdx = html.indexOf('id="bibleRegisterSelector"');
  const orthoIdx = html.indexOf('id="bibleOrthographyPills"');
  const langDialogEnd = html.indexOf('</dialog>', langDialogStart);
  assert.ok(langDialogStart > appPopStart, "#languagePickerDialog debe situarse fuera de <header> y después de #appearancePopover");
  assert.ok(regSelIdx > langDialogStart && regSelIdx < langDialogEnd, "#bibleRegisterSelector debe residir dentro de #languagePickerDialog (SLICE-EKO-B13)");
  assert.ok(orthoIdx > langDialogStart && orthoIdx < langDialogEnd, "#bibleOrthographyPills debe residir dentro de #languagePickerDialog (SLICE-EKO-B13)");
  assert.match(html, /<button[^>]*id="activeRegisterModeBadge"[^>]*passive-register-indicator/);
  assert.match(html, /id="linkMoreDataPortal"[^>]*href="datos\/"/);
  assert.doesNotMatch(html, /id="linkOpenCensusFromFunnel"/);
  assert.doesNotMatch(html, /Biblias listas \(100\)|Biblias verificadas \(100\)|"100 Verified Bibles/);
});

test("SLICE-OPT-B08: Critical JS module LOC ceilings stay strictly bounded", () => {
  const mostradorLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.js"), "utf8").split(/\r?\n/).length;
  const stageBindingsLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/stage_dom_bindings.js"), "utf8").split(/\r?\n/).length;
  const drawerPrintLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_print.js"), "utf8").split(/\r?\n/).length;
  const workPluginsLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/stage_dom_bindings.js"), "utf8").split(/\r?\n/).length;
  const regViewLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/polyglot_picker_view.js"), "utf8").split(/\r?\n/).length;

  assert.ok(mostradorLoc <= 1400, `web/mostrador.js LOC=${mostradorLoc} must be <= 1400`);
  assert.ok(stageBindingsLoc <= 1400, `stage_dom_bindings.js LOC=${stageBindingsLoc} must be <= 1400`);
  assert.ok(drawerPrintLoc <= 1400, `drawer_print.js LOC=${drawerPrintLoc} must be <= 1400`);
  assert.ok(workPluginsLoc <= 1400, `stage_dom_bindings.js LOC=${workPluginsLoc} must be <= 1400`);
  assert.ok(regViewLoc <= 1400, `polyglot_picker_view.js LOC=${regViewLoc} must be <= 1400`);
});

test("Stage 0 modernization cleanly diverges intergeneracional from 1909 clasica", async () => {
  const { modernizeVerseDiachronic } = await import("../../web/mostrador/diachronic_register.js");
  assert.match(modernizeVerseDiachronic("Y HABÍA un hombre de los Fariseos, que se llamaba Nicodemo, príncipe de los Judíos.").modernizedText, /Y había.*fariseos.*judíos/);
  assert.match(modernizeVerseDiachronic("De cierto, de cierto te digo, Rabbí.").modernizedText, /Te digo con toda certeza, Rabí\./);
  assert.match(modernizeVerseDiachronic("ALEPH. Bienaventurados los perfectos de camino.").modernizedText, /^Alef · /);
});

test("Mobile popover z-index exceeds top-bar-shell and language/appearance overlays stay strictly XOR", async () => {
  const css = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"), "utf8");
  const topBarMatch = css.match(/\.top-bar-shell\{[^}]*z-index:(\d+)/);
  const popMatch = css.match(/#appearancePopover:not\(\[hidden\]\)\{[^}]*z-index:(\d+)/);
  assert.ok(topBarMatch && popMatch, "Both .top-bar-shell and #appearancePopover z-index rules must exist");
  assert.ok(Number(popMatch[1]) > Number(topBarMatch[1]), `#appearancePopover z-index (${popMatch[1]}) must exceed .top-bar-shell (${topBarMatch[1]})`);
  assert.doesNotMatch(css, /#appearancePopover:not\(\[hidden\]\)\{[^}]*top:56px/);

  const { bindRegisterAndBridgeControls } = await import("../../web/mostrador/polyglot_picker_view.js");
  const { bindChromeAndPlaneEvents } = await import("../../web/mostrador/surface_compositor.js");

  const mkMultiEl = (id, init = {}) => {
    const attrs = { ...(init.attrs || {}) };
    const listeners = {};
    return {
      id,
      hidden: Boolean(init.hidden),
      open: Boolean(init.open),
      style: { setProperty() {} },
      textContent: "",
      innerHTML: "",
      value: "",
      classList: { toggle() {} },
      setAttribute(k, v) { attrs[k] = String(v); },
      getAttribute(k) { return attrs[k] ?? null; },
      removeAttribute(k) { delete attrs[k]; },
      contains(tgt) { return tgt === this; },
      getBoundingClientRect() { return init.rect || { top: 6, bottom: 58, left: 0, right: 352 }; },
      addEventListener(ev, fn) { (listeners[ev] ||= []).push(fn); },
      dispatch(ev, evtObj = {}) { for (const fn of listeners[ev] || []) fn(evtObj); },
      showModal() { this.open = true; attrs.open = ""; },
      close() { this.open = false; delete attrs.open; },
    };
  };

  const badge = mkMultiEl("activeRegisterModeBadge");
  const langDlg = mkMultiEl("languagePickerDialog", { open: false });
  const scriptDet = mkMultiEl("pickerScriptDetails", { open: false });
  const corpusBtn = mkMultiEl("sovereignCorpusLangBtn");
  const appBtn = mkMultiEl("btnAppearanceMenu", { rect: { top: 8, bottom: 56, left: 300, right: 348 } });
  const appPop = mkMultiEl("appearancePopover", { hidden: true });
  const topBar = mkMultiEl("sovereignTopBar", { rect: { top: 6, bottom: 58, left: 8, right: 296 } });
  const nodes = new Map([
    ["activeRegisterModeBadge", badge],
    ["languagePickerDialog", langDlg],
    ["pickerScriptDetails", scriptDet],
    ["sovereignCorpusLangBtn", corpusBtn],
    ["btnAppearanceMenu", appBtn],
    ["appearancePopover", appPop],
    ["sovereignTopBar", topBar],
  ]);
  const doc = {
    body: mkMultiEl("body"),
    documentElement: mkMultiEl("html"),
    defaultView: { innerWidth: 360 },
    getElementById: (id) => nodes.get(id) || null,
    addEventListener() {},
  };
  const state = { lang: "es", register: "clasica", uiLocale: "es", activeWork: "biblia", activeModal: null };
  let legacyAppOpened = 0;
  let moreClosed = 0;
  state.closeMoreWorkActionsPopover = () => { moreClosed += 1; };

  bindRegisterAndBridgeControls({
    state,
    targetDoc: doc,
    getEl: (id) => nodes.get(id) || null,
    openAppearancePopover: () => { legacyAppOpened += 1; },
  });
  badge.dispatch("click");
  assert.equal(legacyAppOpened, 0, "#activeRegisterModeBadge must never invoke legacy openAppearancePopover");
  assert.equal(langDlg.open, true, "#activeRegisterModeBadge must open #languagePickerDialog");
  assert.equal(scriptDet.open, true, "#pickerScriptDetails must open inside #languagePickerDialog");

  // Re-wire chrome bindings and verify strict XOR between #btnAppearanceMenu and #sovereignCorpusLangBtn
  langDlg.open = false;
  bindChromeAndPlaneEvents({
    state,
    targetDoc: doc,
    getEl: (id) => nodes.get(id) || null,
  });
  corpusBtn.dispatch("click");
  assert.equal(langDlg.open, true);
  assert.equal(appPop.hidden, true);
  assert.equal(moreClosed, 1, "Opening #languagePickerDialog must close #moreWorkActionsPopover");
  assert.equal(corpusBtn.getAttribute("aria-expanded"), "true");

  appBtn.dispatch("click");
  assert.equal(appPop.hidden, false);
  assert.equal(langDlg.open, false, "Opening #appearancePopover must close #languagePickerDialog");
  assert.equal(corpusBtn.getAttribute("aria-expanded"), "false");
  assert.equal(appBtn.getAttribute("aria-expanded"), "true");
  assert.equal(appPop.style.top, "64px");

  corpusBtn.dispatch("click");
  assert.equal(appPop.hidden, true, "Opening #languagePickerDialog must close #appearancePopover");
  assert.equal(langDlg.open, true);
  assert.equal(appBtn.getAttribute("aria-expanded"), "false");
  assert.equal(corpusBtn.getAttribute("aria-expanded"), "true");
});
}
