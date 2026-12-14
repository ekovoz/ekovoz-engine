import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { createDataLayer, projectNsmRealiaLexicon3NF } from "../../web/mostrador/data_layer.js";
import {
  classifyMaculaArgumentRole,
  hydrateCulturalGlossesLexicon,
  hydratePhilologyRosettaIndex,
  renderDiglossicParallelBridge,
  renderLeipzig4LineGmisHtml,
  renderStudy14ColDrawerHtml,
  renderStudyStrataCards,
  resolveBicanonicalDivergence,
  resolveConsonantalRootFamily,
  resolveKetivQereResiduals,
  resolveLxxMtCognateBridge,
  resolveParatextEngOrgMapping,
  resolveRegionalBridgeLanguage21,
  sanitizePublicAttribution,
} from "../../web/mostrador/estudio.js";
import { projectCrossWorkCoordinate } from "../../web/mostrador/cross_work_bridge.js";
import { resolveEchoCascade4Level } from "../../web/mostrador/evangelios_v2_core.js";
import {
  hydratePericopesAndGlosses,
  resolveFelicesDichaCoordinate,
  resolveFelicesPlate,
  resolveMasoreticPericopeBreaks,
} from "../../web/mostrador/evangelios.js";
import { runModuleWithoutProcess } from "../no_process_runner.mjs";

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
  const { hydrateStudyDrawerPanel, mountCardHtmlIntoHost } = await import("../../web/mostrador/drawer_study.js");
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
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_study.js");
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
  assert.ok(estudioLines < 850, `estudio.js must be < 850 LOC, got ${estudioLines}`);
  assert.ok(rosettaLines < 850, `estudio_rosetta_and_realia.js must be < 850 LOC, got ${rosettaLines}`);
  assert.doesNotMatch(rosettaSrc, /from\s+["']\.\/estudio\.js["']/, "Acyclic DAG: estudio_rosetta_and_realia.js must not import estudio.js");
  const rosettaMod = await import("../../web/mostrador/estudio_rosetta_and_realia.js");
  assert.equal(rosettaMod.resolveConsonantalRootFamily, resolveConsonantalRootFamily);
  assert.equal(rosettaMod.resolveBicanonicalDivergence, resolveBicanonicalDivergence);
});

test("SLICE_EKO_V2G_06_20_psalm119_176_verses_zero_slice64_two_progressive_strata_and_single_dom_pass", async () => {
  const {
    mapFullChapterGmisRows,
    renderProgressiveTwoStrataDiglossicBridge,
    computeViewportRenderSignature,
  } = await import("../../web/mostrador/diglossic_chapter_renderer.js");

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
  const { compareUbsSixTraditions } = await import("../../web/mostrador/canonical_versification.js");
  const {
    renderOnomasticonExplorerHtml,
    renderUbsSixTraditionsComparatorHtml,
    hydrateOnomasticonAndUbsPanels,
  } = await import("../../web/mostrador/study_onomasticon_and_ubs.js");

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
  const { renderOnomasticonExplorerHtml, hydrateOnomasticonAndUbsPanels } = await import("../../web/mostrador/study_onomasticon_and_ubs.js");
  const { createDataLayer } = await import("../../web/mostrador/data_layer.js");
  const { renderPhilologyRosettaInspectorHtml, formatHumanReadable15ColFields, isClosedClassFunctionTag } = await import("../../web/mostrador/estudio.js");
  const { renderUbsSixTraditionsComparatorHtml } = await import("../../web/mostrador/study_onomasticon_and_ubs.js");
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
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_study.js");
  const accSlot = { innerHTML: "" };
  await hydrateStudyDrawerPanel({ state: { lang: "es", book: "GEN", chapter: 1, verse: 1, uiLocale: "es", surfacePlane: "technical", lastNavResult: { chapter: { verses: { "1": "En el principio" } } } }, dataLayer: { loadMatrixChapter: async () => ({ rows: [] }), loadRosettaIndex: async () => null }, loadStudyModule: async () => import("../../web/mostrador/estudio.js"), targetDoc: {}, getEl: (id) => (id === "proBovedaStudyAccordionSlot" ? accSlot : null) });
  assert.doesNotMatch(accSlot.innerHTML.match(/<summary>([\s\S]*?)<\/summary>/)[1], /chrF|AoA|MDD/);
});

test("SLICE_HIG4_B02: Study drawer projects strictly 1 active stratum panel at a time (ERG-EKOVOZ-007)", async () => {
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_study.js");
  const stratumIds = ["studyTskFormulaicAccordion", "studyOnomasticonAccordion", "studyUbsAccordion", "studyRealiaAccordion"];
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
