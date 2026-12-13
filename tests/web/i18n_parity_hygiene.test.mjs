import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");
const I18N_DIR = path.join(WEB_DIR, "i18n");

const FORBIDDEN_JARGON_RE =
  /CSS Paged Media|Dawid-Skene|ASJP|Dunning|Sneakernet|Merkle|\bWFST\b|\bQuine\b|8 Locks|soberan/i;

const SUBTAB_AND_DOOR_KEYS = [
  "mostrador.door.study",
  "mostrador.door.print",
  "mostrador.door.improve",
  "mostrador.door.share",
  "study.subtab.words",
  "study.subtab.diachronic",
  "study.subtab.calibrate",
  "print.subtab.doses",
  "print.subtab.imposition",
  "print.subtab.stationery",
  "workshop.subtab.patch",
  "workshop.subtab.ladder",
  "workshop.subtab.audit",
  "share.subtab.mesh",
  "share.subtab.card",
  "share.subtab.graphics",
];

function stripIconPrefix(label = "") {
  return String(label || "")
    .replace(/^[\p{Extended_Pictographic}\uFE0F\u200D]+\s*/u, "")
    .trim();
}

function extractSimplePlaceholders(msg = "") {
  const hits = String(msg || "").match(/\{[a-zA-Z0-9_]+\}/g) || [];
  return [...new Set(hits)].sort();
}

test("D7-R7 (SLICE-R7A-13): paridad 24/24, higiene de placeholders, cero paréntesis vacíos/jerga y cota IPF en subtabs", () => {
  const files = fs
    .readdirSync(I18N_DIR)
    .filter((f) => f.endsWith(".json") && f !== "index.json" && !f.startsWith("qps"))
    .sort();
  assert.equal(files.length, 24, `Deben existir 24 catálogos i18n, encontrados ${files.length}`);

  const en = JSON.parse(fs.readFileSync(path.join(I18N_DIR, "en.json"), "utf8")).messages;
  const es = JSON.parse(fs.readFileSync(path.join(I18N_DIR, "es.json"), "utf8")).messages;
  const canonicalKeys = Object.keys(es).sort();
  assert.deepEqual(Object.keys(en).sort(), canonicalKeys, "en.json y es.json deben compartir el 100% de claves");

  for (const file of files) {
    const messages = JSON.parse(fs.readFileSync(path.join(I18N_DIR, file), "utf8")).messages;
    assert.deepEqual(Object.keys(messages).sort(), canonicalKeys, `${file}: paridad exacta de claves`);

    for (const [k, val] of Object.entries(messages)) {
      const str = String(val ?? "");
      assert.ok(str.trim().length > 0, `${file} [${k}] no debe quedar vacío`);
      assert.doesNotMatch(str, /\(\s*\)/, `${file} [${k}] no debe tener paréntesis vacíos: ${str}`);
      assert.doesNotMatch(str, FORBIDDEN_JARGON_RE, `${file} [${k}] filtra jerga prohibida: ${str}`);

      const expectedPh = extractSimplePlaceholders(en[k]);
      const actualPh = extractSimplePlaceholders(str);
      assert.deepEqual(actualPh, expectedPh, `${file} [${k}] placeholders alterados`);
    }

    for (const navKey of SUBTAB_AND_DOOR_KEYS) {
      const cleanLabel = stripIconPrefix(messages[navKey]);
      const charCount = Array.from(cleanLabel).length;
      assert.ok(
        charCount <= 22,
        `${file} [${navKey}]="${cleanLabel}" (${charCount} chars) excede presupuesto IPF de 22 caracteres`,
      );
    }
  }
});

test("SLICE-R7A-06 (D4-R7): estudio.js localiza Word/Palabra #, NSM sentence case y oculta Meta inglesa en ui=es", async () => {
  const { renderStudy14ColDrawerHtml } = await import("../../web/mostrador/estudio.js");
  const r7SampleShard = {
    book: "1JN",
    chapter: 3,
    rows: [
      {
        verse: 2,
        c01_ordinal_31102: 30001,
        c02_ref: "1JN.3.2",
        c03_source_corpus: "SRGNT",
        c04_word_pos: 1,
        c05_orig_text: "οἴδαμεν",
        c06_translit: "oidamen",
        c07_strong_id: "G1492",
        c08_morph_code: "V-RAI-1P",
        c09_macula_role: "∅",
        c10_clause_id: "C1",
        c11_semantic_domain: "∅",
        c12_gloss_es: "sabemos",
        c13_nsm_65: "SABER MUCHO",
        c14_target_gloss: "We know",
      },
    ],
  };
  const r7EsHtml = renderStudy14ColDrawerHtml(r7SampleShard, { uiLocale: "es", lang: "es" });
  assert.match(r7EsHtml, /1JN\.3\.2 · Palabra #1/);
  assert.match(r7EsHtml, /Sentido básico: Saber mucho/);
  assert.doesNotMatch(r7EsHtml, /Sentido básico: SABER MUCHO/);
  assert.match(r7EsHtml, /data-col="c14_target_gloss" class="leipzig-target-gloss" hidden/);

  const r7EnHtml = renderStudy14ColDrawerHtml(r7SampleShard, { uiLocale: "en", lang: "en" });
  assert.match(r7EnHtml, /1JN\.3\.2 · Word #1/);
  assert.match(r7EnHtml, /Target: We know/);
});

test("SLICE_R8B_02_03_strata_nsm65_sentence_case_and_18_catalog_guided_reading_parity", async () => {
  const { renderStudyStrataCards } = await import("../../web/mostrador/estudio.js");
  const strataRes = renderStudyStrataCards(
    {
      book: "GEN",
      chapter: 1,
      rows: [
        {
          verse: 1,
          c01_ordinal_31102: 1,
          c02_ref: "GEN.1.1",
          c04_word_pos: 1,
          c05_orig_text: "בְּרֵאשִׁית",
          c06_translit: "bereshit",
          c07_strong_id: "H7225",
          c12_gloss_es: "principio",
          c13_nsm_65: "PRIM: SABER MUCHO",
        },
      ],
    },
    { uiLocale: "es", book: "GEN", chapter: 1, verse: 1 },
  );
  assert.match(strataRes.nsmHtml, /Saber mucho/);
  assert.doesNotMatch(strataRes.nsmHtml, /SABER MUCHO/);

  const enMessages = JSON.parse(fs.readFileSync(path.join(I18N_DIR, "en.json"), "utf8")).messages;
  const files = fs
    .readdirSync(I18N_DIR)
    .filter((f) => f.endsWith(".json") && f !== "index.json" && !f.startsWith("qps"));
  for (const file of files) {
    const msgs = JSON.parse(fs.readFileSync(path.join(I18N_DIR, file), "utf8")).messages;
    assert.ok(msgs["mostrador.offline.save_cta"].includes("HTML"), `${file}: missing honest HTML copy label`);
    assert.doesNotMatch(msgs["mostrador.step2.title"], /Passage Preview|Vista previa/i, `${file}: stale step2 title`);
    assert.doesNotMatch(msgs["mostrador.step2.placeholder"], /shepherd/i, `${file}: stale placeholder`);
    if (file !== "en.json") {
      for (const noCopyKey of [
        "mostrador.step2.title",
        "mostrador.step2.placeholder",
        "corpus.search.placeholder",
        "study.acc.ubs",
        "study.acc.onomasticon",
        "study.acc.realia",
        "study.acc.tskFormulaic",
        "study.acc.orthography",
      ]) {
        assert.notEqual(msgs[noCopyKey], enMessages[noCopyKey], `${file} [${noCopyKey}] copied untranslated English`);
      }
    }
  }
});

test("SLICE_R10_02: es.json has zero unintended EN copies and #quickLangFilterInput carries data-i18n-attr", async () => {
  const es = JSON.parse(fs.readFileSync(path.join(I18N_DIR, "es.json"), "utf8")).messages;
  const en = JSON.parse(fs.readFileSync(path.join(I18N_DIR, "en.json"), "utf8")).messages;
  const allowedShared = new Set(["Braille", "Braille B70", "B70 Braille", "♿ Braille B70", "♿ Braille B70 (.brf)", "MX / US / CA", "📜 Sepia", "1..N A4", "4N A4", "{n} PDF"]);
  for (const [k, v] of Object.entries(es)) {
    if (allowedShared.has(String(v))) continue;
    if (String(v).length > 6 && k in en) {
      assert.notEqual(v, en[k], `es.json [${k}] matches en.json verbatim: ${v}`);
    }
  }
  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.match(indexHtml, /id="quickLangFilterInput"[\s\S]*?data-i18n-attr="placeholder:corpus\.search\.placeholder"/);
  assert.doesNotMatch(es["improve.subtitle"] || "", /0 Bytes Audio|CC0/i);
  assert.doesNotMatch(en["improve.subtitle"] || "", /0 Bytes Audio|CC0/i);
  const { humanizeTechnicalCode, humanizeUiCopy, isExpertVocabularyEnabled } = await import("../../web/mostrador/human_labels.js");
  assert.equal(humanizeTechnicalCode("SUBCLADES", "es"), "Subfamilias lingüísticas");
  assert.equal(humanizeTechnicalCode("TRILITERAL-SEMITIC", "en"), "Semitic consonantal root");
  assert.equal(humanizeTechnicalCode("RUNG1SWADESHANDNSM65", "es"), "Nivel 1 · Vocabulario básico");
  assert.equal(humanizeTechnicalCode("BRIDGE: AUTO", "es"), "Puente: Automático");
  assert.equal(isExpertVocabularyEnabled("?work=biblia"), false);
  assert.equal(isExpertVocabularyEnabled("?work=biblia&expert=1"), true);
  assert.doesNotMatch(humanizeUiCopy("Estrato 1 · Primitivos Semánticos Universales NSM-65", "es"), /\bNSM-65\b/);
  assert.doesNotMatch(humanizeUiCopy("Receptor Óptico (QrStreamSession) · CELF-250 · Berna 15.3 · Macro-Tanda MT-01", "es"), /QrStreamSession|CELF-250|Berna 15\.3|Macro-Tanda/);
  assert.doesNotMatch(humanizeUiCopy("8/8 PASS · Taller comunitario OT · Sistemático 1/16 · Paridad 0 · Bridge (es)", "es"), /\bPASS\b|Taller comunitario OT|Sistemático 1\/16|Bridge \(es\)/);
  assert.equal(humanizeUiCopy("150 WPM", "es"), "150 ppm");

  const { SINGLE_OWNER_CAPABILITY_CONTRACTS, auditSingleOwnerContract } = await import("../../web/mostrador/dom_projection_contracts.js");
  assert.ok(SINGLE_OWNER_CAPABILITY_CONTRACTS.share_portability_research.requiredArtifacts.includes("llms-full.txt"));
  assert.equal(auditSingleOwnerContract('<div id="btnOpenPrintEditionsSheet"></div>').ok, true);
  assert.equal(auditSingleOwnerContract('<div id="printFirstStageRibbon"></div>').ok, false);

  const { formatActiveCorpusBadgeText } = await import("../../web/mostrador/bridge_and_chapter.js");
  assert.equal(formatActiveCorpusBadgeText("bn-BD", 38, "es", { activeWork: "felices" }), "বাংলা (BD) · 18 idiomas");
  assert.equal(formatActiveCorpusBadgeText("bn-BD", 38, "en", { activeWork: "felices" }), "বাংলা (BD) · 18 languages");
  assert.equal(formatActiveCorpusBadgeText("es", 262, "es", { activeWork: "evangelios" }), "Español · 253 idiomas");
  assert.equal(formatActiveCorpusBadgeText("es", 262, "en", { activeWork: "evangelios" }), "Español · 253 languages");
  assert.equal(formatActiveCorpusBadgeText("es", 38, "es", { activeWork: "biblia", register: "clasica" }), "Español (1909) · 38 Biblias");
  assert.equal(formatActiveCorpusBadgeText("es", 38, "es", { activeWork: "biblia", register: "bilingue" }), "Español · Bilingüe · 38 Biblias");
});

test("SLICE_EV2I_07_evangelios_v2_24_locales_new_keys_present", () => {
  const required = [
    "evangelios.noWorker",
    "evangelios.wasmError",
    "evangelios.pdfCount",
    "evangelios.versesAbbr",
    "evangelios.markDoneBtn",
    "evangelios.markedDoneBtn",
    "evangelios.shareBtn",
    "evangelios.copiedLink",
    "evangelios.retellFallback",
  ];
  const files = fs
    .readdirSync(I18N_DIR)
    .filter((f) => f.endsWith(".json") && f !== "index.json" && !f.startsWith("qps"))
    .sort();
  assert.equal(files.length, 24);
  for (const file of files) {
    const msgs = JSON.parse(fs.readFileSync(path.join(I18N_DIR, file), "utf8")).messages;
    for (const k of required) {
      assert.ok(String(msgs[k] || "").trim().length > 0, `${file} missing ${k}`);
    }
  }
});

test("SLICE_MA_B06_B07_B08_B09: .uls-badge vs .uls-chip, human L1 es/en keys, clean /datos/ and /pdf/", () => {
  const esMsgs = JSON.parse(fs.readFileSync(path.join(I18N_DIR, "es.json"), "utf8")).messages;
  const enMsgs = JSON.parse(fs.readFileSync(path.join(I18N_DIR, "en.json"), "utf8")).messages;
  assert.doesNotMatch(esMsgs["study.acc.tskFormulaic"], /\bTSK\b/);
  assert.doesNotMatch(enMsgs["study.acc.tskFormulaic"], /\bTSK\b/);
  assert.doesNotMatch(esMsgs["about.guides.open_datos"], /llms\.txt/i);
  assert.doesNotMatch(enMsgs["about.guides.open_datos"], /llms\.txt/i);

  const tokensCss = fs.readFileSync(path.join(WEB_DIR, "../styles/tokens_and_base.src.css"), "utf8");
  const drawersCss = fs.readFileSync(path.join(WEB_DIR, "../styles/drawers_and_studio.src.css"), "utf8");
  assert.match(tokensCss, /--badge-radius:\s*6px;/);
  assert.match(drawersCss, /\.uls-badge\s*\{[\s\S]*pointer-events:\s*none;/);
  assert.match(drawersCss, /\.md-master-chip\s*\{[\s\S]*max-height:\s*3\.15rem;[\s\S]*overflow:\s*hidden;/);

  const datosHtml = fs.readFileSync(path.join(WEB_DIR, "datos/index.html"), "utf8");
  const datosJsSrc = fs.readFileSync(path.join(WEB_DIR, "datos/datos.js"), "utf8");
  const censusFnBody = datosJsSrc.slice(datosJsSrc.indexOf("export function renderCensusCard"), datosJsSrc.indexOf("function renderCc0Links"));
  assert.match(datosHtml, /id="datosValidatorDetails"/);
  assert.doesNotMatch(censusFnBody, /workshop-info-badge/);
  assert.match(censusFnBody, /id="datosCensusBreakdownDetails"/);

  const pdfHubHtml = fs.readFileSync(path.join(WEB_DIR, "pdf/index.html"), "utf8");
  assert.match(pdfHubHtml, /id="pdfQuickModesDetails"/);

  for (const rtlLang of ["ar", "fa", "ur", "he"]) {
    const rtlHtml = fs.readFileSync(path.join(WEB_DIR, "pdf", rtlLang, "index.html"), "utf8");
    assert.doesNotMatch(rtlHtml, /[\u202A-\u202E\u2066-\u2069]/, `pdf/${rtlLang}/ must not use raw BiDi override chars`);
    const openBdi = (rtlHtml.match(/<bdi\b/g) || []).length;
    const closeBdi = (rtlHtml.match(/<\/bdi>/g) || []).length;
    assert.equal(openBdi, closeBdi, `pdf/${rtlLang}/ unbalanced <bdi> isolates`);
  }
});
