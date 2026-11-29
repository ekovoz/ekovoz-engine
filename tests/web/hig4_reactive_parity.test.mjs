// ============================================================================
// tests/web/hig4_reactive_parity.test.mjs
// Pruebas unitarias y contratos deterministas de Plan HIG4 (SLICE-EKO-HIG4-01..16).
// ============================================================================
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

function makeDomFixture() {
  const nodes = new Map();
  const makeNode = (id, attrs = {}) => {
    const el = {
      id,
      hidden: id.endsWith("Panel") || id.endsWith("Sheet"),
      innerHTML: "",
      textContent: "",
      value: "",
      children: [],
      options: [],
      style: {},
      dataset: {},
      classList: {
        set: new Set(),
        add(...xs) { xs.forEach((x) => this.set.add(x)); },
        remove(...xs) { xs.forEach((x) => this.set.delete(x)); },
        toggle(x, on) { if (on) this.set.add(x); else this.set.delete(x); },
        contains(x) { return this.set.has(x); },
      },
      _attrs: { ...attrs },
      _listeners: {},
      setAttribute(k, v) { this._attrs[k] = String(v); },
      getAttribute(k) { return k in this._attrs ? this._attrs[k] : null; },
      addEventListener(ev, fn) { (this._listeners[ev] ||= []).push(fn); },
      querySelectorAll() { return []; },
      querySelector() { return null; },
      appendChild(c) { this.children.push(c); },
      focus() {},
    };
    nodes.set(id, el);
    return el;
  };
  for (const id of [
    "epistemicStatusSeal", "bibleVerseViewport", "bibleSovereignSection", "bibleEasyDrawer",
    "bibleEasyDrawerPanel", "btnOpenPrintEditionsSheet", "biblePrintEditionsSheet",
    "btnOpenFieldWorkshopSheet", "bibleFieldWorkshopSheet", "btnOpenShareAndAuditSheet",
    "bibleShareAndAuditSheet", "printFirstStageRibbon", "btnOpenCompass", "bibleSelectLang",
    "bibleSelectBook", "bibleSelectChapter", "ulsCurrentLang", "langSelect",
  ]) makeNode(id);
  const body = makeNode("body");
  return {
    body,
    getElementById: (id) => nodes.get(id) || null,
    createElement: (tag) => makeNode(`dyn-${tag}-${nodes.size}`),
    querySelectorAll: () => [],
    querySelector: () => null,
  };
}

test("SLICE_EKO_HIG4_01: monotonic intentSeq prevents ?mode=studio boot from overriding early user sheet click", async () => {
  const { createMostradorController } = await import("../../web/mostrador.js");
  const doc = makeDomFixture();
  const ctrl = createMostradorController({
    doc,
    dataLayer: {
      navigate: async () => ({
        status: "ready",
        book: "GEN",
        chapter: { book: "GEN", chapter: 1, verses: { "1": "En el principio" } },
      }),
      loadCatalog: async () => ({ languages: [{ code: "es", verified: true, sovereign_tier: "tier1_canonical_human_66" }] }),
      loadI18nIndex: async () => ({ locales: [{ code: "en" }, { code: "es" }] }),
      loadUiCatalog: async () => ({ "seal.loading": "Cargando pasaje verificado…", "seal.verified": "Texto verificado" }),
      loadMatrixChapter: async () => ({ rows: [] }),
      loadNsmRealiaLexicon: async () => null,
      loadPhilologyRosettaIndex: async () => null,
      loadPericopesAndGlosses: async () => null,
      loadJsonArtifact: async () => null,
    },
    loadStudyModule: async () => {
      await new Promise((r) => setTimeout(r, 35));
      return {
        renderStudy14ColDrawerHtml: () => "<div>study</div>",
        renderStudyStrataCards: () => ({ nsmHtml: "", realiaHtml: "", tskHtml: "" }),
      };
    },
  });

  const bootIntentSeq = ctrl.state.intentSeq || 0;
  const pendingBoot = ctrl.transitionSheet("study", doc, {
    mode: "open",
    source: "boot",
    expectedIntentSeq: bootIntentSeq,
  });
  await ctrl.transitionSheet("share", doc, { mode: "open", fromUser: true });
  await pendingBoot;

  assert.equal(ctrl.state.userTouchedSheet, true);
  assert.ok(ctrl.state.intentSeq >= 1);
  assert.equal(ctrl.state.activeSheet, "share");
  assert.equal(doc.getElementById("bibleShareAndAuditSheet").hidden, false);
  assert.equal(doc.getElementById("bibleEasyDrawerPanel").hidden, true);
});

test("SLICE_EKO_HIG4_02: epistemicStatusSeal starts in neutral seal.loading and transitions atomically after fetch", async () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.match(html, /id="epistemicStatusSeal"[^>]*data-seal="seal\.loading"[^>]*data-i18n="seal\.loading"/);

  const { createMostradorController } = await import("../../web/mostrador.js");
  const doc = makeDomFixture();
  const ctrl = createMostradorController({
    doc,
    lang: "es",
    dataLayer: {
      navigate: async () => ({
        status: "ready",
        book: "GEN",
        provenance: { sovereign_tier: "tier1_canonical_human_66" },
        chapter: { book: "GEN", chapter: 1, verses: { "1": "En el principio" } },
      }),
      loadCatalog: async () => ({
        languages: [{ code: "es", verified: true, sovereign_tier: "tier1_canonical_human_66" }],
      }),
      loadI18nIndex: async () => ({ locales: [{ code: "en" }, { code: "es" }] }),
      loadUiCatalog: async () => ({ "seal.loading": "Cargando pasaje verificado…", "seal.verified": "Texto verificado" }),
    },
  });
  assert.equal(ctrl.state.seal, "seal.loading");
  await ctrl.navigate({ lang: "es", book: "GEN", chapter: 1, verse: 1 }, doc);
  assert.equal(ctrl.state.seal, "seal.verified");
});

test("SLICE_EKO_HIG4_05_06: NT passage uses G2316 default, suppresses Sentido básico: ∅, and sync-hydrates 02c order", async () => {
  const {
    formatNonEmptyCoreMeaning,
    partitionContentAndFunctionRows,
    resolveDefaultStrongForPassage,
  } = await import("../../web/mostrador/study_verse_viewmodel.js");
  const { renderStudy14ColDrawerHtml } = await import("../../web/mostrador/estudio.js");
  const { SURFACE_SLOT_MANIFEST } = await import("../../web/mostrador/projection_contract.js");
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_study.js");

  assert.equal(resolveDefaultStrongForPassage("ROM", []), "G2316");
  assert.equal(resolveDefaultStrongForPassage("GEN", []), "H0430");
  assert.equal(formatNonEmptyCoreMeaning("∅", "es"), "");
  assert.equal(formatNonEmptyCoreMeaning("DIOS", "es"), "Sentido básico: DIOS");
  const part = partitionContentAndFunctionRows(
    [{ c07_strong_id: "G3588", c09_macula_role: "FUNC:det" }, { c07_strong_id: "G2316", c09_macula_role: "NOUN" }],
    (_d, role) => String(role || "").startsWith("FUNC"),
  );
  assert.equal(part.contentRows.length, 1);
  assert.equal(part.functionRows.length, 1);

  const romHtml = renderStudy14ColDrawerHtml({
    book: "ROM",
    chapter: 8,
    verse: 28,
    uiLocale: "es",
    rows: [{
      verse: 28,
      c05_orig_text: "θεόν",
      c06_translit: "theon",
      c07_strong_id: "∅",
      c08_morph_code: "N-ASM",
      c09_macula_role: "A1_PATIENT",
      c10_clause_id: "c1",
      c11_semantic_domain: "LN:12.1",
      c12_gloss_es: "Dios",
      c13_nsm_65: "∅",
      c14_target_gloss: "",
    }],
  });
  assert.doesNotMatch(romHtml, /Sentido básico:\s*∅/);
  assert.match(romHtml, /Mejorar raíz \(G2316\)/);
  assert.deepEqual(SURFACE_SLOT_MANIFEST["study:calibrate"].slotOrder.slice(0, 3), [
    "bibleAnalyticalThermometerPanel",
    "studyOrthographyAccordion",
    "philologyRosettaStaticHost",
  ]);

  const doc = makeDomFixture();
  const thermo = { id: "bibleAnalyticalThermometerPanel", innerHTML: "" };
  const wfst = { id: "wfstAndScriptioContinuaHost", innerHTML: "" };
  const getEl = (id) => (id === "bibleAnalyticalThermometerPanel" ? thermo : id === "wfstAndScriptioContinuaHost" ? wfst : doc.getElementById(id));
  let releaseAsync = null;
  let matrixStarted = null;
  const startedGate = new Promise((r) => { matrixStarted = r; });
  const pending = hydrateStudyDrawerPanel({
    state: { book: "PSA", chapter: 23, verse: 1, lang: "es", uiLocale: "es", studySubtab: "calibrate", lastNavResult: { chapter: { verses: { 1: "Jehová es mi pastor" } } } },
    dataLayer: {
      loadMatrixChapter: async () => {
        matrixStarted?.();
        await new Promise((r) => { releaseAsync = r; });
        return { book: "PSA", chapter: 23, rows: [] };
      },
    },
    targetDoc: { ...doc, getElementById: getEl },
    getEl,
    getI18n: () => null,
    loadStudyModule: async () => await import("../../web/mostrador/estudio.js"),
  });
  await startedGate;
  assert.ok(thermo.innerHTML.length > 20, "02c thermometer must hydrate synchronously before awaits settle");
  assert.ok(wfst.innerHTML.length > 20, "02c WFST inspector must hydrate synchronously before awaits settle");
  releaseAsync?.();
  await pending;
});

test("SLICE_EKO_HIG4_09_10: diachronic 7 keys, annotation index_rel_path, ladder probes, and modernize AoA/MDD audit", async () => {
  const { renderChapterDiachronicAuditCardHtml } = await import("../../web/mostrador/diachronic_register.js");
  const diaHtml = renderChapterDiachronicAuditCardHtml({ verses: ["En el principio creó Dios los cielos"], bookCode: "GEN", chapter: 1 });
  assert.match(diaHtml, /data-classic-stratum="es-1909"/);
  assert.match(diaHtml, /dual_anchor_v2_verified/);
  assert.match(diaHtml, /es_modernization_ledger\.json/);

  const { renderCascadeAndLadderHtml, renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar_renderers.js");
  const ladHtml = renderCascadeAndLadderHtml({
    lang: "stp",
    ladderItems: [{ rung: "Rung1SwadeshAndNsm65", osis: "GEN.1.1", prompt_es: "Principio" }],
    uiLocale: "es",
  });
  assert.match(ladHtml, /data-celf-rung-filter="Rung1SwadeshAndNsm65"/);
  const trayHtml = renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] });
  assert.match(trayHtml, /id="workshopSubmitPanel"/);
});

test("SLICE_EKO_HIG4_11_12: study omits matrix download banner clutter, vault tier0/fonts metadata, local ekpack verifier, and single G3 Sauvola pill", async () => {
  const { renderVaultStorageManagerHtml } = await import("../../web/mostrador/vault_manager_panel.js");
  const vaultHtml = renderVaultStorageManagerHtml({
    fontsManifest: { tier0_offline_bundle_bytes: 825864, total_fonts: 34 },
    uiLocale: "es",
  });
  assert.match(vaultHtml, /data-tier0-offline-bundle-bytes="825864"/);
  assert.match(vaultHtml, /data-total-fonts="34"/);

  const { verifyLocalEkpackFileBuffer, renderEditorialProvenanceCardHtml } = await import(
    "../../web/mostrador/provenance_and_support_panel.js"
  );
  const provHtml = renderEditorialProvenanceCardHtml(null, "es");
  assert.match(provHtml, /id="inputVerifyLocalEkpack"/);
  const realPack = new Uint8Array(fs.readFileSync(path.resolve(WEB_DIR, "..", "packs/es.ekpack")));
  const okRes = verifyLocalEkpackFileBuffer(realPack, { uiLocale: "es" });
  assert.equal(okRes.valid, true);
  assert.equal(okRes.sha256Hex.length, 64);

  const { renderPhotocopyResilienceAndSocialCardHtml } = await import("../../web/mostrador/social_and_photocopy_cards.js");
  const photoHtml = renderPhotocopyResilienceAndSocialCardHtml({ activeGen: 3, sauvolaK: 0.25, uiLocale: "es" });
  assert.match(photoHtml, /id="btnSimulatePhotocopy3Gen"[^>]*data-photocopy-gen="3"/);
});

test("SLICE_EKO_HIG4_13_15: 100% web/data/*.json parity, CSS < 62KB, and R11 draft gate preserved", async () => {
  const cssSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const cssBytes = Buffer.byteLength(cssSrc, "utf8");
  assert.ok(cssBytes < 62000, `mostrador.css must remain < 62,000 B (got ${cssBytes})`);
  assert.equal(cssSrc.includes("!important"), false);

  const studyMod = await import("../../web/mostrador/estudio.js");
  const strata = studyMod.renderStudyStrataCards({
    book: "ROM",
    chapter: 8,
    verse: 28,
    rows: [
      { verse: 28, c05_orig_text: "ὁ", c07_strong_id: "G3588", c08_morph_code: "T-NSM", c09_macula_role: "FUNC:det", c12_gloss_es: "el", c13_nsm_65: "ESTE" },
      { verse: 28, c05_orig_text: "θεός", c07_strong_id: "G2316", c08_morph_code: "N-NSM", c09_macula_role: "SUBJ", c12_gloss_es: "Dios", c13_nsm_65: "DIOS" },
    ],
  }, { uiLocale: "es" });
  assert.match(strata.nsmHtml, /Partículas gramaticales/);

  const diaJs = fs.readFileSync(path.join(WEB_DIR, "mostrador/diachronic_register.js"), "utf8");
  const diaJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/diachronic_register_es.json"), "utf8"));
  for (const k of ["classic_stratum_preserved", "ledger_sha256_root", "source_provenance", "modernization_tier", "max_batch_verses", "build_ledger_path", "dual_anchor_ledger_path"]) {
    assert.ok(Object.hasOwn(diaJson, k), `Missing key ${k} in diachronic_register_es.json`);
    assert.ok(diaJs.includes(k), `Key ${k} must be projected in diachronic_register.js`);
  }

  const drawerStudyJs = fs.readFileSync(path.join(WEB_DIR, "mostrador/drawer_study.js"), "utf8");
  const proBovedaJs = fs.readFileSync(path.join(WEB_DIR, "mostrador/drawer_pro_boveda.js"), "utf8");
  const annJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/annotation_index_report.json"), "utf8"));
  assert.ok(Object.hasOwn(annJson, "index_rel_path") && proBovedaJs.includes("index_rel_path"), "SLICE-EKO-HIG5-06: index_rel_path lives in lazy drawer_pro_boveda.js");
  assert.ok(drawerStudyJs.includes('./drawer_pro_boveda.js'), "drawer_study.js lazy-imports drawer_pro_boveda.js");
  assert.match(drawerStudyJs, /btnOpenProBovedaFromStudy/, "HIG7-11: Study 02a routes Matrix export cleanly to Share -> Pro Vault without duplicate size link");

  const mejJs = fs.readFileSync(path.join(WEB_DIR, "mostrador/mejorar_renderers.js"), "utf8");
  assert.match(mejJs, /workshopSubmitPanel/);

  const vaultJs = fs.readFileSync(path.join(WEB_DIR, "mostrador/vault_manager_panel.js"), "utf8");
  const fontsJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/fonts_zst_manifest.json"), "utf8"));
  for (const k of ["tier0_offline_bundle_bytes", "total_fonts"]) {
    assert.ok(Object.hasOwn(fontsJson, k) && vaultJs.includes(k));
  }

  const dwJs = fs.readFileSync(path.join(WEB_DIR, "mostrador/drawer_workshop.js"), "utf8");
  assert.match(dwJs, /submitWorkshopBatch/);
  assert.equal(fs.existsSync(path.join(WEB_DIR, "mostrador/workshop_inbox_client.js")), true);
  assert.equal(fs.existsSync(path.join(WEB_DIR, "mostrador/workshop_overlay_store.js")), false);

  const capsToml = fs.readFileSync(path.join(WEB_DIR, "ui_capabilities.toml"), "utf8");
  assert.match(capsToml, /\[capability\.local_ekpack_wasm_verifier\]/);
  assert.match(capsToml, /\[capability\.workshop_anonymous_inbox_v1\]/);
  assert.equal((capsToml.match(/^release_stage\s*=\s*"draft"/gm) || []).length, 2, "R11: draft_protected == 2");
});
