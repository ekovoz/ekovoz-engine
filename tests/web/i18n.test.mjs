import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:path";
import * as _imp3 from "node:test";
import * as _imp4 from "node:url";
import * as _imp5 from "../../web/mostrador/i18n.js";
import * as _imp6 from "../no_process_runner.mjs";
import * as _imp7 from "node:zlib";

// === [i18n.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { createI18n, DEFAULT_LOCALE, effectiveScript, formatMessage, lookupChain, negotiate, requestedUiLocales, verifyDataI18nCatalogBijection, formatLocalizedNumeralWeb } = _imp5;
const { runWithoutProcess } = _imp6;

// Pruebas del motor de i18n de la interfaz (Ronda 20, S07). Usan los catálogos reales de web/i18n/.

const here = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const i18nDir = path.resolve(here, "..", "i18n");
const available = fs
  .readdirSync(i18nDir)
  .filter((f) => f.endsWith(".json") && f !== "index.json" && !f.startsWith("qps"))
  .map((f) => f.replace(/\.json$/, ""));
const loadCatalog = async (code) => {
  const file = path.join(i18nDir, `${code}.json`);
  return fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, "utf8")) : null;
};

test("negotiate_es_mx_to_es", () => {
  assert.equal(negotiate(["es-MX", "en"], available), "es");
  assert.deepEqual(lookupChain("es-MX"), ["es-MX", "es-419", "es"]);
});

test("negotiate_zh_tw_never_gets_hans", () => {
  assert.equal(effectiveScript("zh-TW"), "Hant");
  assert.equal(negotiate(["zh-TW"], available), DEFAULT_LOCALE);
  assert.equal(negotiate(["zh-Hant-HK", "fr"], available), "fr");
  assert.equal(negotiate(["zh-CN"], available), "zh-Hans");
  assert.equal(negotiate(["zh"], available), "zh-Hans");
});

test("negotiate_bn_bd_keeps_region", () => {
  assert.equal(negotiate(["bn-BD"], available), "bn-BD");
  assert.equal(negotiate(["bn-IN"], available), "bn-IN");
  assert.equal(negotiate(["bn"], available), "bn");
});

test("negotiate_unknown_falls_to_en", () => {
  assert.equal(negotiate(["stp-MX", "qu"], available), "en");
  assert.equal(negotiate([], available), "en");
});

test("plural_categories_ar_has_six", () => {
  assert.equal(new Intl.PluralRules("ar").resolvedOptions().pluralCategories.length, 6);
  const msg = "{n, plural, zero {cero} one {uno} two {dos} few {pocos} many {muchos} other {otros}}";
  assert.equal(formatMessage(msg, { n: 0 }, "ar"), "cero");
  assert.equal(formatMessage(msg, { n: 2 }, "ar"), "dos");
  assert.equal(formatMessage(msg, { n: 3 }, "ar"), "pocos");
  assert.equal(formatMessage(msg, { n: 11 }, "ar"), "muchos");
  assert.equal(formatMessage("{n, plural, one {# hoja} other {# hojas}}", { n: 3 }, "es"), "3 hojas");
  assert.equal(formatMessage("{n, plural, =1 {una hoja} other {# hojas}}", { n: 1 }, "es"), "una hoja");
});

test("missing_key_walks_parent_chain_to_en", async () => {
  const i18n = createI18n({ loadCatalog, available });
  await i18n.setLocale(["bn-BD"]);
  assert.deepEqual(i18n.chain.slice(-1), ["en"]);
  assert.ok(i18n.chain.includes("bn"), `cadena: ${i18n.chain.join(" > ")}`);
  const en = await loadCatalog("en");
  const onlyInEn = Object.keys(en.messages).find((k) => k.startsWith("mostrador."));
  assert.ok(onlyInEn, "en.json debe traer claves mostrador.*");
  const bnBd = await loadCatalog("bn-BD");
  if (!(onlyInEn in bnBd.messages)) {
    assert.equal(i18n.t(onlyInEn), formatMessage(en.messages[onlyInEn], {}, "en"));
  }
  assert.equal(i18n.t("clave.que.no.existe"), "clave.que.no.existe");
  assert.ok(i18n.missingKeys.includes("clave.que.no.existe"));
});

test("messages_never_inject_html", async () => {
  const i18n = createI18n({ loadCatalog, available });
  await i18n.setLocale(["es"]);
  const nodes = [];
  const makeEl = (attrs) => ({
    attrs: { ...attrs },
    textContent: "",
    getAttribute(name) {
      return this.attrs[name] ?? null;
    },
    setAttribute(name, value) {
      this.attrs[name] = value;
    },
  });
  const title = makeEl({ "data-i18n": "mostrador.title" });
  const btn = makeEl({ "data-i18n-attr": "aria-label:dose.one.title" });
  nodes.push(title, btn);
  const htmlEl = makeEl({});
  const root = {
    ownerDocument: { documentElement: htmlEl },
    querySelectorAll(sel) {
      return sel === "[data-i18n]" ? [title] : [btn];
    },
  };
  i18n.applyToDom(root);
  assert.ok(title.textContent.length > 0 && title.textContent !== "mostrador.title");
  assert.ok(!("innerHTML" in title), "solo textContent");
  assert.equal(htmlEl.attrs.lang, "es");
  assert.equal(htmlEl.attrs.dir, "ltr");
  for (const code of available) {
    const catalog = await loadCatalog(code);
    for (const [key, value] of Object.entries(catalog.messages)) {
      assert.ok(!/<\s*\/?\s*[a-z][^>]*>/i.test(value), `${code}.${key} contiene HTML`);
    }
  }
});

test("requested_ui_locales_order_url_saved_navigator", () => {
  assert.deepEqual(
    requestedUiLocales({ search: "?ui=ar&lang=stp", savedPreference: "es", navigatorLanguages: ["fr-FR"] }),
    ["ar", "es", "fr-FR"]
  );
  assert.deepEqual(requestedUiLocales({ search: "", navigatorLanguages: ["ja"] }), ["ja"]);
});

test("runs_with_process_undefined", () => {
  const out = runWithoutProcess(
    path.join(here, "i18n.js"),
    `(m) => ({ n: m.negotiate(["es-MX"], ["en", "es"]), f: m.formatMessage("{n, plural, one {# hoja} other {# hojas}}", { n: 2 }, "es") })`
  );
  assert.equal(out.processType, "undefined");
  assert.deepEqual(out.result, { n: "es", f: "2 hojas" });
});

test("D1_R44_data_i18n_bijection_index_html_vs_18_catalogs", async () => {
  const html = fs.readFileSync(path.resolve(here, "..", "index.html"), "utf8");
  const catalogs = {};
  for (const code of available) catalogs[code] = await loadCatalog(code);
  const report = verifyDataI18nCatalogBijection(html, catalogs);
  assert.ok(report.keys.length >= 100, `se esperaban >= 100 claves data-i18n, hay ${report.keys.length}`);
  assert.ok(report.keys.includes("share.btn.copyLink"));
  assert.ok(report.keys.includes("study.subtab.words"));
  assert.ok(!report.keys.includes("study.subtab.calibrate"));
  assert.deepEqual(report.missingByLocale, {}, `claves data-i18n huérfanas: ${JSON.stringify(report.missingByLocale)}`);
  assert.equal(report.ok, true);
});

test("D1_R44_data_i18n_bijection_detects_orphan_keys_and_es_ui_has_no_english_buttons", async () => {
  const report = verifyDataI18nCatalogBijection('<b data-i18n="a.ok">x</b><i data-i18n="a.missing">y</i>', {
    es: { messages: { "a.ok": "Bien" } },
    en: { messages: { "a.ok": "Ok", "a.missing": "Missing" } },
  });
  assert.deepEqual(report.missingByLocale, { es: ["a.missing"] });
  assert.equal(report.ok, false);
  const es = await loadCatalog("es");
  const en = await loadCatalog("en");
  for (const key of ["share.btn.copyLink", "share.mesh.install", "picker.ontology.ui", "felices.closeBtn"]) {
    assert.notEqual(es.messages[key], en.messages[key], `es.${key} no debe quedar en inglés`);
  }
  const i18n = createI18n({ locale: "es", catalogs: { es, en } });
  const t = typeof i18n.t === "function" ? i18n.t("share.btn.copyLink") : es.messages["share.btn.copyLink"];
  assert.equal(t, "Copiar enlace directo a este pasaje");
});

test("R45_SLICE_183_internal_versification_and_bcp47_helpers_demoted", async () => {
  const i18nNs = await import("../../web/mostrador/i18n.js");
  assert.equal(i18nNs.parseTag, undefined, "DEB-R45-09: parseTag must be module-private");
  assert.equal(i18nNs.canonicalTag, undefined, "DEB-R45-09: canonicalTag must be module-private");
  const cvNs = await import("../../web/mostrador/bridge_and_chapter.js");
  assert.equal(cvNs.CANONICAL_VERSE_COUNTS, undefined, "DEB-R45-09: CANONICAL_VERSE_COUNTS must be module-private");
  assert.equal(cvNs.canonicalOrdinalOf("REV", 22, 21), 31102);
});

test("SLICE_R2_A14_all_buttons_tagged_with_i18n_or_autonym_and_zero_jargon_in_index_html", () => {
  const html = fs.readFileSync(path.resolve(here, "..", "..", "web", "index.html"), "utf8");
  const fullBtns = [...html.matchAll(/<button\b[\s\S]*?<\/button>/g)];
  const untagged = fullBtns.filter((m) => !m[0].includes("data-i18n"));
  assert.equal(
    untagged.length,
    0,
    `Every <button> in web/index.html must carry data-i18n or data-i18n-autonym="true"; untagged: ${untagged.map((m) => m[0].slice(0, 60)).join(" | ")}`,
  );
  assert.doesNotMatch(html, /Dispensador\s+B[íi]blico\s+Pol[íi]glota/i);
  const visibleHtml = html.replace(/<!--[\s\S]*?-->/g, "").replace(/<script[\s\S]*?<\/script>/g, "");
  const textOnly = visibleHtml.replace(/<[^>]+>/g, " ");
  assert.doesNotMatch(textOnly, /\bSoberan[oa]s?\b/i);
});

test("SLICE_R3_11_18_catalogs_surface_mode_keys_and_no_hardcoded_english_toggle", async () => {
  const requiredKeys = [
    "felices.plateIndex",
    "felices.linkCopied",
    "study.scope.verse",
    "study.scope.chapter",
    "study.scope.gmis",
    "improve.vote_approve",
    "improve.vote_reject",
    "share.mesh.install",
    "share.mesh.preload",
    "share.mesh.savedList",
    "share.mesh.exportFile",
  ];
  assert.equal(available.length, 24, "All 24 locale catalogs must be present");
  for (const code of available) {
    const cat = await loadCatalog(code);
    for (const k of requiredKeys) {
      assert.ok(typeof cat.messages[k] === "string" && cat.messages[k].length > 0, `${code}.json missing ${k}`);
    }
    assert.equal(cat.messages["top.btn.readerMode"], undefined, `${code}.json must not retain dead key top.btn.readerMode`);
    assert.equal(cat.messages["top.btn.studioMode"], undefined, `${code}.json must not retain dead key top.btn.studioMode`);
    assert.equal(cat.messages["share.subtab.card"], undefined, `${code}.json must not retain dead key share.subtab.card`);
  }
  const esCat = await loadCatalog("es");
  assert.doesNotMatch(esCat.messages["print.col.2"], /Horizontal|Landscape/i);

  const stageBindingsSrc = fs.readFileSync(path.join(here, "stage_dom_bindings.js"), "utf8");
  assert.doesNotMatch(stageBindingsSrc, /btnToggleSurfaceMode|top\.btn\.readerMode|top\.btn\.studioMode/);

  const drawerShareSrc = fs.readFileSync(path.join(here, "drawer_share.js"), "utf8");
  const mejRenderersSrc = fs.readFileSync(path.join(here, "mejorar.js"), "utf8");
  const datosJsSrc = fs.readFileSync(path.resolve(here, "..", "datos/datos.js"), "utf8");
  assert.doesNotMatch(drawerShareSrc, /Atestaci[óo]n Criptogr[áa]fica Soberana|Sovereign Cryptographic Attestation/);
  assert.doesNotMatch(mejRenderersSrc + datosJsSrc, /Censo Soberano/);
});

test("SLICE_EKO_HIG3_13: all 24 catalogs include share.auth.unifiedTitle and clean HIG3 copy", async () => {
  for (const code of available) {
    const cat = await loadCatalog(code);
    assert.ok(typeof cat.messages["share.auth.unifiedTitle"] === "string" && cat.messages["share.auth.unifiedTitle"].length > 0, `${code}.json missing share.auth.unifiedTitle`);
  }
  const esCat = await loadCatalog("es");
  assert.match(esCat.messages["print.foliation.saddle"], /lomo 9\.2 mm/);
  assert.equal(esCat.messages["dose.paper.b70"], undefined);
});

test("S_UI77_04_survival_locales_negotiate_and_translate_pastor_funnel", async () => {
  const enCat = await loadCatalog("en");
  for (const code of ["vie", "mya", "npi", "lao", "sw", "hau"]) {
    assert.equal(negotiate([code], available), code, `${code} must negotiate cleanly`);
    const cat = await loadCatalog(code);
    assert.notEqual(cat.messages["mostrador.title"], enCat.messages["mostrador.title"], `${code} mostrador.title must be translated`);
    assert.notEqual(cat.messages["dose.2.cta"], enCat.messages["dose.2.cta"], `${code} dose.2.cta must be translated`);
  }
});

test("S_C77_07_survival_locales_first_screen_purity", async () => {
  const enCat = await loadCatalog("en");
  const criticalKeys = ["mostrador.title", "mostrador.preview_hint", "dose.1.title", "dose.2.title", "dose.3.title", "footer.open_data"];
  for (const code of ["vie", "mya", "npi", "lao", "sw", "hau"]) {
    const cat = await loadCatalog(code);
    for (const k of criticalKeys) {
      assert.notEqual(cat.messages[k], enCat.messages[k], `${code}.${k} must be natively translated`);
      assert.doesNotMatch(cat.messages[k], /\b4N\b/i, `${code}.${k} must not expose raw 4N jargon`);
    }
  }
});

test("SLICE_EV2LB_08_kan_mal_and_persian_assamese_localized_numerals", () => {
  assert.equal(formatLocalizedNumeralWeb(12, "kan"), "೧೨");
  assert.equal(formatLocalizedNumeralWeb(12, "mal"), "൧൨");
  assert.equal(formatLocalizedNumeralWeb(12, "pes"), "۱۲");
  assert.equal(formatLocalizedNumeralWeb(12, "prs"), "۱۲");
  assert.equal(formatLocalizedNumeralWeb(12, "asm"), "১২");
  assert.equal(formatLocalizedNumeralWeb(12, "beng"), "১২");
});

test("negotiate_iso639_1_browser_tags_resolve_iso639_3_catalogs_and_fallback_en", () => {
  assert.equal(negotiate(["vi-VN"], available), "vie");
  assert.equal(negotiate(["my-MM"], available), "mya");
  assert.equal(negotiate(["ne-NP"], available), "npi");
  assert.equal(negotiate(["lo-LA"], available), "lao");
  assert.equal(negotiate(["ha-NG"], available), "hau");
  assert.equal(negotiate(["swh"], available), "sw");
  assert.equal(negotiate(["ha-SD"], available), "en");
  assert.equal(negotiate(["de-DE"], available), "en");
  assert.equal(negotiate(["pl-PL"], available), "en");
});
}

// === [i18n_parity_hygiene.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;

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
    assert.equal(msgs["mostrador.offline.save_cta"], undefined, `${file}: DEB-HIG20-04 purged save_cta`); assert.ok(String(msgs["picker.ontology.ui"] || "").length > 0, `${file}: picker.ontology.ui required`);
    assert.doesNotMatch(msgs["mostrador.step2.title"], /Passage Preview|Vista previa/i, `${file}: stale step2 title`);
    assert.doesNotMatch(msgs["mostrador.step2.placeholder"], /shepherd/i, `${file}: stale placeholder`);
    if (file !== "en.json") {
      for (const noCopyKey of [
        "mostrador.step2.title",
        "mostrador.step2.placeholder",
        "corpus.search.placeholder",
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
  const allowedShared = new Set(["Braille", "Braille B70", "B70 Braille", "♿ Braille B70", "♿ Braille B70 (.brf)", "MX / US / CA", "📜 Sepia", "{n} PDF"]);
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
  const { humanizeTechnicalCode, humanizeUiCopy, isExpertVocabularyEnabled } = await import("../../web/mostrador/i18n.js");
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

  const { SINGLE_OWNER_CAPABILITY_CONTRACTS, auditSingleOwnerContract } = await import("../../web/mostrador/surface_contracts.js");
  assert.ok(SINGLE_OWNER_CAPABILITY_CONTRACTS.share_portability_research.requiredArtifacts.includes("llms-full.txt"));
  assert.equal(auditSingleOwnerContract('<div id="btnOpenPrintEditionsSheet"></div>').ok, true);
  assert.equal(auditSingleOwnerContract('<div id="printFirstStageRibbon"></div>').ok, false);

  const { formatActiveCorpusBadgeText } = await import("../../web/mostrador/bridge_and_chapter.js");
  assert.equal(formatActiveCorpusBadgeText("bn-BD", 38, "es", { activeWork: "felices" }), "বাংলা (BD) · 225+ idiomas");
  assert.equal(formatActiveCorpusBadgeText("bn-BD", 38, "en", { activeWork: "felices" }), "বাংলা (BD) · 225+ languages");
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
}

// === [plain_language_and_svg_icons.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { gzipSync } = _imp7;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE-OPT-B13: bridge_and_chapter.js <= 1400 LOC, <= 32768 B Gzip-9, emits aria-hidden SVG strokes", async () => {
  const iconPath = path.join(REPO_ROOT, "web/mostrador/bridge_and_chapter.js");
  assert.ok(fs.existsSync(iconPath), "Missing web/mostrador/bridge_and_chapter.js");
  const raw = fs.readFileSync(iconPath, "utf8");
  const loc = raw.split(/\r?\n/).length;
  const gz = gzipSync(Buffer.from(raw, "utf8"), { level: 9 }).length;
  assert.ok(loc <= 1400, `bridge_and_chapter.js LOC=${loc} must be <= 1400`);
  assert.ok(gz <= 32768, `bridge_and_chapter.js gzip-9=${gz} B must be <= 32768 B`);

  const { svgIcon } = await import("../../web/mostrador/bridge_and_chapter.js");
  const out = svgIcon("book");
  assert.match(out, /aria-hidden="true"/);
  assert.match(out, /stroke-width="1\.5"/);
  assert.match(svgIcon("check", { filled: true }), /fill="currentColor"/);
});

test("SLICE-OPT-B12 & B14: Non-contradictory vault counter & 24-locale i18n parity without chrome emojis", async () => {
  const { renderVaultStorageManagerHtml } = await import("../../web/mostrador/vault_and_offline_library.js");
  const esVaultHtml = renderVaultStorageManagerHtml({ storedPacks: [], quota: { usageBytes: 0, quotaBytes: 0, usagePct: 0 }, activeLang: "es", uiLocale: "es" });
  const enVaultHtml = renderVaultStorageManagerHtml({ storedPacks: [], quota: { usageBytes: 0, quotaBytes: 0, usagePct: 0 }, activeLang: "en", uiLocale: "en" });
  assert.match(esVaultHtml, /Biblias completas: 0 · Libros en caché: 0 · En catálogo: 38/);
  assert.doesNotMatch(esVaultHtml, /0 de \d+ Biblias listas|En este dispositivo: 0/);
  assert.match(enVaultHtml, /Complete Bibles: 0 · Cached books: 0 · In catalog: 38/);

  const i18nDir = path.join(REPO_ROOT, "web/i18n");
  const files = fs.readdirSync(i18nDir).filter((f) => f.endsWith(".json") && f !== "index.json");
  assert.equal(files.length, 24);
  const esJson = JSON.parse(fs.readFileSync(path.join(i18nDir, "es.json"), "utf8"));
  const refKeys = Object.keys(esJson.messages).sort();
  const emojiLead = /^[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}]\s*/u;
  const cleanKeys = [
    "mostrador.tab.bible",
    "mostrador.tab.felices",
    "mostrador.tab.evangelios",
    "mostrador.door.print",
    "mostrador.door.study",
    "mostrador.door.share",
    "mostrador.door.improve",
    "mostrador.door.offline",
  ];
  for (const file of files) {
    const doc = JSON.parse(fs.readFileSync(path.join(i18nDir, file), "utf8"));
    assert.deepEqual(Object.keys(doc.messages).sort(), refKeys, `${file} key parity mismatch`);
    for (const k of cleanKeys) {
      assert.doesNotMatch(doc.messages[k], emojiLead, `${file}:${k} still has leading emoji`);
    }
    assert.doesNotMatch(doc.messages["improve.level.L1"], /^L[1-5]\s*·|VerbInit/i, `${file}:improve.level.L1 must be human prose`);
    assert.ok(String(doc.messages["support.fallback_notice"] || "").length <= 90, `${file}:support.fallback_notice > 90 chars`);
    assert.ok(String(doc.messages["about.guides.summary"] || "").length <= 90, `${file}:about.guides.summary > 90 chars`);
  }
  assert.doesNotMatch(esJson.messages["dose.1.title"], /Dosis 1/i);
  assert.match(esJson.messages["dose.1.title"], /Opción 1/i);
});

test("SLICE-RC-B12: ISO 24495 L1 jargon blacklist, ORDINAL_DAY/LEADER_NAME, JHN 3:16 scope, Sin conexión x1 & /datos/ zero self-link", async () => {
  const esJson = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/es.json"), "utf8"));
  const enJson = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/en.json"), "utf8"));
  assert.doesNotMatch(esJson.messages["corpus.search.placeholder"], /\bISO\b|autónimo/i);
  assert.doesNotMatch(enJson.messages["corpus.search.placeholder"], /\bISO\b|autonym/i);

  const contourSrc = fs.readFileSync(path.join(REPO_ROOT, "web/datos/typography_lab.js"), "utf8");
  assert.doesNotMatch(contourSrc, /sha256:\$\{/);
  const workPrintSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/print_guide_and_imposition.js"), "utf8");
  assert.doesNotMatch(workPrintSrc, /Opciones de Biblia \(ancla\)/);

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.doesNotMatch(indexHtml, /id="btnShareSubtabOffline"|id="btnJumpToOfflineFromShare"|id="shareHarelSubtabsBar"/);
  assert.match(indexHtml, /id="bibleOfflineLibrarySheet"[^>]*data-sheet="offline"/);

  const vaultSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/vault_and_offline_library.js"), "utf8");
  assert.doesNotMatch(vaultSrc, /Bajar \$\{isMatrix|LRU:/);

  const datosHtml = fs.readFileSync(path.join(REPO_ROOT, "web/datos/index.html"), "utf8");
  const datosJs = fs.readFileSync(path.join(REPO_ROOT, "web/datos/datos.js"), "utf8");
  const authLabSrc = fs.readFileSync(path.join(REPO_ROOT, "web/datos/authenticity_lab.js"), "utf8");
  assert.doesNotMatch(`${datosHtml}\n${datosJs}\n${authLabSrc}`, /href=["']datos\//);

  const { formatFormulaicTemplateCopy } = await import("../../web/mostrador/i18n.js");
  const tplOut = formatFormulaicTemplateCopy(
    { category: "theophany", parameterized_skeleton: "En el {ORDINAL_DAY} habló a {LEADER_NAME}" },
    "es",
  );
  assert.doesNotMatch(tplOut.skeletonText, /ordinal day|leader name|\{ORDINAL_DAY\}|\{LEADER_NAME\}/i);

  const { renderFormulaicParallelsCardHtml } = await import("../../web/mostrador/drawer_study.js");
  const fj = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/formulaic_index.json"), "utf8"));
  const jhnHtml = renderFormulaicParallelsCardHtml({ book: "JHN", chapter: 3, verse: 16, formulaicIndex: fj, uiLocale: "es" });
  assert.doesNotMatch(jhnHtml, /data-formulaic-ref="(?:ISA|MIC|HOS)\./);

  const indexClean = indexHtml.replace(/<script[\s\S]*?<\/script>/gi, "");
  assert.doesNotMatch(indexClean, /[\u{1F300}-\u{1FAFF}]/u, "web/index.html interactive chrome must contain 0 OS emojis (use .ek-ico SVG + text)");
  assert.doesNotMatch(datosHtml, /[\u{1F300}-\u{1FAFF}]/u, "web/datos/index.html chrome must contain 0 OS emojis");
  assert.match(datosHtml, /class="ek-ico"/);
  const cssRaw = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"));
  assert.ok(gzipSync(cssRaw, { level: 9 }).length <= 12288, "mostrador.css gzip-9 must be <= 12288 B");
});
}
