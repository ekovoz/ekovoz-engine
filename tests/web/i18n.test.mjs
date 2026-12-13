// Pruebas del motor de i18n de la interfaz (Ronda 20, S07). Usan los catálogos reales de web/i18n/.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import {
  createI18n,
  DEFAULT_LOCALE,
  effectiveScript,
  formatMessage,
  lookupChain,
  negotiate,
  requestedUiLocales,
  verifyDataI18nCatalogBijection,
  formatLocalizedNumeralWeb,
} from "../../web/mostrador/i18n.js";
import { runWithoutProcess } from "../no_process_runner.mjs";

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
  assert.ok(report.keys.includes("study.subtab.calibrate"));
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
  for (const key of ["share.btn.copyLink", "share.mesh.install", "print.btn.photocopy3gen", "felices.closeBtn"]) {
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
  const cvNs = await import("../../web/mostrador/canonical_versification.js");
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
  const mejRenderersSrc = fs.readFileSync(path.join(here, "mejorar_renderers.js"), "utf8");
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
