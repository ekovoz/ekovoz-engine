import test from "node:test";
import assert from "node:assert/strict";
import {
  modernizeVerseDiachronic,
  countSpanishSyllables,
  computeAnalyticalRegisterMetrics,
  renderUnifiedDiachronicContextHtml,
} from "../../web/mostrador/diachronic_register.js";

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
  const { hydrateDiachronicRegister, lookupPericopeConstructiveReceipt } = await import(
    "../../web/mostrador/diachronic_register.js"
  );
  const res = modernizeVerseDiachronic(
    "Y FUÉ la vida de Sara; HE aquí que hase apartado de con Abraham como yo fuí para oir en aquesta tierra."
  );
  assert.ok(res.text.startsWith("Y fue la vida de Sara"), `got: ${res.text}`);
  assert.ok(res.text.includes("Miren que se ha apartado del lado de Abraham"), `got: ${res.text}`);
  assert.ok(res.text.includes("como yo fui para oír en esta tierra"), `got: ${res.text}`);

  hydrateDiachronicRegister({
    ledger_blake3_root: "9f8e7d6c5b4a3210",
    pericope_receipts_compact: [["GEN.32.1-GEN.32.20", "ES-01-GEN-048", 684, "a1b2c3d4e5f6"]],
  });
  const receipt = lookupPericopeConstructiveReceipt("GEN", 32, 9);
  assert.ok(receipt);
  assert.equal(receipt.batchId, "ES-01-GEN-048");
  assert.equal(receipt.mattr50, 0.684);
  assert.equal(receipt.outputSha256Hex12, "a1b2c3d4e5f6");
  assert.equal(receipt.ledgerBlake3Root, "9f8e7d6c5b4a3210");
});

test("SLICE_EKO_V2E_10_drawer_share_uses_mejorar_barrel_and_projects_pericope_constructive_receipt", async () => {
  const fs = await import("node:fs");
  const path = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const baseDir = path.dirname(fileURLToPath(import.meta.url));
  const drawerSharePath = path.resolve(baseDir, "../../web/mostrador/drawer_share.js");
  const provenancePath = path.resolve(baseDir, "../../web/mostrador/provenance_and_support_panel.js");
  const drawerShareSrc = fs.readFileSync(drawerSharePath, "utf8");
  const provenanceSrc = fs.readFileSync(provenancePath, "utf8");
  assert.equal(
    drawerShareSrc.includes("./mejorar_locks_pda.js") || provenanceSrc.includes("./mejorar_locks_pda.js"),
    false,
    "DEBRIS-V2E-06: drawer_share.js and provenance_and_support_panel.js must import from barrel ./mejorar.js instead of bypassing to ./mejorar_locks_pda.js",
  );
  assert.equal(provenanceSrc.includes('from "./mejorar.js"'), true);

  const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_share.js");
  const els = new Map();
  const getEl = (id) => {
    if (!els.has(id)) {
      els.set(id, { id, innerHTML: "", textContent: "", style: {}, setAttribute() {}, addEventListener() {} });
    }
    return els.get(id);
  };
  const mockDoc = { getElementById: getEl, querySelectorAll: () => [] };
  const auditPanel = getEl("editorialAuditStatusPanel");
  const diachronicJson = JSON.parse(
    fs.readFileSync(path.resolve(baseDir, "../../web/data/diachronic_register_es.json"), "utf8"),
  );
  hydrateShareAndAuditDrawerPanel({
    state: {
      uiLocale: "es",
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      diachronicAuditPayload: diachronicJson,
    },
    dataLayer: {
      getHydratedDiachronicAudit: () => diachronicJson,
    },
    targetDoc: mockDoc,
    getEl,
  });
  assert.match(auditPanel.innerHTML, /data-pericope-constructive-receipt="true"/);
  assert.match(auditPanel.innerHTML, /MATTR=/);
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

test("SLICE_EKO_HIG3_07: thermometer and open WFST accordion precede Rosetta explorer above the fold", async () => {
  const fs = await import("node:fs");
  const indexPath = new URL("../../web/index.html", import.meta.url);
  const html = fs.readFileSync(indexPath, "utf8");
  const thermoIdx = html.indexOf('id="bibleAnalyticalThermometerPanel"');
  const wfstIdx = html.indexOf('id="studyOrthographyAccordion"');
  const rosettaIdx = html.indexOf('id="philologyRosettaStaticHost"');
  assert.ok(thermoIdx > 0 && wfstIdx > thermoIdx && rosettaIdx > wfstIdx);
  assert.doesNotMatch(html, /id="studyOrthographyAccordion"[^>]*\bopen\b/);
});



