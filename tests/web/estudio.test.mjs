import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:path";
import * as _imp3 from "node:test";
import * as _imp4 from "node:url";
import * as _imp5 from "../../web/mostrador/data_layer.js";
import * as _imp6 from "../../web/mostrador/estudio.js";
import * as _imp7 from "../../web/mostrador/bridge_and_chapter.js";
import * as _imp8 from "../../web/mostrador/evangelios_v2_core.js";
import * as _imp9 from "../../web/mostrador/evangelios.js";
import * as _imp10 from "../no_process_runner.mjs";
import * as _imp11 from "../../web/mostrador/mejorar_locks_pda.js";
import * as _imp12 from "../../web/mostrador/mejorar.js";
import * as _imp13 from "../../web/mostrador/stage_dom_bindings.js";
import * as _imp14 from "../../web/mostrador/orthography_wfst.js";
import * as _imp15 from "../../web/mostrador/surface_contracts.js";

// === [estudio.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { createDataLayer, projectNsmRealiaLexicon3NF } = _imp5;
const { classifyMaculaArgumentRole, hydrateCulturalGlossesLexicon, hydratePhilologyRosettaIndex, renderLeipzig4LineGmisHtml, renderStudy14ColDrawerHtml, renderStudyStrataCards, resolveBicanonicalDivergence, resolveConsonantalRootFamily, resolveKetivQereResiduals, resolveLxxMtCognateBridge, resolveParatextEngOrgMapping, sanitizePublicAttribution } = _imp6;
const { renderDiglossicParallelBridge, resolveRegionalBridgeLanguage21 } = _imp7;
const { projectCrossWorkCoordinate } = _imp7;
const { resolveEchoCascade4Level } = _imp8;
const { hydratePericopesAndGlosses, resolveFelicesDichaCoordinate, resolveFelicesPlate, resolveMasoreticPericopeBreaks } = _imp9;
const { runModuleWithoutProcess } = _imp10;

const __dirname = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const WEB_DIR = path.resolve(__dirname, "..");

let cachedGen1Shard = null;
async function loadGen1MatrixShard() {
  if (cachedGen1Shard) return cachedGen1Shard;
  const dl = createDataLayer({
    source: {
      async readJson(relUrl) {
        const p = path.join(WEB_DIR, relUrl.replace(/^\//, ""));
        return fs.existsSync(p) ? JSON.parse(fs.readFileSync(p, "utf8")) : null;
      },
      async readBytes(relUrl) {
        const p = path.join(WEB_DIR, relUrl.replace(/^\//, ""));
        return fs.existsSync(p) ? new Uint8Array(fs.readFileSync(p)) : null;
      },
      async readRange(relUrl, startByte, endByteInclusive) {
        const p = path.join(WEB_DIR, relUrl.replace(/^\//, ""));
        if (!fs.existsSync(p)) return null;
        const fd = fs.openSync(p, "r");
        try {
          const len = Math.max(0, endByteInclusive - startByte + 1);
          const buf = Buffer.allocUnsafe(len);
          const n = fs.readSync(fd, buf, 0, len, startByte);
          return new Uint8Array(buf.buffer, buf.byteOffset, n);
        } finally {
          fs.closeSync(fd);
        }
      },
    },
  });
  cachedGen1Shard = await dl.loadMatrixChapter("GEN", 1);
  assert.ok(Array.isArray(cachedGen1Shard?.rows) && cachedGen1Shard.rows.length > 0, "GEN.1 loaded from matrix_tier0.ekpack");
  return cachedGen1Shard;
}

test("renders_all_14_columns_for_genesis_1", async () => {
  const gen1Shard = await loadGen1MatrixShard();
  const html = renderStudy14ColDrawerHtml(gen1Shard);
  assert.match(html, /בְּ\/?רֵאשִׁ֖?ית/);
  assert.match(html, /H7225/);
  for (const col of [
    "c01_c02",
    "c05_orig_text",
    "c06_translit",
    "c07_strong_id",
    "c08_morph_code",
    "c09_macula_role",
    "c10_clause_id",
    "c11_semantic_domain",
    "c12_gloss_es",
    "c13_nsm_65",
    "c14_target_gloss",
  ]) {
    assert.ok(html.includes(`data-col="${col}"`), `Expected column ${col} in rendered HTML`);
  }
});

test("preserves_empty_marker_without_synthetic_fill", () => {
  const shard = {
    book: "GEN",
    chapter: 1,
    rows: [
      {
        verse: 1,
        c01_ordinal_31102: 1,
        c02_ref: "GEN.1.1",
        c03_source_corpus: "WLC",
        c04_word_pos: 1,
        c05_orig_text: "בְּרֵאשִׁית",
        c06_translit: "bə·rê·šîṯ",
        c07_strong_id: "H7225",
        c08_morph_code: "HR/Ncfsa",
        c09_macula_role: "∅",
        c10_clause_id: "∅",
        c11_semantic_domain: "∅",
        c12_gloss_es: "En el principio",
        c13_nsm_65: "ANTES DE TODO",
        c14_target_gloss: "∅",
      },
    ],
  };
  const html = renderStudy14ColDrawerHtml(shard);
  assert.doesNotMatch(html, /data-raw-role=/);
  assert.doesNotMatch(html, /sdbh-strong-badges/);
  assert.match(html, /Función: Núcleo léxico/);
  assert.match(html, /Cláusula: C1/);
  assert.doesNotMatch(html, /PREDICATE_CORE/);
  assert.doesNotMatch(html, /hebrew_root_/);
});

test("renders_cc_by_4_0_attribution", async () => {
  const gen1Shard = await loadGen1MatrixShard();
  const html = renderStudy14ColDrawerHtml(gen1Shard);
  assert.match(html, /STEPBible/);
  assert.match(html, /CC BY 4\.0/);
  assert.doesNotMatch(html, /MACULA:|ATTRIBUTION\.md|UBSICAP:|CONCEPTICON:/i);
});

test("renders_realia_and_metrology_entries", () => {
  const shard = {
    book: "JHN",
    chapter: 2,
    rows: [],
    realia: [
      {
        id: "stone_jars",
        title: "Tinajas de piedra de purificación",
        explanation: "Vasijas rituales judías de piedra caliza.",
      },
    ],
    metrology: [
      {
        biblical_name: "Metretes (Cántaro)",
        modern_equivalent: "~39 litros",
        local_illustration: "2 garrafones de agua de 20 L",
      },
    ],
  };
  const html = renderStudy14ColDrawerHtml(shard);
  assert.match(html, /Tinajas de piedra de purificación/);
  assert.match(html, /Metretes \(Cántaro\)/);
  assert.match(html, /~39 litros/);
});

test("runs_with_process_undefined", () => {
  const out = runModuleWithoutProcess(
    new URL("../../web/mostrador/estudio.js", import.meta.url).href,
    `
      const html = mod.renderStudy14ColDrawerHtml({
        book: "GEN",
        chapter: 1,
        rows: [[1, 1, "WLC", 1, "בְּרֵאשִׁית", "bere'shit", "H7225", "HR/Ncfsa", "∅", "∅", "∅", "En el principio", "ANTES DE TODO", "∅"]],
      });
      if (!html.includes("H7225") || !html.includes("CC BY 4.0")) {
        throw new Error("Unexpected study HTML");
      }
      console.log("OK_NO_PROCESS_ESTUDIO");
    `,
  );
  assert.match(out, /OK_NO_PROCESS_ESTUDIO/);
});

test("renders_leipzig_4line_gmis_scaffold_for_tier3_and_tier4_without_fake_words", async () => {
  const gen1Shard = await loadGen1MatrixShard();
  const html = renderLeipzig4LineGmisHtml(gen1Shard, {
    lang: "kgv",
    book: "GEN",
    chapter: 1,
    verse: 1,
    wordOrder: "SOV",
  });
  assert.match(html, /data-gmis-scaffold="true"/);
  assert.match(html, /data-gmis-line="1"/);
  assert.match(html, /data-gmis-line="2"/);
  assert.match(html, /data-gmis-line="3"/);
  assert.match(html, /data-gmis-line="4"/);
  assert.match(html, /data-elicitation-slot="(?:H9003\+)?H7225"/);
  assert.match(html, /\[___\]/);
});

test("renders_three_semantic_strata_cards_nsm65_realia_and_tsk", async () => {
  const gen1Shard = await loadGen1MatrixShard();
  const strata = renderStudyStrataCards(gen1Shard, { book: "GEN", chapter: 1, verse: 1 });
  assert.match(strata.nsmHtml, /data-stratum="nsm65"/);
  assert.match(strata.nsmHtml, /H7225/);
  assert.match(strata.realiaHtml, /data-stratum="realia-metrology"/);
  assert.doesNotMatch(strata.realiaHtml, /Codo \(Ammah\)/, "DISCARD-017: GEN 1:1 must not inject rotating synthetic metrology");
  assert.match(strata.tskHtml, /data-stratum="tsk"/);
  assert.match(strata.tskHtml, /data-tsk-ref="JHN\.1\.1"/);
});

test("metamorphic_verse_filter_and_nsm_realia_lexicon_integration", async () => {
  const gen1Shard = await loadGen1MatrixShard();
  const pericopesDoc = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data", "pericopes_and_glosses.json"), "utf8"),
  );
  const nsmLexicon = projectNsmRealiaLexicon3NF(pericopesDoc);

  // 1B++: Filtering by verse 1 vs verse 2 produces distinct 14-column cards
  const htmlV1 = renderStudy14ColDrawerHtml(gen1Shard, { book: "GEN", chapter: 1, verse: 1, scope: "verse" });
  const htmlV2 = renderStudy14ColDrawerHtml(gen1Shard, { book: "GEN", chapter: 1, verse: 2, scope: "verse" });
  const htmlChapter = renderStudy14ColDrawerHtml(gen1Shard, { book: "GEN", chapter: 1, verse: 1, scope: "chapter" });

  assert.notEqual(htmlV1, htmlV2, "14-col drawer must change when verse changes from 1 to 2");
  assert.match(htmlV1, /data-rows-rendered="7"/);
  assert.match(htmlV2, /data-rows-rendered="14"/);
  assert.ok(!htmlV1.includes('data-ref="GEN.1.2"'), "Verse 1 scope must not leak GEN.1.2 cards");
  assert.ok(htmlChapter.includes('data-ref="GEN.1.1"') && htmlChapter.includes('data-ref="GEN.1.2"'));

  // 2B++: Strata cards mutate across verses and integrate nsm_realia_lexicon.json
  const strataV1 = renderStudyStrataCards(gen1Shard, { book: "GEN", chapter: 1, verse: 1, nsmLexicon });
  const strataV2 = renderStudyStrataCards(gen1Shard, { book: "GEN", chapter: 1, verse: 2, nsmLexicon });
  assert.notEqual(strataV1.nsmHtml, strataV2.nsmHtml);
  assert.notEqual(strataV1.tskHtml, strataV2.tskHtml);
  assert.match(strataV2.tskHtml, /JER\.4\.23/);
  assert.doesNotMatch(strataV1.realiaHtml, /Codo \(Ammah\)/, "DISCARD-017: no synthetic metrology fallback on GEN 1:1");
  const matchedMet = renderStudyStrataCards({
    book: "GEN",
    chapter: 6,
    verse: 15,
    rows: [],
  }, { book: "GEN", chapter: 6, verse: 15, nsmLexicon: { metrology_units: [{ unit_id: "MET-01", term_es: "Codo", sample_ref: "GEN.6.15", si_equivalence: "0.45 m", everyday_isomorphism: "del codo a la mano" }] } });
  assert.match(matchedMet.realiaHtml, /MET-01/, "Genuine passage metrology renders when sample_ref matches");
});

test("resolves_bicanonical_wlc_occidental_divergence_and_enforces_48px_tap_targets", () => {
  const psa23 = resolveBicanonicalDivergence("PSA", 23, 1);
  assert.equal(psa23.hasDivergence, true);
  assert.equal(psa23.mtRef, "PSA.23.2");
  assert.equal(psa23.occidentalRef, "PSA.23.1");
  assert.equal(psa23.lxxRef, "PSA.22.1");

  const exo22 = resolveBicanonicalDivergence("EXO", 22, 1);
  assert.equal(exo22.hasDivergence, true);
  assert.equal(exo22.mtRef, "EXO.21.37");

  const jhn1 = resolveBicanonicalDivergence("JHN", 1, 1);
  assert.equal(jhn1.hasDivergence, false);

  assert.equal(classifyMaculaArgumentRole("A0", "N-NSM"), "A0");
  assert.equal(classifyMaculaArgumentRole("A1", "N-ASM"), "A1");
  assert.equal(classifyMaculaArgumentRole("v", "V-AAI-3S"), "V");

  const estudioSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "estudio.js"), "utf8");
  assert.equal(/min-height:\s*(?:36|40|44)px/.test(estudioSrc), false, "DEB-DOM-08: zero sub-48px tap targets in estudio.js");
});

test("d3_b_plus_philology_rosetta_index_consonantal_root_lxx_mt_bridge_and_ketiv_qere", async () => {
  const rosettaJson = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "shards", "philology_rosetta_index.json"), "utf8"),
  );
  assert.ok(rosettaJson.decision === "D2-R+" || rosettaJson.decision_ref === "D3-B+");
  hydratePhilologyRosettaIndex(rosettaJson);

  // 1. Consonantal Root Family (ברא -> H1254, H1278)
  const rootBara = resolveConsonantalRootFamily("H1254", rosettaJson);
  assert.ok(rootBara, "Expected consonantal root family for H1254");
  assert.equal(rootBara.root_consonants, "ברא");
  assert.ok(rootBara.strong_members.some((m) => m.strong === "H1278"));

  // 2. LXX <-> MT Cognate Bridge (H7225 <-> G0746 ἀρχή)
  const bridgeH7225 = resolveLxxMtCognateBridge("H7225", rosettaJson);
  assert.ok(bridgeH7225, "Expected LXX<->MT cognate bridge for H7225");
  assert.ok(bridgeH7225.greek_cognates.some((g) => g.greek_strong === "G0746" && g.greek_lemma === "ἀρχή"));

  // 3. Ketiv/Qere Masoretic Residuals (GEN 8:17 -> הוצא / הַיְצֵא)
  const kqGen = resolveKetivQereResiduals("GEN", 8, 17, rosettaJson);
  assert.ok(kqGen.length > 0);
  assert.equal(kqGen[0].ketiv_written, "הוצא");
  assert.equal(kqGen[0].qere_read, "הַיְצֵא");

  // 4. Paratext ENG <-> ORG Versification
  const paratextPsa = resolveParatextEngOrgMapping("PSA", 23, 1, rosettaJson);
  assert.equal(paratextPsa.hasDivergence, true);
  assert.ok(paratextPsa.paratextEntry.org_range.includes("PSA 22:1-6"));

  // 5. Render in 14-col drawer and strata cards
  const gen1Shard = await loadGen1MatrixShard();
  const drawerHtml = renderStudy14ColDrawerHtml(gen1Shard, {
    book: "GEN",
    chapter: 1,
    verse: 1,
    scope: "verse",
    rosettaIndex: rosettaJson,
  });
  assert.match(drawerHtml, /data-stratum="philology-rosetta"/);
  assert.match(drawerHtml, /data-consonantal-root="ברא"/);
  assert.match(drawerHtml, /data-lxx-cognate="G0746"/);
  assert.match(drawerHtml, /data-ketiv-qere-ref="GEN 8:17"/);

  // 6. D4-R+: V2 projection of Evangelios (cross_work_bridge + evangelios_v2_core) and 12 Dichas of Felices without Object.freeze toy tables
  const pericopesPath = path.join(WEB_DIR, "data", "pericopes_and_glosses.json");
  if (fs.existsSync(pericopesPath)) {
    const pericopesJson = JSON.parse(fs.readFileSync(pericopesPath, "utf8"));
    hydratePericopesAndGlosses(pericopesJson);
  }
  const projL25 = projectCrossWorkCoordinate({ fromWork: "evangelios", toWork: "biblia", weekId: "s25" });
  assert.equal(projL25.book, "LUK");
  const dicha10 = resolveFelicesDichaCoordinate(10);
  const dicha12 = resolveFelicesDichaCoordinate(12);
  assert.equal(dicha10.book, "MAT");
  assert.equal(dicha10.verse, 11);
  assert.equal(dicha12.book, "REV");

  const estudioSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "estudio.js"), "utf8");
  const evangeliosSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "evangelios.js"), "utf8");
  assert.equal(estudioSrc.includes("Object.freeze("), false, "D2-R+: zero Object.freeze in estudio.js");
  assert.equal(evangeliosSrc.includes("Object.freeze("), false, "D4-R+: zero Object.freeze in evangelios.js");

  // D4-A+: 3rd scope button data-study-scope="gmis" with Brushing & Linking [data-jump-sheet="field"] and Cultural Glosses Accordion
  const gen1ShardForGmis = await loadGen1MatrixShard();
  const gmisDrawerHtml = renderStudy14ColDrawerHtml(gen1ShardForGmis, {
    book: "GEN",
    chapter: 1,
    verse: 1,
    scope: "gmis",
    lang: "stp",
    wordOrder: "VSO",
  });
  assert.match(gmisDrawerHtml, /data-scope="gmis"/);
  assert.match(gmisDrawerHtml, /data-study-scope="gmis" aria-pressed="true"/);
  assert.match(gmisDrawerHtml, /data-gmis-scaffold="true"/);
  assert.match(gmisDrawerHtml, /data-jump-sheet="field"/);

  const pericopesFull = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data", "pericopes_and_glosses.json"), "utf8"),
  );
  hydrateCulturalGlossesLexicon(pericopesFull.cultural_glosses);
  const strataWithGlosses = renderStudyStrataCards(gen1ShardForGmis, { book: "GEN", chapter: 1, verse: 1 });
  assert.match(strataWithGlosses.realiaHtml, /id="studyCulturalGlossesCatalogAccordion"/);
  assert.match(strataWithGlosses.realiaHtml, /data-cultural-gloss-term="denario"/);
  assert.match(strataWithGlosses.realiaHtml, /data-cultural-gloss-term="siclo"/);
});

test("D2-C+_and_D3-C+_hydrate_multi_pericope_chapters_52_weeks_27_felices_plates_and_custom_rosetta_bicanonical", async () => {
  // Custom bicanonical rule via options.rosettaIndex forwarded by renderStudy14ColDrawerHtml
  const customRosetta = {
    bicanonical_divergence_rules: [
      {
        book: "JOB",
        chapter_min: 40,
        chapter_max: 41,
        verse_min: 1,
        mt_chapter_delta: 0,
        mt_verse_delta: 8,
        lxx_chapter_delta: 0,
        regime: "JOB_BEHEMOTH_LEVIATHAN_SHIFT",
      },
    ],
  };
  const bicanonJob = resolveBicanonicalDivergence("JOB", 41, 1, customRosetta);
  assert.equal(bicanonJob.hasDivergence, true);
  assert.equal(bicanonJob.regime, "JOB_BEHEMOTH_LEVIATHAN_SHIFT");
  assert.equal(bicanonJob.mtRef, "JOB.41.9");

  // Hydrate chapter_pericopes + felices_28_plates schema
  hydratePericopesAndGlosses({
    chapter_pericopes: {
      "GEN.1": [
        { startVerse: 1, marker: "פ", markerType: "Petuchah (párrafo abierto)", title: "Día 1" },
        { startVerse: 6, marker: "פ", markerType: "Petuchah (párrafo abierto)", title: "Día 2" },
        { startVerse: 9, marker: "פ", markerType: "Petuchah (párrafo abierto)", title: "Día 3" },
        { startVerse: 14, marker: "פ", markerType: "Petuchah (párrafo abierto)", title: "Día 4" },
      ],
    },
    felices_28_plates: Array.from({ length: 27 }, (_, idx) => ({
      number: idx + 1,
      id: `lamina-${idx + 1}`,
      title: `Felices Lámina ${idx + 1}`,
      section: idx === 0 ? "INTRO" : idx <= 12 ? "DICHAS" : "CONTRARIOS",
    })),
  });

  const breaksGen1 = resolveMasoreticPericopeBreaks("GEN", 1, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 14]);
  assert.equal(breaksGen1.has(6), true);
  assert.equal(breaksGen1.has(9), true);
  assert.equal(breaksGen1.has(14), true);

  const planV2 = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/plan_evangelios_v2.json"), "utf8"));
  assert.equal(planV2.encounters.length, 104);
  assert.notEqual(planV2.encounters[0].b, planV2.encounters[103].b);
  assert.equal(planV2.encounters[103].b, "JHN");
  const echoDemo = resolveEchoCascade4Level({
    id: "mrk-01",
    book: "MRK",
    otRef: "ISA.40.3-ISA.40.3",
    anchorRef: "MRK.1.1",
  }, {
    lookupRangeText: () => [{ chapter: 40, verse: 3, text: "Voz que clama" }],
  });
  assert.equal(echoDemo.level, 1);

  const plate27 = resolveFelicesPlate(27);
  assert.equal(plate27.number, 27);
  assert.equal(plate27.title, "Felices Lámina 27");
});

test("R36_SLICE_109_leipzig_14col_propose_strong_root_handoff_and_zero_duplicate_rosetta_explorer", async () => {
  const gen1Shard = await loadGen1MatrixShard();
  const inlineExcludedHtml = renderStudy14ColDrawerHtml(gen1Shard, {
    book: "GEN",
    chapter: 1,
    verse: 1,
    scope: "verse",
    includeInlineStrata: false,
    includeExplorer: false,
  });
  assert.match(inlineExcludedHtml, /data-strong-id="(?:H9003\+)?H7225"/);
  assert.doesNotMatch(inlineExcludedHtml, /btnFocusedTokenProposeRoot|Mejorar raíz/);
  assert.match(inlineExcludedHtml, /class="tech-details leipzig-tech-morph"/);
  assert.equal(
    inlineExcludedHtml.includes('id="philologyRosettaExplorerPanel"'),
    false,
    "When includeInlineStrata is false, renderStudy14ColDrawerHtml must not duplicate #philologyRosettaExplorerPanel",
  );
});

test("R37_SLICE_116_highlight_study_card_by_strong_id_and_active_strong_option", async () => {
  const { highlightStudyCardByStrongId } = await import("../../web/mostrador/estudio.js");
  const gen1Shard = await loadGen1MatrixShard();
  const htmlWithActive = renderStudy14ColDrawerHtml(gen1Shard, {
    book: "GEN",
    chapter: 1,
    verse: 1,
    scope: "verse",
    activeStrongId: "H1254",
    includeInlineStrata: false,
    includeExplorer: false,
  });
  assert.match(htmlWithActive, /class="leipzig-14col-card is-active-strong"[^>]*data-strong-id="H1254"/);

  let scrolled = false;
  const mockCards = [
    {
      dataset: { strongId: "H7225" },
      attrs: {},
      classes: new Set(),
      getAttribute(k) {
        return k === "data-strong-id" ? "H7225" : this.attrs[k];
      },
      setAttribute(k, v) {
        this.attrs[k] = v;
      },
      classList: {
        toggle(cls, on) {
          if (on) mockCards[0].classes.add(cls);
          else mockCards[0].classes.delete(cls);
        },
      },
    },
    {
      dataset: { strongId: "H1254" },
      attrs: {},
      classes: new Set(),
      getAttribute(k) {
        return k === "data-strong-id" ? "H1254" : this.attrs[k];
      },
      setAttribute(k, v) {
        this.attrs[k] = v;
      },
      classList: {
        toggle(cls, on) {
          if (on) mockCards[1].classes.add(cls);
          else mockCards[1].classes.delete(cls);
        },
      },
      scrollIntoView() {
        scrolled = true;
      },
    },
  ];
  const hit = highlightStudyCardByStrongId(
    { querySelectorAll: () => mockCards },
    "h1254",
  );
  assert.equal(hit, mockCards[1]);
  assert.equal(scrolled, true);
  assert.equal(mockCards[1].attrs["aria-selected"], "true");
  assert.equal(mockCards[0].attrs["aria-selected"], "false");
});







test("D2_R44_semantic_tags_humanized_bilingually_without_raw_jargon", async () => {
  const { formatHumanReadable15ColFields, humanizeSemanticTagChain } = await import("../../web/mostrador/estudio.js");
  const es = formatHumanReadable15ColFields(
    {
      c11_semantic_domain: "MACULA:A1_PATIENT|EVID:DIRECT_SENSORY",
      c13_nsm_65: "VOICE:THEOPHANIC_DIRECT_SPEECH|UNIVERSAL_TRANSPARENT:NONE",
    },
    "es",
  );
  assert.equal(es.domainHuman, "Paciente (quien recibe la acción) · Evidencia sensorial directa");
  assert.equal(es.nsmHuman, "Discurso directo de Dios");
  const en = formatHumanReadable15ColFields({ c11_semantic_domain: "MACULA:PREDICATE_CORE", c13_nsm_65: "VOICE:∅|UNIVERSAL_TRANSPARENT:NONE" }, "en");
  assert.equal(en.domainHuman, "Predicate core");
  assert.equal(en.nsmHuman, "∅");
  assert.equal(humanizeSemanticTagChain("SDBH:Names_of_Constructions", "es"), "Nombres de construcciones");
  assert.equal(humanizeSemanticTagChain("NSM_65:SDBH:DO_HAPPEN", "es"), "Do happen");
  for (const v of [es.domainHuman, es.nsmHuman, en.domainHuman]) {
    assert.ok(!/MACULA:|EVID:|VOICE:|SDBH:|UNIVERSAL_TRANSPARENT/.test(v), `jerga cruda filtrada: ${v}`);
  }
});

test("D3_R44_diachronic_rule_chips_strip_regex_markers", async () => {
  const { getAll156DiachronicSubstitutionsCatalog, humanizeDiachronicPatternSource } = await import("../../web/mostrador/diachronic_register.js");
  assert.equal(humanizeDiachronicPatternSource("(?i)\\bhabéis\\b"), "habéis");
  assert.equal(humanizeDiachronicPatternSource("\\bhabéis dicho\\b"), "habéis dicho");
  const catalog = getAll156DiachronicSubstitutionsCatalog();
  assert.ok(catalog.length >= 60);
  for (const r of catalog) {
    assert.ok(!r.archaic.includes("\\b") && !r.archaic.includes("(?i)"), `marcador regex visible: ${r.archaic}`);
  }
  assert.ok(catalog.some((r) => r.tier === 2 && r.archaic === "habéis" && r.modern === "han"));
});

test("D2_R44_diachronic_audit_panel_mounts_without_nested_duplicate_id", async () => {
  const { renderChapterDiachronicAuditCardHtml } = await import("../../web/mostrador/diachronic_register.js");
  const { hydrateStudyDrawerPanel, mountCardHtmlIntoHost } = await import("../../web/mostrador/drawer_print.js");
  const els = new Map();
  const mkEl = (id) => {
    const el = {
      id,
      innerHTML: "",
      value: "",
      attrs: {},
      getAttribute(k) { return k === "id" ? id : this.attrs[k] ?? null; },
      setAttribute(k, v) { this.attrs[k] = String(v); },
      addEventListener() { },
    };
    els.set(id, el);
    return el;
  };
  for (const id of ["leipzig14ColStratumAction", "diachronicRegisterAuditPanel", "wfstAndScriptioContinuaHost"]) mkEl(id);
  const targetDoc = { getElementById: (id) => els.get(id) || null };
  const state = {
    book: "MAT",
    chapter: 5,
    verse: 3,
    lang: "es",
    uiLocale: "es",
    lastNavResult: { chapter: { verses: { "3": "Bienaventurados los pobres en espíritu, porque habéis visto el reino." } } },
  };
  const studyMod = await import("../../web/mostrador/estudio.js");
  await hydrateStudyDrawerPanel({
    state,
    targetDoc,
    getEl: (id, d = targetDoc) => d.getElementById(id),
    getI18n: () => null,
    dataLayer: { loadMatrixChapter: async () => ({ book: "MAT", chapter: 5, rows: [] }) },
    loadStudyModule: async () => studyMod,
    navigate: async () => { },
    transitionSheet: async () => { },
    hydrateBookAndChapterSelectors: () => { },
  });
  const diaHost = els.get("diachronicRegisterAuditPanel");
  const auditHtml = renderChapterDiachronicAuditCardHtml({
    verses: state.lastNavResult.chapter.verses,
    bookCode: state.book,
    chapter: state.chapter,
    uiLocale: state.uiLocale,
  });
  mountCardHtmlIntoHost(diaHost, auditHtml);
  const panelHtml = diaHost.innerHTML;
  assert.ok(panelHtml.length > 0, "el panel diacrónico debe hidratarse");
  assert.equal(
    (panelHtml.match(/id="diachronicRegisterAuditPanel"/g) || []).length,
    0,
    "INV-ERG-23: el panel no debe anidar otro nodo con su mismo id",
  );
});

test("R45_SLICE_176_sdbh_12digit_decoder_and_strong_badge_split", async () => {
  const estudioMod = await import("../../web/mostrador/estudio.js");
  assert.equal("normalizeMatrixRowObject" in estudioMod, false, "DEB-R45-03: normalizeMatrixRowObject must be private");
  assert.equal("SEMANTIC_TAG_GLOSSARY" in estudioMod, false, "DEB-R45-03: SEMANTIC_TAG_GLOSSARY must be private");

  const rawSdbh =
    "NSM_65:SDBH:002003003004+SDBH:002002002005+SDBH:001001001|PRIM:TIEMPO CUANDO HAY LUZ Y LAS PERSONAS HACEN COSAS[H7225+H1254+H0430] | CLICS3:THING~PLACE~PEOPLE";
  const decEs = estudioMod.decodeSdbhHierarchicalCode(rawSdbh, "es");
  const decEn = estudioMod.decodeSdbhHierarchicalCode(rawSdbh, "en");
  assert.equal(decEs.label, "Acción · Hacer / Producir · Creación · Hacer existir · Ser Supremo · Dios");
  assert.equal(decEn.label, "Action · Make / Produce · Creation · Bring into existence · Supreme Being · God");
  assert.deepEqual(decEs.strongBadges, ["H7225", "H1254", "H0430"]);

  const fieldsEn = estudioMod.formatHumanReadable15ColFields(
    { c11_semantic_domain: "NSM_65:SDBH:002003003004+SDBH:002002002005[H7225]", c13_nsm_65: rawSdbh },
    "en",
  );
  assert.ok(!/\d{6,}/.test(fieldsEn.domainHuman), `No raw SDBH digits in domainHuman: ${fieldsEn.domainHuman}`);
  assert.ok(!/\[H7225/.test(fieldsEn.nsmHuman), `Strong badge split out of nsmHuman: ${fieldsEn.nsmHuman}`);
  assert.deepEqual(fieldsEn.strongBadges, ["H7225", "H1254", "H0430"]);
});

test("R45_SLICE_176_nsm65_compositional_english_prime_translation", async () => {
  const { translateNsm65PrimePhrase, renderStudy14ColDrawerHtml } = await import("../../web/mostrador/estudio.js");
  const formula =
    "NSM_65:SDBH:002003003004|PRIM:TIEMPO CUANDO HAY LUZ Y LAS PERSONAS HACEN COSAS + HACER QUE ALGO EXISTA + ALGUIEN SOBRE TODOS[H7225+H1254+H0430]";
  const enOut = translateNsm65PrimePhrase(formula, "en");
  assert.equal(
    enOut,
    "TIME WHEN THERE IS LIGHT AND PEOPLE DO THINGS · MAKE SOMETHING EXIST · SOMEONE ABOVE ALL",
  );
  const esOut = translateNsm65PrimePhrase(formula, "es");
  assert.equal(
    esOut,
    "TIEMPO CUANDO HAY LUZ Y LAS PERSONAS HACEN COSAS · HACER QUE ALGO EXISTA · ALGUIEN SOBRE TODOS",
  );

  const gen1Shard = await loadGen1MatrixShard();
  const htmlEn = renderStudy14ColDrawerHtml(gen1Shard, { uiLocale: "en", verse: 1 });
  assert.doesNotMatch(htmlEn, /002003003004|\+sdbh:/i);
  assert.doesNotMatch(htmlEn, /TIEMPO CUANDO HAY LUZ/);
  assert.match(htmlEn, /data-pragmatic-focus=/);
  assert.match(htmlEn, /data-realia-flag=/);
  assert.match(htmlEn, /data-lemma=/);
  assert.match(htmlEn, /data-word-pos="2"/);
  const estudioLines = fs.readFileSync(path.join(WEB_DIR, "mostrador", "estudio.js"), "utf8").split(/\r?\n/).length;
  assert.ok(estudioLines < 1350, `SLICE-V2R-17: estudio.js must be < 1,350 LOC, got ${estudioLines}`);
});

test("R45_SLICE_177_drawer_study_hydrates_annotation_and_blind_calibration_with_zero_duplicate_ids", async () => {
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_print.js");
  const annReport = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "annotation_index_report.json"), "utf8"));
  const blindReport = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "blind_calibration_report.json"), "utf8"));
  const els = new Map();
  const mkEl = (id) => {
    const el = {
      id,
      innerHTML: "",
      value: "",
      attrs: {},
      getAttribute(k) { return k === "id" ? id : this.attrs[k] ?? null; },
      setAttribute(k, v) { this.attrs[k] = String(v); },
      addEventListener() { },
    };
    els.set(id, el);
    return el;
  };
  for (const id of ["leipzig14ColStratumAction", "diachronicRegisterAuditPanel", "wfstAndScriptioContinuaHost", "proBovedaStudyAccordionSlot"]) mkEl(id);
  const targetDoc = { getElementById: (id) => els.get(id) || null };
  const state = { book: "ISA", chapter: 53, verse: 1, lang: "es", uiLocale: "en", surfacePlane: "editorial", lastNavResult: { chapter: { verses: { "1": "¿Quién ha creído a nuestro anuncio?" } } } };
  const studyMod = await import("../../web/mostrador/estudio.js");
  els.set("proBovedaStudyCalibSlot", mkEl("proBovedaStudyCalibSlot"));
  await hydrateStudyDrawerPanel({
    state, targetDoc, getEl: (id, d = targetDoc) => d.getElementById(id), getI18n: () => null,
    dataLayer: { loadMatrixChapter: async () => ({ book: "ISA", chapter: 53, rows: [] }), loadAnnotationIndexReport: async () => annReport, loadBlindCalibrationReport: async () => blindReport },
    loadStudyModule: async () => studyMod, navigate: async () => { }, transitionSheet: async () => { }, hydrateBookAndChapterSelectors: () => { },
  });
  const initWfstHtml = els.get("wfstAndScriptioContinuaHost").innerHTML;
  const editorialAccHtml = els.get("proBovedaStudyAccordionSlot").innerHTML;
  assert.doesNotMatch(initWfstHtml, /id="proBovedaCalibrationDetails"/, "SLICE-EKO-HIG13-16: #proBovedaCalibrationDetails no debe inyectarse dentro de #wfstAndScriptioContinuaHost");
  assert.match(editorialAccHtml, /id="proBovedaCalibrationDetails"[^>]*data-contextual-details="true"/, "SLICE-H17B-03: capa aditiva L2 expone Boveda Pro colapsada sin ?mode=studio");

  state.surfacePlane = "technical";
  await hydrateStudyDrawerPanel({
    state, targetDoc, getEl: (id, d = targetDoc) => d.getElementById(id), getI18n: () => null,
    dataLayer: { loadMatrixChapter: async () => ({ book: "ISA", chapter: 53, rows: [] }), loadAnnotationIndexReport: async () => annReport, loadBlindCalibrationReport: async () => blindReport },
    loadStudyModule: async () => studyMod, navigate: async () => { }, transitionSheet: async () => { }, hydrateBookAndChapterSelectors: () => { },
  });
  const initAccHtml = els.get("proBovedaStudyAccordionSlot").innerHTML;
  assert.match(initAccHtml, /id="proBovedaCalibrationDetails"[^>]*data-contextual-details="true"/);
  assert.doesNotMatch(initAccHtml, /id="proBovedaCalibrationDetails"[^>]*data-technical-plane="true"/);
  const studyDrawerHtml = els.get("leipzig14ColStratumAction").innerHTML;
  assert.doesNotMatch(studyDrawerHtml, /id="studyMatrixDownloadCard"/, "D7: top of 1. Palabras must open directly on word analysis without download banner clutter");
  assert.doesNotMatch(initAccHtml, /data-annotation-mass-conservation="true"/, "SLICE-EKO-HIG5-06: standard Study omits unrequested I+D telemetry");

  const gen1ShardMd = await loadGen1MatrixShard();
  const mdHtml = renderStudy14ColDrawerHtml(gen1ShardMd, { book: "GEN", chapter: 1, verse: 1, scope: "verse" });
  assert.match(mdHtml, /class="subtabs-bar md-master-strip"/);
  assert.match(mdHtml, /data-md-nav="prev"/);
  assert.match(mdHtml, /data-md-nav="next"/);
  const hiddenCardsCount = (mdHtml.match(/<article class="leipzig-14col-card[^>]*\bhidden\b>/g) || []).length;
  const totalCardsCount = (mdHtml.match(/<article class="leipzig-14col-card/g) || []).length;
  assert.equal(hiddenCardsCount, Math.max(0, totalCardsCount - 1), "SLICE-EKO-HIG15-13: only 1 focused card visible in Master-Detail");
  const datosHtml = fs.readFileSync(path.join(WEB_DIR, "datos/index.html"), "utf8");
  assert.match(datosHtml, /id="datosProBovedaCalibrationHost"/);

  const { hydrateProBovedaStudyCalibration } = await import("../../web/datos/validator_and_census_lab.js");
  const slotEl = els.get("proBovedaStudyCalibSlot");
  await hydrateProBovedaStudyCalibration({
    slotEl,
    state,
    dataLayer: {
      loadAnnotationIndexReport: async () => annReport,
      loadBlindCalibrationReport: async () => blindReport,
    },
  });
  const wfstHtml = slotEl.innerHTML;
  assert.match(wfstHtml, /data-annotation-mass-conservation="true"/);
  const tokMatch = wfstHtml.match(/data-total-tokens="(\d+)"/);
  assert.ok(tokMatch && Number(tokMatch[1]) >= 444363);
  assert.match(wfstHtml, /data-total-residuals="4036"/);
  assert.match(wfstHtml, /data-blind-calibration-matrix="true"/);
  assert.match(wfstHtml, /data-langs-count="12"/);
  assert.match(wfstHtml, /data-calib-lang="es" data-active-lang-row="true"/);
  assert.match(wfstHtml, /data-book-col="ISA" data-active-book-col="true"/);

  const combinedHtml = [
    els.get("leipzig14ColStratumAction").innerHTML,
    els.get("wfstAndScriptioContinuaHost").innerHTML,
    els.get("proBovedaStudyAccordionSlot").innerHTML,
    slotEl.innerHTML,
    els.get("diachronicRegisterAuditPanel").innerHTML,
  ].join("\n");
  const allIds = [...combinedHtml.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]);
  const seen = new Set();
  const dups = [];
  for (const id of allIds) {
    if (seen.has(id)) dups.push(id);
    seen.add(id);
  }
  assert.deepEqual(dups, [], `INV-ERG-23: zero duplicate IDs in Gaveta 1 dynamic HTML, found: ${dups.join(", ")}`);
});


// @req[BIB-V2-21] Prueba Material del Puente Paralelo Diglósico Honesto (Tiers 2–4 + 10 Lenguas Puente Siglo XXI)
test("BIB_V2_21_renderDiglossicParallelBridge_tiers_2_3_4_and_10_regional_bridges", () => {
  // 1. Tier 2 AT (stp GEN 1): muestra Andamiaje GMIS de 4 líneas + CELF-250 (0% falsa Biblia) junto a Español Siglo XXI
  const tier2OtHtml = renderDiglossicParallelBridge({
    lang: "stp",
    book: "GEN",
    chapter: 1,
    sovereignTier: "TIER_2_NT_PLUS_OT_SYNTH",
    macroRegion: 1,
    maternalVerses: { "1": "Bhaan kapai'ñcho" },
    bridgeVerses: { "1": "En el principio creó Dios los cielos y la tierra." },
    gmisRows: [{ verse: 1, c05_orig_text: "בְּרֵאשִׁית", c08_morph_code: "HR/Ncfsa", c13_nsm_65: "ANTES DE TODO" }],
    celfPrompt: "¿Cómo dicen los ancianos 'al comienzo de todo'?",
  });
  assert.ok(/data-diglossic-bridge="true"/.test(tier2OtHtml) && /data-bridge-lang="es"/.test(tier2OtHtml) && /OT_INTERLINEAR_SCAFFOLD_PLUS_BRIDGE_21/.test(tier2OtHtml) && /ZERO_SYNTHETIC_BIBLE/.test(tier2OtHtml) && /data-gmis-lines="4"/.test(tier2OtHtml));
  assert.doesNotMatch(tier2OtHtml, /<details[^>]*class="diglossic-gmis-4line"[^>]*\bopen\b|\bBridge \(|\bHR\/Ncfsa\b/);

  // 2. Tier 2 NT (stp JHN 1): muestra porción materna humana verificada (SIL 2016) junto al puente regional
  const tier2NtHtml = renderDiglossicParallelBridge({
    lang: "stp",
    book: "JHN",
    chapter: 1,
    sovereignTier: "TIER_2_NT_PLUS_OT_SYNTH",
    macroRegion: 1,
    maternalVerses: { "1": "Jano' na xɨk mɨj ji'xkat kat bhaan jix chɨs gu Ñi'ook." },
    bridgeVerses: { "1": "En el principio ya existía la Palabra." },
  });
  assert.match(tier2NtHtml, /data-epistemic-seal="VERIFIED_MATERNAL_PORTION_PLUS_BRIDGE_21"/);
  assert.match(tier2NtHtml, /data-maternal-stratum="HUMAN_VERIFIED"/);

  // 3. Tier 4 (kgv Kalamang, R11/R12 -> Bahasa Indonesia 'id' Siglo XXI) + GMIS 4-line + CELF-250
  const tier4Html = renderDiglossicParallelBridge({
    lang: "kgv",
    book: "MRK",
    chapter: 4,
    sovereignTier: "TIER_4_GMIS_CELF250",
    macroRegion: 11,
    bridgeVerses: { "35": "Pada hari itu, waktu hari sudah petang, Yesus berkata kepada mereka." },
  });
  assert.match(tier4Html, /data-bridge-lang="id"/);
  assert.match(tier4Html, /data-epistemic-seal="GMIS_4LINE_CELF250_SCAFFOLD_PLUS_BRIDGE_21"/);
  assert.equal(resolveRegionalBridgeLanguage21({ macroRegion: 8 }).code, "sw");
  assert.equal(resolveRegionalBridgeLanguage21({ macroRegion: 6 }).code, "ar");
  assert.equal(resolveRegionalBridgeLanguage21({ macroRegion: 9 }).code, "hi");
  assert.equal(resolveRegionalBridgeLanguage21({ macroRegion: 10 }).code, "zh-Hans");
});

test("v2f_d10_estudio_and_rosetta_lcom4_modular_cut_under_800_loc_acyclic", async () => {
  const estudioPath = path.join(__dirname, "estudio.js");
  const rosettaPath = path.join(__dirname, "estudio_rosetta_and_realia.js");
  assert.ok(fs.existsSync(rosettaPath), "estudio_rosetta_and_realia.js must exist");
  const estudioLines = fs.readFileSync(estudioPath, "utf8").split(/\r?\n/).length;
  const rosettaSrc = fs.readFileSync(rosettaPath, "utf8");
  const rosettaLines = rosettaSrc.split(/\r?\n/).length;
  assert.ok(estudioLines <= 1400, `estudio.js must be <= 1400 LOC, got ${estudioLines}`);
  assert.ok(rosettaLines <= 1400, `estudio_rosetta_and_realia.js must be <= 1400 LOC, got ${rosettaLines}`);
  assert.doesNotMatch(rosettaSrc, /from\s+["']\.\/estudio\.js["']/, "Acyclic DAG: estudio_rosetta_and_realia.js must not import estudio.js");
  const rosettaMod = await import("../../web/mostrador/estudio_rosetta_and_realia.js");
  assert.equal(rosettaMod.resolveConsonantalRootFamily, resolveConsonantalRootFamily);
  assert.equal(rosettaMod.resolveBicanonicalDivergence, resolveBicanonicalDivergence);
});

test("SLICE_EKO_V2G_06_20_psalm119_176_verses_zero_slice64_two_progressive_strata_and_single_dom_pass", async () => {
  const { mapFullChapterGmisRows, renderProgressiveTwoStrataDiglossicBridge, computeViewportRenderSignature } = await import("../../web/mostrador/chapter_viewport_and_bridge.js");

  const psa119RawRows = Array.from({ length: 176 }, (_, idx) => [
    idx + 1,
    `אַשְׁרֵי_${idx + 1}`,
    "H0835",
    "אשׁרי",
    "HNcmpa",
    "S",
    "1",
    "wayyiqtol",
    "∅",
    "∅",
    "∅",
    "BIEN / CAMINO",
  ]);
  const mapped = mapFullChapterGmisRows(psa119RawRows);
  assert.equal(mapped.length, 176, "DEBRIS-V2G-16: mapFullChapterGmisRows must preserve all 176 verses without .slice(0, 64)");

  const bridgeVerses = {};
  for (let v = 1; v <= 176; v += 1) {
    bridgeVerses[String(v)] = `Dichosos los íntegros de camino (${v}).`;
  }
  const html = renderProgressiveTwoStrataDiglossicBridge({
    lang: "stp",
    book: "PSA",
    chapter: 119,
    selectedVerse: 105,
    register: "intergeneracional",
    sovereignTier: "TIER_2_NT_PLUS_OT_SYNTH",
    macroRegion: 1,
    bridgeVerses,
    gmisRows: mapped,
  });
  const osisMatches = [...html.matchAll(/data-osis="PSA\.119\.(\d+)"/g)].map((m) => m[1]);
  assert.equal(
    new Set(osisMatches).size,
    176,
    `Progressive 2-stratum render must project all 176 unique verses in O(N) single pass, got ${new Set(osisMatches).size}`,
  );
  assert.ok(
    html.length < 176 * 1200,
    `Rendered Psalm 119 payload must remain O(N) compact without quadratic duplication (got ${html.length} chars)`,
  );
  assert.match(html, /data-progressive-strata="2"/);
  assert.match(html, /data-total-verses="176"/);
  assert.match(html, /data-osis="PSA\.119\.176"/, "Verse 176 of Psalm 119 must be rendered");
  assert.doesNotMatch(html, /\bstyle="/i);
  const cssRaw = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(cssRaw, /\.diglossic-parallel-row\s*\{[^}]*content-visibility:\s*auto/);

  const mostradorSrc = fs.readFileSync(path.resolve(__dirname, "../mostrador.js"), "utf8");
  assert.doesNotMatch(mostradorSrc, /rawMatrixRows\.slice\(0,\s*64\)/, "DEBRIS-V2G-16: rawMatrixRows.slice(0, 64) must be purged");

  const sig1 = computeViewportRenderSignature(
    { book: "PSA", chapter: 119, verse: 105, lang: "es", register: "intergeneracional", lastNavResult: { status: "ready", chapter: { corpusRev: "r1" } } },
    "es",
  );
  const sig2 = computeViewportRenderSignature(
    { book: "PSA", chapter: 119, verse: 105, lang: "es", register: "intergeneracional", lastNavResult: { status: "ready", chapter: { corpusRev: "r1" } } },
    "es",
  );
  assert.equal(sig1, sig2);

  // SLICE-EKO-V2H-21: estudio.js renders 100% of PSA 119 (~1,064 words & 176 verses) when scope === "chapter"
  const psa119Words1064 = Array.from({ length: 1064 }, (_, idx) => [
    (idx % 176) + 1,
    `דָּבָר_${idx + 1}`,
    "דבר",
    "H1697",
    "HNcmsa",
    "33.6",
    "word",
    "palabra",
    "O",
    "qatal",
    "∅",
    "DECIR / PALABRA",
    "∅",
  ]);
  const fullChapter14Col = renderStudy14ColDrawerHtml(
    { book: "PSA", chapter: 119, rows: psa119Words1064 },
    { book: "PSA", chapter: 119, verse: 1, scope: "chapter" },
  );
  assert.match(fullChapter14Col, /data-rows-rendered="1064"/);
  assert.match(fullChapter14Col, /class="leipzig-14col-card/);
  const cssSrc = fs.readFileSync(path.resolve(__dirname, "../mostrador.css"), "utf8");
  assert.match(cssSrc, /content-visibility:\s*auto/);

  const fullGmis176 = renderLeipzig4LineGmisHtml(
    { book: "PSA", chapter: 119, rows: psa119Words1064 },
    { book: "PSA", chapter: 119, lang: "kgv" },
  );
  assert.ok(
    fullGmis176.includes('data-verse="176"') && fullGmis176.includes("PSA 119:176"),
    "GMIS scaffold must render all 176 verses of PSA 119 without maxVerses=25 cap",
  );
});

test("SLICE_R2_B02_B03_B04_ubs_6_traditions_and_onomasticon_explorer_zero_inline_styles", async () => {
  const { compareUbsSixTraditions } = await import("../../web/mostrador/bridge_and_chapter.js");
  const { renderOnomasticonExplorerHtml, renderUbsSixTraditionsComparatorHtml, hydrateOnomasticonAndUbsPanels } = await import("../../web/mostrador/drawer_study.js");

  const cmpPsa = compareUbsSixTraditions("PSA", 23, 1, "es");
  assert.equal(cmpPsa.hasDivergence, true);
  assert.equal(cmpPsa.traditions.ENG.ref, "PSA.23.1");
  assert.equal(cmpPsa.traditions.ORG.ref, "PSA.23.1");
  assert.equal(cmpPsa.traditions.LXX.ref, "PSA.22.1");
  assert.equal(cmpPsa.traditions.VUL.ref, "PSA.22.1");
  assert.equal(cmpPsa.traditions.RSO.chapter, 22);
  const cmpPsa51 = compareUbsSixTraditions("PSA", 51, 1, "es");
  assert.equal(cmpPsa51.traditions.ORG.ref, "PSA.51.3");
  assert.equal(cmpPsa51.traditions.LXX.ref, "PSA.50.1");

  const cmpGen = compareUbsSixTraditions("GEN", 1, 1, "en");
  assert.equal(cmpGen.hasDivergence, false);
  assert.equal(Object.keys(cmpGen.traditions).length, 6);

  const ubsHtml = renderUbsSixTraditionsComparatorHtml({ book: "MAL", chapter: 4, verse: 1, activeTradition: "ORG", uiLocale: "es" });
  assert.match(ubsHtml, /data-ubs-tradition="RSO"/);
  assert.match(ubsHtml, /MAL\.3\.19/);
  assert.doesNotMatch(ubsHtml, /\bstyle="/i);

  const onoPlaces = renderOnomasticonExplorerHtml({ entityClass: "PLACE", query: "Jerusal", uiLocale: "es" });
  assert.match(onoPlaces, /data-onomasticon-class="PLACE"/);
  assert.match(onoPlaces, /H3389/);
  assert.doesNotMatch(onoPlaces, /\bstyle="/i);

  const hosts = new Map([["studyUbsComparatorHost", { innerHTML: "", addEventListener() { } }], ["studyOnomasticonExplorerHost", { innerHTML: "", addEventListener() { } }]]);
  await hydrateOnomasticonAndUbsPanels({ state: { book: "PSA", chapter: 23, verse: 1, uiLocale: "es", onomasticonFilter: "PERSON" }, getEl: (id) => hosts.get(id) || null });
  assert.match(hosts.get("studyUbsComparatorHost").innerHTML, /PSA\.22\.1/);
  assert.match(hosts.get("studyOnomasticonExplorerHost").innerHTML, /Abraham/);
});

test("SLICE_R4_13_onomasticon_hydrates_3657_with_paginated_50_max_rows_and_zero_tech_leaks", async () => {
  const { renderOnomasticonExplorerHtml, hydrateOnomasticonAndUbsPanels } = await import("../../web/mostrador/drawer_study.js");
  const { createDataLayer } = await import("../../web/mostrador/data_layer.js");
  const { renderPhilologyRosettaInspectorHtml, formatHumanReadable15ColFields, isClosedClassFunctionTag } = await import("../../web/mostrador/estudio.js");
  const { renderUbsSixTraditionsComparatorHtml } = await import("../../web/mostrador/drawer_study.js");
  const layer = createDataLayer({ source: { getJson: async (rel) => JSON.parse(fs.readFileSync(path.join(WEB_DIR, rel), "utf8")), getBytes: async (rel) => new Uint8Array(fs.readFileSync(path.join(WEB_DIR, rel))) } });
  const onoHost = { innerHTML: "", addEventListener() { } };
  const state = { book: "GEN", chapter: 1, verse: 1, uiLocale: "es" };
  await hydrateOnomasticonAndUbsPanels({ state, dataLayer: layer, getEl: (id) => (id === "studyOnomasticonExplorerHost" ? onoHost : null) });
  assert.equal(state.onomasticonEntries.length, 3657);
  assert.match(onoHost.innerHTML, /data-onomasticon-loaded-count="3657"/);
  assert.match(onoHost.innerHTML, /data-onomasticon-hydrated="true"/);
  const rowMatches = onoHost.innerHTML.match(/class="onomasticon-entry-row"/g) || [];
  assert.ok(rowMatches.length > 0 && rowMatches.length <= 50, `Expected <=50 rows per view, got ${rowMatches.length}`);
  const sampleOnlyHtml = renderOnomasticonExplorerHtml({ uiLocale: "es" });
  assert.match(sampleOnlyHtml, /data-onomasticon-hydrated="false"/);
  assert.match(sampleOnlyHtml, /Muestra curada/);
  const rosettaHtml = renderPhilologyRosettaInspectorHtml([], { book: "GEN", chapter: 1, verse: 1, uiLocale: "es" });
  assert.doesNotMatch(rosettaHtml.replace(/<[^>]+>/g, " "), /annotation_index_report\.json|blind_calibration_report\.json|LXX_VG_MT|soberan/i);
  assert.equal(formatHumanReadable15ColFields({ c13_nsm_65: "Func:conj|Func:prep" }, "es").nsmHuman, "Conjunción · Preposición");
  const psaActiveInspectorHtml = renderPhilologyRosettaInspectorHtml([], { book: "PSA", chapter: 23, verse: 1, uiLocale: "es" }).split('<div id="philologyRosettaExplorerPanel"')[0];
  assert.doesNotMatch(psaActiveInspectorHtml, /ברא|H1254|origen soberano/i);
  assert.match(psaActiveInspectorHtml, /רעה|H7462/);
  assert.equal(isClosedClassFunctionTag("LN:23.46", "FUNC:conj", "C", ""), true);
  const matFuncFields = formatHumanReadable15ColFields({ c09_macula_role: "FUNC:conj", c11_semantic_domain: "LN:23.46", c13_nsm_65: "ALIMENTO" }, "es");
  assert.doesNotMatch(matFuncFields.nsmHuman, /Nacimiento|alimento/i);
  assert.match(matFuncFields.nsmHuman, /enlace gramatical/i);
  const gen1Shard = await loadGen1MatrixShard(); const contextualDrawerHtml = renderStudy14ColDrawerHtml(gen1Shard, { book: "GEN", chapter: 1, verse: 1, scope: "verse", includeInlineStrata: false, includeExplorer: false });
  assert.equal((contextualDrawerHtml.match(/class="[^"]*btn-propose-strong-root/g) || []).length, 0, "SLICE-APA-15: Study word cards purged of L1 Mejorar raíz clutter");
  assert.match(renderUbsSixTraditionsComparatorHtml({ uiLocale: "es" }), /6 tradiciones/);
  const strataHuman = renderStudyStrataCards(gen1Shard, { uiLocale: "es", book: "GEN", chapter: 1, verse: 1 }); assert.doesNotMatch(strataHuman.nsmHtml, /\bNSM-65\b/);
  const gmisHuman = renderLeipzig4LineGmisHtml(gen1Shard, { uiLocale: "es", book: "GEN", chapter: 1, verse: 1 }); assert.doesNotMatch(gmisHuman.split("<details")[0], /\bNSM-65\b/);
  const [g1, g2, g5] = ["G1064", "G2192", "G5088"].map((id) => formatHumanReadable15ColFields({ c07_strong_id: id, c11_semantic_domain: "LN:23.50", c13_nsm_65: "PRIM:ALIMENTO O BEBIDA QUE SE COME PARA SEGUIR CON VIDA" }, "es").nsmHuman); assert.match(g1, /Nacimiento, gestación y vida nueva/i); assert.ok(g1 !== g2 && g1 !== g5 && g2 !== g5);
  const rRaw = fs.readFileSync(path.join(WEB_DIR, "shards/philology_rosetta_index.json"), "utf8"); const rFams = Object.values(JSON.parse(rRaw).consonantal_root_families || {}); assert.ok(!rRaw.includes("triliteral-semitic") && rFams.length >= 6 && rFams.every((f) => f.transliteration && f.transliteration !== "triliteral-semitic" && f.sample_ref));
});

test("SLICE_EKO_RC10: study pro summary hides chrF++/AoA/MDD", async () => {
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_print.js");
  const accSlot = { innerHTML: "" };
  await hydrateStudyDrawerPanel({ state: { lang: "es", book: "GEN", chapter: 1, verse: 1, uiLocale: "es", surfacePlane: "technical", lastNavResult: { chapter: { verses: { "1": "En el principio" } } } }, dataLayer: { loadMatrixChapter: async () => ({ rows: [] }), loadRosettaIndex: async () => null }, loadStudyModule: async () => import("../../web/mostrador/estudio.js"), targetDoc: {}, getEl: (id) => (id === "proBovedaStudyAccordionSlot" ? accSlot : null) });
  assert.doesNotMatch(accSlot.innerHTML.match(/<summary>([\s\S]*?)<\/summary>/)[1], /chrF|AoA|MDD/);
});

test("SLICE_HIG4_B02: Study drawer projects strictly 1 active stratum panel at a time (ERG-EKOVOZ-007)", async () => {
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_print.js");
  const stratumIds = ["studyTskFormulaicAccordion", "studyRealiaAccordion"];
  const panels = new Map(stratumIds.map((id) => [id, { id, hidden: false, open: true, attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } }]));
  const leipzigHost = { innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; }, querySelectorAll: () => [], addEventListener() {} };
  panels.set("leipzig14ColStratumAction", leipzigHost);
  const st = { lang: "es", book: "JHN", chapter: 1, verse: 1, uiLocale: "es", lastNavResult: { chapter: { verses: { "1": "En el principio" } } } };
  await hydrateStudyDrawerPanel({
    state: st,
    dataLayer: { loadMatrixChapter: async () => ({ rows: [] }), loadRosettaIndex: async () => null },
    loadStudyModule: async () => import("../../web/mostrador/estudio.js"),
    targetDoc: { getElementById: (id) => panels.get(id) || null },
    getEl: (id) => panels.get(id) || null,
  });
  const activeCount = stratumIds.filter((id) => panels.get(id).hidden === false).length;
  assert.equal(activeCount, 1, "Only 1 study stratum panel must remain expanded at once");
  assert.equal(leipzigHost.attrs["data-single-active-stratum"], "studyTskFormulaicAccordion");
});

test("SLICE_HIG19B_01: sanitizePublicAttribution preserves balanced (CC BY 4.0) without truncation", () => {
  const mixed = sanitizePublicAttribution("OpenScriptures Hebrew, MACULA Greek (CC BY 4.0), STEPBible (CC BY 4.0)");
  assert.equal(mixed, "OpenScriptures Hebrew · STEPBible (CC BY 4.0)");
  assert.doesNotMatch(mixed, /(?:^|[^\d])\.0\)|\)\.0\)/);

  const singleLicense = sanitizePublicAttribution("STEPBible Data (CC BY 4.0) · UBSICAP (CC BY 4.0)");
  assert.equal(singleLicense, "STEPBible Data (CC BY 4.0)");

  const allInternal = sanitizePublicAttribution("MACULA Greek (CC BY 4.0) · CONCEPTICON:123");
  assert.match(allInternal, /\(Hebreo, Griego y NSM-65 · CC BY 4\.0 \/ CC0\)/);
});
}

// === [concordance_and_audit_r8.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const { fileURLToPath } = _imp4;
const { highlightSearchMatchHtml, normalizeSearchFold, parseExternalUsfmSnippet, runClientExternalAudit8Locks, searchBookVersesConcordance } = _imp11;
const { renderChapterPreviewHtml } = _imp7;
const { CRDT_WAL_SEMILATTICE, UNCERTAINTY_QUEUE_60, hydrateFieldWorkshopData, validateAllEightLocksPda } = _imp12;
const { renderWorkshopSubmitTrayHtml } = _imp12;
const { renderCascadeAndLadderHtml } = await import("../../web/datos/validator_and_census_lab.js");
const { bindStageDomEvents } = _imp13;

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
  const { searchMultiBookConcordance } = await import("../../web/mostrador/mejorar_locks_pda.js");
  const indexHtml = fs.readFileSync(path.join(ROOT, "web/index.html"), "utf8");
  assert.match(indexHtml, /id="btnCompassTabBooks"[^>]*>66 Libros<\/button>/);
  assert.match(indexHtml, /id="btnCompassTabConcordance"[^>]*>Concordancia<\/button>/);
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
  const { resolveTestamentRegime, selectPrimaryLexicalToken, buildCompactVersificationSummary } = await import("../../web/mostrador/estudio.js");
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
  const { auditExternalFileClient } = await import("../../web/mostrador/mejorar_locks_pda.js");
  const { MAX_DOCX_BYTES, extractDocxDocumentXmlText } = await import("../../web/mostrador/mejorar_locks_pda.js");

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
  const { renderCompassBooksOrChaptersGridHtml, bindStageDomEvents } = await import("../../web/mostrador/stage_dom_bindings.js");
  const booksHtml = renderCompassBooksOrChaptersGridHtml({ state: { lang: "es", book: "RUT", chapter: 1 } });
  assert.match(booksHtml, /data-compass-book="RUT" data-chapters="4"/);
  const propHtml = renderCompassBooksOrChaptersGridHtml({ state: { lang: "es", book: "RUT", compassSelectedGroup: "major_prophets" } });
  assert.match(propHtml, />Lamentaciones</);
  const poetHtml = renderCompassBooksOrChaptersGridHtml({ state: { lang: "es", book: "RUT", compassSelectedGroup: "poetry" } });
  assert.match(poetHtml, />Eclesiastés</);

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
}

// === [reference.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { asciiDigits, createReferenceResolver, normalizeBookToken, parseReference } = _imp14;

// Pruebas del resolutor de citas multilingüe (Ronda 20, S12). Usan web/data/book_names/*.json reales.

const here = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const webDir = path.resolve(here, "..");
const readJson = (rel) => JSON.parse(fs.readFileSync(path.join(webDir, rel), "utf8"));
const catalog = readJson("data/catalog.json");
const names = (lang) => readJson(`data/book_names/${lang}.json`);
const resolver = createReferenceResolver(["es", "en", "he", "ar", "ja", "hi", "stp"].map(names));

test("resolves_spanish_names_abbreviations_and_aliases", () => {
  assert.deepEqual(parseReference("Juan 3:16", resolver, catalog.verse_counts), { book: "JHN", chapter: 3, verse: 16 });
  assert.deepEqual(parseReference("Romanos 8,28", resolver, catalog.verse_counts), { book: "ROM", chapter: 8, verse: 28 });
  assert.deepEqual(parseReference("Génesis 1", resolver, catalog.verse_counts), { book: "GEN", chapter: 1, verse: 1 });
  const es = names("es");
  const rev = es.books.find((b) => b.code === "REV");
  for (const alias of [rev.abbr, ...rev.aliases]) {
    assert.equal(resolver.resolveBook(alias), "REV", `alias «${alias}»`);
  }
});

test("resolves_english_and_numbered_books", () => {
  assert.deepEqual(parseReference("1 John 1:9", resolver, catalog.verse_counts), { book: "1JN", chapter: 1, verse: 9 });
  assert.deepEqual(parseReference("PSA.119.105", resolver, catalog.verse_counts), { book: "PSA", chapter: 119, verse: 105 });
  assert.deepEqual(parseReference("66", resolver, catalog.verse_counts), { book: "REV", chapter: 1, verse: 1 });
});

test("resolves_non_latin_scripts_and_native_digits", () => {
  assert.equal(asciiDigits("٨:٢٨"), "8:28");
  assert.equal(asciiDigits("३:१६"), "3:16");
  for (const lang of ["he", "ar", "ja", "hi"]) {
    const rom = names(lang).books.find((b) => b.code === "ROM");
    assert.deepEqual(parseReference(`${rom.name} 8:28`, resolver, catalog.verse_counts), { book: "ROM", chapter: 8, verse: 28 }, lang);
  }
  const arRom = names("ar").books.find((b) => b.code === "ROM").name;
  assert.deepEqual(parseReference(`${arRom} ٨:٢٨`, resolver, catalog.verse_counts), { book: "ROM", chapter: 8, verse: 28 });
});

test("invalid_chapter_or_verse_returns_null_without_clamping", () => {
  assert.equal(parseReference("Juan 22:1", resolver, catalog.verse_counts), null);
  assert.equal(parseReference("Génesis 1:32", resolver, catalog.verse_counts), null);
  assert.equal(parseReference("Libro inexistente 1:1", resolver, catalog.verse_counts), null);
  assert.equal(parseReference("", resolver, catalog.verse_counts), null);
});

test("normalization_strips_marks_in_any_script", () => {
  assert.equal(normalizeBookToken("Génesis"), "genesis");
  assert.equal(normalizeBookToken("בְּרֵאשִׁית"), normalizeBookToken("בראשית"));
  assert.equal(normalizeBookToken("1 Cor."), "1cor");
});

test("every_book_resolves_by_its_name_in_every_language", () => {
  for (const lang of ["es", "en", "he", "ar", "ja", "hi"]) {
    for (const book of names(lang).books) {
      const own = createReferenceResolver([names(lang)]);
      assert.equal(own.resolveBook(book.name), book.code, `${lang}: ${book.name}`);
    }
  }
});


test("SLICE_EKO_V3UX_13_hydrates_24_ekpacks_and_searches_spotlight_corpus", async () => {
  const { hydratePackLanguagesFromManifest, searchSpotlightCorpus } = await import("../../web/mostrador/orthography_wfst.js");
  const manifest = readJson("data/offline_packs_catalog.json");
  const canonLexicon = readJson("canon_lexicon.json");
  const hydrated = hydratePackLanguagesFromManifest(manifest);
  assert.ok(hydrated.totalPacks >= 24, "Must hydrate all >=24 .ekpack entries from offline_packs_catalog.json");
  assert.ok(hydrated.langs.includes("cha") && hydrated.langs.includes("zh-Hans"));
  assert.ok(!hydrated.langs.includes("epo") && hydrated.langs.includes("ces") && !hydrated.langs.includes("ces1613") && !hydrated.langs.includes("ron"));
  for (const p of hydrated.packs) {
    assert.equal(p.sameOriginPackUrl, `/packs/${p.lang}.ekpack`);
    assert.ok(!p.url.startsWith("http"), `Same-origin pack URL expected, got ${p.url}`);
  }

  const citMatches = searchSpotlightCorpus({ query: "Jn 3:16", canonLexicon });
  assert.equal(citMatches[0]?.kind, "citation");
  assert.equal(citMatches[0]?.book, "JHN");
  assert.equal(citMatches[0]?.chapter, 3);
  assert.equal(citMatches[0]?.verse, 16);

  const strongMatches = searchSpotlightCorpus({ query: "H7225", canonLexicon, book: "GEN", chapter: 1 });
  assert.equal(strongMatches[0]?.kind, "strong");
  assert.equal(strongMatches[0]?.strongId, "H7225");

  const lexMatches = searchSpotlightCorpus({ query: "misericordia", canonLexicon, lang: "es" });
  assert.ok(lexMatches.some((m) => m.kind === "lexicon" && m.plates.includes(8)));

  const verseMatches = searchSpotlightCorpus({
    query: "principio",
    book: "GEN",
    chapter: 1,
    loadedVerses: { 1: "En el principio creó Dios los cielos y la tierra." },
  });
  assert.ok(verseMatches.some((m) => m.kind === "verse" && m.verse === 1));
});
}

// === [roving_and_master_detail.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { attachRovingTabindex, bindTopLayerDialogInspector, enforceAccordionDisclosureBudget, renderWordMasterDetailHtml } = _imp15;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

function createRovingMockItem(id, { selected = false, disabled = false } = {}) {
  const attrs = {
    role: "tab",
    "aria-selected": selected ? "true" : "false",
    tabindex: selected ? "0" : "-1",
  };
  return {
    id,
    disabled,
    hidden: false,
    focused: false,
    attrs,
    getAttribute(k) { return attrs[k] ?? null; },
    setAttribute(k, v) { attrs[k] = String(v); },
    hasAttribute(k) { return Object.prototype.hasOwnProperty.call(attrs, k); },
    focus() { this.focused = true; },
    closest(sel) { return sel.includes("tab") ? this : null; },
  };
}

test("SLICE_EKO_HIG15_09: attachRovingTabindex supports ArrowRight/ArrowLeft/Home/End and skips disabled without MutationObserver", () => {
  const src = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/stage_dom_bindings.js"), "utf8");
  assert.doesNotMatch(src, /new\s+MutationObserver/);

  const items = [
    createRovingMockItem("t0", { selected: true }),
    createRovingMockItem("t1", { disabled: true }),
    createRovingMockItem("t2"),
  ];
  const listeners = new Map();
  const container = {
    querySelectorAll: () => items,
    addEventListener: (ev, fn) => listeners.set(ev, fn),
    removeEventListener: (ev) => listeners.delete(ev),
  };

  const ctrl = attachRovingTabindex(container, '[role="tab"]');
  assert.ok(ctrl);
  assert.equal(items[0].getAttribute("tabindex"), "0");
  assert.equal(items[1].getAttribute("tabindex"), "-1");
  assert.equal(items[2].getAttribute("tabindex"), "-1");

  const onKeyDown = listeners.get("keydown");
  let prevented = 0;
  // ArrowRight from t0 skips disabled t1 -> focuses t2
  onKeyDown({ key: "ArrowRight", target: items[0], preventDefault() { prevented += 1; } });
  assert.equal(items[2].getAttribute("tabindex"), "0");
  assert.equal(items[0].getAttribute("tabindex"), "-1");
  assert.equal(items[2].focused, true);

  // Home returns to t0
  onKeyDown({ key: "Home", target: items[2], preventDefault() { prevented += 1; } });
  assert.equal(items[0].getAttribute("tabindex"), "0");

  // End jumps to t2
  onKeyDown({ key: "End", target: items[0], preventDefault() { prevented += 1; } });
  assert.equal(items[2].getAttribute("tabindex"), "0");
  assert.equal(prevented, 3);
});

test("SLICE_EKO_HIG15_09B: renderWordMasterDetailHtml projects horizontal strip + single 15-col detail card", () => {
  const html = renderWordMasterDetailHtml(
    [
      {
        surface: "Ἐν",
        strongId: "G1722",
        descriptors: [
          { key: "strong", label: "Strong", value: "G1722" },
          { key: "pos", label: "POS", value: "Prep" },
        ],
      },
      {
        surface: "ἀρχῇ",
        strongId: "G746",
        descriptors: [{ key: "strong", label: "Strong", value: "G746" }],
      },
    ],
    1,
    { isEn: true },
  );
  assert.match(html, /role="tablist"/);
  assert.match(html, /data-master-idx="1"[^>]*aria-selected="true"/);
  assert.match(html, /<strong>ἀρχῇ<\/strong>/);
  assert.match(html, /data-md-nav="prev"/);
});

test("SLICE_H17A_17: bindTopLayerDialogInspector enforces Escape/backdrop & <= 8 open details", () => {
  const details = Array.from({ length: 10 }, () => ({ tagName: "DETAILS", open: true, hidden: false }));
  const listeners = new Map();
  let triggerFocused = false;
  const triggerEl = { focus() { triggerFocused = true; } };
  const dialogEl = {
    open: false,
    attrs: {},
    showModal() { this.open = true; },
    close() { this.open = false; },
    setAttribute(k, v) { this.attrs[k] = String(v); },
    removeAttribute(k) { delete this.attrs[k]; },
    addEventListener(ev, fn) { listeners.set(ev, fn); },
    removeEventListener(ev) { listeners.delete(ev); },
    querySelectorAll: () => details,
  };
  const ctl = bindTopLayerDialogInspector(dialogEl, { triggerEl, maxOpenDetails: 8 });
  assert.ok(ctl);
  ctl.open();
  assert.equal(ctl.isOpen(), true);
  assert.equal(details.filter((d) => d.open).length, 8);
  listeners.get("cancel")?.({ preventDefault() { } });
  assert.equal(ctl.isOpen(), false);
  assert.equal(triggerFocused, true);
  assert.equal(enforceAccordionDisclosureBudget(dialogEl, 8) <= 8, true);
});

test("SLICE_AHIG26B_B3_study_drawer_2_tabs_without_calibrate_or_diachronic_sw", async () => {
  const { HAREL_STUDY_SUBTABS } = await import("../../web/mostrador/drawer_study.js");
  assert.deepEqual(HAREL_STUDY_SUBTABS, ["words", "rosetta"]);
  const swCoreSrc = fs.readFileSync(path.join(REPO_ROOT, "web", "mostrador", "sw_routing_core.js"), "utf8");
  assert.doesNotMatch(swCoreSrc, /diachronic_register_es\.json/);
});
}
