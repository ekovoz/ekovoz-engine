import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  LANGUAGE_PACKS,
  getActivePlateIndex,
  getPlateUrl,
  nextSlide,
  parseInitialRouteAndLocale,
  prevSlide,
  resolveDistLangSlug,
  resolveFelicesPlateVerse,
  resolveFelicesStrings,
  resolvePlateForBibleCoordinate,
  serializeMostradorRouteQuery,
  setActivePlateIndex,
  setSlide,
  syncI18nUiFromState,
} from "../../web/i18n_ui.js";

const __dirname = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");
const WEB_DIR = __dirname;
const I18N_DIR = path.join(WEB_DIR, "i18n");
const FELICES_DATA_DIR = path.join(WEB_DIR, "data", "felices");

function loadAllCatalogs() {
  const out = {};
  for (const pack of LANGUAGE_PACKS) {
    const p = path.join(I18N_DIR, `${pack.code}.json`);
    if (fs.existsSync(p)) {
      out[pack.code] = JSON.parse(fs.readFileSync(p, "utf8"));
    }
  }
  return out;
}

function loadAllFelicesData() {
  const out = {};
  for (const pack of LANGUAGE_PACKS) {
    const p = path.join(FELICES_DATA_DIR, `${pack.code}.json`);
    if (fs.existsSync(p)) {
      out[pack.code] = JSON.parse(fs.readFileSync(p, "utf8"));
    }
  }
  return out;
}

test("felices_renders_same_strings_for_18_locales", () => {
  const catalogs = loadAllCatalogs();
  const content = loadAllFelicesData();
  assert.equal(LANGUAGE_PACKS.length, 18);

  for (const pack of LANGUAGE_PACKS) {
    const strings = resolveFelicesStrings(pack.code, catalogs);
    assert.ok(
      strings.title && strings.title.length > 0,
      `Locale ${pack.code} must resolve felices.title`
    );
    const v24 = resolveFelicesPlateVerse(24, pack.code, content);
    assert.ok(
      v24 && v24.length > 0 && !v24.startsWith("Plate 24"),
      `Locale ${pack.code} must resolve plate 24 verse`
    );
  }
});

test("felices_fallback_is_en_not_es", () => {
  const catalogs = loadAllCatalogs();
  // Simulate an untranslated key in Arabic (`ar`) by removing felices.foldModalTitle from its in-memory copy
  const arCopy = JSON.parse(JSON.stringify(catalogs.ar));
  if (arCopy.messages) delete arCopy.messages["felices.foldModalTitle"];
  delete arCopy["felices.foldModalTitle"];
  const catalogsWithGap = { ...catalogs, ar: arCopy };

  const arStrings = resolveFelicesStrings("ar", catalogsWithGap);
  const enStrings = resolveFelicesStrings("en", catalogsWithGap);
  const esStrings = resolveFelicesStrings("es", catalogsWithGap);

  assert.equal(
    arStrings.foldModalTitle,
    enStrings.foldModalTitle,
    "Missing keys in ar must fall back to English (en)"
  );
  assert.notEqual(
    arStrings.foldModalTitle,
    esStrings.foldModalTitle,
    "Missing keys in ar must never fall back to Spanish (es)"
  );

  // Unknown locale falls back to English
  const unknownStrings = resolveFelicesStrings("tlh", catalogs);
  assert.equal(unknownStrings.title, enStrings.title);
});

test("zero_embedded_translation_dictionaries_in_i18n_ui_js_and_shared_plate_urls", () => {
  const raw = fs.readFileSync(path.join(WEB_DIR, "i18n_ui.js"), "utf8");
  assert.equal(
    raw.includes("const translations ="),
    false,
    "DEB-R20-08: i18n_ui.js must not embed const translations"
  );
  assert.equal(
    raw.includes("const plateVersesData ="),
    false,
    "DEB-R20-08: i18n_ui.js must not embed const plateVersesData"
  );
  assert.equal(
    raw.includes("const plateCaptions ="),
    false,
    "DEB-R20-08: i18n_ui.js must not embed const plateCaptions"
  );
  assert.ok(
    Buffer.byteLength(raw, "utf8") < 12000,
    "i18n_ui.js controller must weigh < 12 KB after externalizing dictionaries"
  );

  // S29b: shared carousel preview plates in /assets/felices/plates/
  assert.equal(getPlateUrl(1), "/assets/felices/plates/01.jpg");
  assert.equal(getPlateUrl(24), "/assets/felices/plates/24.jpg");
  assert.equal(resolveDistLangSlug("bn-BD"), "bn");
  assert.equal(resolveDistLangSlug("zh-Hans"), "zh");
});

test("felices_pdf_uses_dctdecode_and_stays_under_8mb_at_300dpi", () => {
  const rootDir = path.resolve(WEB_DIR, "..");
  const pdfPath = path.join(rootDir, "dist", "es", "v1", "mostrador", "felices-es-v1-sheets.pdf");
  assert.ok(fs.existsSync(pdfPath), `Expected ${pdfPath} to exist`);
  const raw = fs.readFileSync(pdfPath);
  assert.ok(
    raw.byteLength <= 8_000_000,
    `S29b: felices-es-v1-sheets.pdf must weigh <= 8.0 MB at 300 DPI (got ${raw.byteLength} B, down from 19.28 MB)`
  );
  const latin1 = raw.toString("latin1");
  assert.ok(
    /\/Filter\s*\/DCTDecode/.test(latin1),
    "S29b: felices PDF must embed Luma8 plates via /Filter/DCTDecode"
  );
  assert.ok(
    /\/BitsPerComponent\s*8/.test(latin1),
    "S29b: felices PDF must preserve 8-bit grayscale shading (/BitsPerComponent 8)"
  );
});

test("zero_duplicate_pdfs_or_cloned_jpgs_per_lang", () => {
  const rootDir = path.resolve(WEB_DIR, "..");
  const sharedPlatesDir = path.join(WEB_DIR, "assets", "felices", "plates");
  for (let i = 1; i <= 27; i += 1) {
    const num = String(i).padStart(2, "0");
    assert.ok(
      fs.existsSync(path.join(sharedPlatesDir, `${num}.jpg`)),
      `Shared plate ${num}.jpg must exist in web/assets/felices/plates/`
    );
  }
  assert.equal(
    fs.existsSync(path.join(sharedPlatesDir, "28.jpg")),
    false,
    "SLICE-EKO-V2H-24: orphan 28.jpg must be physically deleted from web/assets/felices/plates/"
  );
  const esMostrador = path.join(rootDir, "dist", "es", "v1", "mostrador");
  const entries = fs.readdirSync(esMostrador);
  const jpgClones = entries.filter((f) => f.endsWith(".jpg"));
  assert.equal(
    jpgClones.length,
    0,
    `S29b: dist/es/v1/mostrador/ must contain 0 cloned .jpg files, found ${jpgClones.join(", ")}`
  );
  assert.equal(
    fs.existsSync(path.join(rootDir, "dist", "es", "v1", "campo", "a4")),
    false,
    "S29b: duplicate dist/es/v1/campo/a4 directory must not exist"
  );
});

test("quotient_lens_preserves_even_plate_fibers_and_dicha_format_url_roundtrip", () => {
  assert.equal(
    resolvePlateForBibleCoordinate("MAT", 5, 6, 10),
    10,
    "D63/2B+: even plate 10 (MAT 5:6) must not collapse to plate 9"
  );
  assert.equal(
    resolvePlateForBibleCoordinate("MAT", 5, 6, 12),
    12,
    "SLICE-MA-A07: canonical plate 12 also aligns with MAT 5:6"
  );
  assert.equal(
    resolvePlateForBibleCoordinate("MAT", 5, 12, 24),
    24,
    "D63/2B+: plate 24 (MAT 5:12) must not collapse to plate 21"
  );
  const routeDicha = parseInitialRouteAndLocale({
    search: "?work=felices&dicha=5&format=letter",
  });
  assert.equal(routeDicha.work, "felices");
  assert.equal(routeDicha.dicha, 5);
  assert.equal(routeDicha.ref, "MAT.5.6");
  assert.equal(routeDicha.refExplicit, false);
  assert.equal(routeDicha.format, "letter");

  const q = serializeMostradorRouteQuery({
    work: "felices",
    ui: "es",
    lang: "stp",
    book: "MAT",
    chapter: 5,
    verse: 6,
    plate: 10,
    dicha: 5,
    paperFormat: "letter",
  });
  assert.ok(q.includes("plate=10") && q.includes("dicha=5") && q.includes("format=letter"));

  const synced = syncI18nUiFromState({ activePlateIndex: 10, paperFormat: "letter", lang: "es" }, null);
  assert.equal(synced.plateIndex, 10);
  assert.equal(synced.paperFormat, "letter");

  // SLICE-EKO-V2H-24: Episodic unity across all 27 canonical plates (0025 = MAT.5.1, 0 Sal 1:1)
  assert.equal(resolvePlateForBibleCoordinate("MAT", 5, 1, 1), 25, "0025 must map to MAT.5.1");
  setSlide(0, null);
  assert.equal(getActivePlateIndex(), 1, "D4-A++: setSlide(0) must jump to milestone plate 1");
  nextSlide(null);
  assert.equal(getActivePlateIndex(), 2, "D4-A++: nextSlide() must advance sequentially across all 27 plates (1 -> 2)");
  prevSlide(null);
  assert.equal(getActivePlateIndex(), 1, "D4-A++: prevSlide() must step back sequentially (2 -> 1)");
  prevSlide(null);
  assert.equal(getActivePlateIndex(), 27, "SLICE-EKO-V2H-24: prevSlide() from 1 must wrap around to plate 27");
  setSlide(1, null);
  assert.equal(getActivePlateIndex(), 12, "D4-A++: setSlide(1) must jump to milestone plate 12");
  setSlide(2, null);
  assert.equal(getActivePlateIndex(), 24, "D4-A++: setSlide(2) must jump to milestone plate 24");
  setActivePlateIndex(24, null);
});

test("corpusWorkLanguagesBar_in_index_html_has_exact_1_to_1_bijection_with_18_language_packs_RC05", async () => {
  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const workBarMatch = indexHtml.match(/<div[^>]*id="corpusWorkLanguagesBar"[^>]*>([\s\S]*?)<\/div>/);
  assert.ok(workBarMatch, "#corpusWorkLanguagesBar must exist in web/index.html");
  assert.doesNotMatch(indexHtml, /id="felicesLangSelect"/, "SLICE-EKO-RC-05: orphan #felicesLangSelect removed");
  const optionValues = [...workBarMatch[1].matchAll(/data-corpus-lang="([^"]+)"\s+data-work-scope="felices"/g)].map((m) => m[1]);
  const expectedCodes = LANGUAGE_PACKS.map((p) => p.code);
  assert.equal(optionValues.length, 18, "#corpusWorkLanguagesBar must have exactly 18 felices buttons");
  assert.deepEqual(
    [...optionValues].sort(),
    [...expectedCodes].sort(),
    "SLICE-EKO-RC-05: 18 felices buttons must match LANGUAGE_PACKS / web/data/felices/*.json codes"
  );
  for (const code of optionValues) {
    assert.ok(
      fs.existsSync(path.join(FELICES_DATA_DIR, `${code}.json`)),
      `Every felices button (${code}) must have a matching web/data/felices/${code}.json file`
    );
  }
  for (const forbidden of ["de", "vi", "sw", "tl", "zh"]) {
    assert.ok(!optionValues.includes(forbidden), `Orphan code ${forbidden} must not appear in felices scope`);
  }
  const { resolveMacroRegionId, indexRegionShards, listLanguagesInCountry } = await import("../../web/mostrador/lang_funnel.js");
  assert.equal(resolveMacroRegionId("americas-mesoamerica"), 1);
  const shard01 = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "shards", "region_01.json"), "utf8"));
  const regionIdx = indexRegionShards([shard01], { languages: [] });
  assert.ok(regionIdx.totalUniqueIso > 100 && listLanguagesInCountry(regionIdx, 1).length > 50, "SLICE-EKO-RC-06: region_01.json shard loads and indexes live languages");
  const expectedByLang = {
    en: /Portable Offline Installer & Pack|Offline Bible Pack & Portable Copy/,
    es: /Instalador y paquete portátil sin conexión|Paquete Offline y Lector Portátil/,
    he: /מאגר מקרא לא־מקוון/,
    grc: /Βιβλίον ἐκτὸς δικτύου/,
    stp: /O'dam Biblia ba'aichim/,
  };
  for (const l of ["es", "en", "he", "grc", "stp"]) {
    const readerHtml = fs.readFileSync(path.join(WEB_DIR, "obras", "biblia", "packs", l, `lector_offline_${l}.html`), "utf8");
    assert.match(readerHtml, expectedByLang[l]);
    assert.match(readerHtml, new RegExp(`\\?work=biblia&ui=${l}&lang=${l}&intent=(?:vault|offline)`));
  }
});

test("D5_R44_bengali_regional_overlays_inherit_all_28_plates_from_bn_with_dhaka_register", () => {
  const read = (code) => JSON.parse(fs.readFileSync(path.join(FELICES_DATA_DIR, `${code}.json`), "utf8"));
  const bn = read("bn");
  const byL = { bn, "bn-BD": read("bn-BD"), "bn-IN": read("bn-IN"), en: read("en") };
  assert.equal(Object.keys(bn.plate_verses).length, 27, "bn.json debe portar las 27 láminas canónicas");
  for (const loc of ["bn-BD", "bn-IN"]) {
    for (let i = 1; i <= 27; i++) {
      const verse = resolveFelicesPlateVerse(i, loc, byL);
      assert.ok(/[\u0980-\u09FF]/.test(verse), `${loc} lámina ${i}: debe mostrarse en escritura bengalí, obtuvo «${verse}»`);
      assert.notEqual(verse, byL.en.plate_verses[String(i)], `${loc} lámina ${i}: no debe caer a inglés`);
    }
  }
  const sample = Object.values(bn.plate_verses).find((v) => v.includes("প্রভু যীশু"));
  if (sample) {
    const idx = Object.keys(bn.plate_verses).find((k) => bn.plate_verses[k] === sample);
    assert.ok(resolveFelicesPlateVerse(Number(idx), "bn-BD", byL).includes("ঈসা মসীহ"), "bn-BD aplica el registro de Dhaka");
    assert.ok(resolveFelicesPlateVerse(Number(idx), "bn-IN", byL).includes("প্রভু যীশু"), "bn-IN conserva el registro de Kolkata");
  }
});

test("D5_R44_focal_plate_dark_mode_contrast_is_wcag_aaa", () => {
  const html =
    fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8") +
    "\n" +
    fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const m = /\[data-theme="dark"\]\s*#focalPlateFrame\s*\{\s*background:\s*(#[0-9a-f]{6});[^}]*\}[\s\S]*?\[data-theme="dark"\]\s*#focalPlateFrame\s+\.focal-plate-verse,[\s\S]*?\[data-theme="dark"\]\s*#focalPlateVerse\s*\{\s*color:\s*(#[0-9a-f]{6})/i.exec(html);
  assert.ok(m, "index.html / mostrador.css debe declarar los tokens dark-mode [data-theme=dark] de #focalPlateFrame");
  const lum = (hex) => {
    const c = [1, 3, 5].map((o) => parseInt(hex.slice(o, o + 2), 16) / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  };
  const [bg, fg] = [lum(m[1]), lum(m[2])];
  const ratio = (Math.max(bg, fg) + 0.05) / (Math.min(bg, fg) + 0.05);
  assert.ok(ratio >= 14, `contraste ${ratio.toFixed(2)}:1 < 14:1`);
});

test("R45_SLICE_173_bn_BD_and_bn_IN_have_28_materialized_plates_on_disk_with_pluricentric_lexicon", () => {
  const bnBd = JSON.parse(fs.readFileSync(path.join(FELICES_DATA_DIR, "bn-BD.json"), "utf8"));
  const bnIn = JSON.parse(fs.readFileSync(path.join(FELICES_DATA_DIR, "bn-IN.json"), "utf8"));

  assert.equal(Object.keys(bnBd.plate_verses).length, 27, "bn-BD.json must materialize all 27 plate_verses on disk");
  assert.equal(Object.keys(bnIn.plate_verses).length, 27, "bn-IN.json must materialize all 27 plate_verses on disk");
  assert.equal(bnBd.preview_slides.length, 3, "bn-BD.json must materialize 3 preview_slides on disk");
  assert.equal(bnIn.preview_slides.length, 3, "bn-IN.json must materialize 3 preview_slides on disk");
  assert.equal(Object.keys(bnBd.plate_captions).length, 3, "bn-BD.json must materialize 3 plate_captions on disk");
  assert.equal(Object.keys(bnIn.plate_captions).length, 3, "bn-IN.json must materialize 3 plate_captions on disk");

  const bdJoined = Object.values(bnBd.plate_verses).join(" ");
  const inJoined = Object.values(bnIn.plate_verses).join(" ");
  for (const term of ["ঈসা মসীহ", "আসমানের রাজ্য", "মতী", "মোবারক", "আল্লাহ্‌"]) {
    assert.ok(bdJoined.includes(term), `bn-BD.json Kitabul Mokaddos lexicon must contain '${term}'`);
  }
  for (const term of ["প্রভু যীশু", "স্বর্গরাজ্য", "মথি", "ধন্য", "ঈশ্বর"]) {
    assert.ok(inJoined.includes(term), `bn-IN.json Chalit/Carey lexicon must contain '${term}'`);
  }
});

test("SLICE_EKO_V2G_23_felices_corpus_27_unique_plates_and_3nf_master_census_disjoint_tier0", () => {
  const rootDir = path.resolve(WEB_DIR, "..");
  const felCorpus = JSON.parse(fs.readFileSync(path.join(rootDir, "obras", "felices", "corpus.json"), "utf8"));
  assert.equal(felCorpus.total_plates, 27);
  assert.equal(
    felCorpus.plates.length,
    27,
    "DEBRIS-V2G-18: obras/felices/corpus.json must have exactly 27 canonical plates matching total_plates",
  );
  const uniqueIds = new Set(felCorpus.plates.map((p) => p.plate_id));
  assert.equal(uniqueIds.size, 27, "All 27 plate_id values (0001..0027) must be strictly unique");

  const masterCensus = JSON.parse(fs.readFileSync(path.join(rootDir, "obras", "biblia", "MASTER_CENSUS.json"), "utf8"));
  assert.equal(masterCensus.living_languages_iso639_3, 7164);
  assert.equal(masterCensus.classical_tier0_witness_languages, 2);
  assert.deepEqual(masterCensus.classical_tier0_witness_codes, ["he", "grc"]);
  assert.ok(masterCensus.total_sealed_ekpack_bibles >= 21);
});


test("SLICE_EKO_V3UX_16_felices_27_plates_plate24_dicha11_evangelios_v2_and_overlay", async () => {
  const {
    hydratePericopesAndGlosses,
    resolveFelicesPlate,
    renderFelicesSocraticWonderCardHtml,
  } = await import("../../web/mostrador/evangelios.js");
  const { renderEvangeliosShelfHtml } = await import("../../web/mostrador/evangelios_v2_stage.js");
  const pg = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data/pericopes_and_glosses.json"), "utf8"),
  );
  hydratePericopesAndGlosses(pg);

  const p24 = resolveFelicesPlate(24, pg);
  assert.equal(p24.dicha_index, 11, "Plate 24 must map to Dicha 11");
  assert.equal(p24.cita_es, "MAT.5.12");

  const p27 = resolveFelicesPlate(27, pg);
  assert.equal(p27.dicha_index, 12, "Plate 27 must map to Dicha 12");
  assert.equal(p27.cita_es, "REV.22.14");

  const clamped = resolveFelicesPlate(28, pg);
  assert.equal(clamped.number, 27, "Felices plate count must cap at 27");

  const wonderEn = renderFelicesSocraticWonderCardHtml(1, "en");
  assert.doesNotMatch(wonderEn, /Jesús sube al Monte/, "English UI must not bleed Spanish title");

  const shelfHtml = renderEvangeliosShelfHtml({
    lang: "es",
    uiLocale: "es",
    guarda: { rtl: false },
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, firstEncounterId: "mrk-01", totalVerses: 678, isPortion: false }] },
    printOpen: false,
  });
  assert.match(shelfHtml, /data-eva-screen="shelf"/);
  assert.match(shelfHtml, /id="evaV2PrintBtn"/);

  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const cssRaw = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.doesNotMatch(indexHtml, /id="evangeliosLangSelect"/);
  assert.doesNotMatch(indexHtml, /id="evangeliosMainHeading"/);
  assert.match(indexHtml, /<div id="evangeliosV2Host"><\/div>/);
  assert.doesNotMatch(indexHtml, /id="felicesLangSelect"/);
  assert.match(cssRaw, /\.focal-plate-overlay\s*\{[^}]*background:var\(--sb\)[^}]*color:var\(--tp\)/);
});

test("SLICE_R3_03_04_bn_bd_localized_svg_plate_spanish_label_and_dicha_consistency", async () => {
  const { renderLocalizedFelicesPlateCardHtml } = await import("../../web/mostrador/felices_stage_controller.js");
  const pg = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/pericopes_and_glosses.json"), "utf8"));
  assert.equal(pg.felices_12_dichas["11"].ref, "MAT.5.12", "Dicha 11 must map bijectively to MAT.5.12 (no JHN.20.29 conflict)");
  assert.equal(pg.felices_28_plates[0].cita_es, "MAT.5.1", "Plate 1 must map to MAT.5.1");

  const cardBn = renderLocalizedFelicesPlateCardHtml({
    plateIndex: 1,
    totalPlates: 27,
    lang: "bn-BD",
    uiLocale: "es",
    verseText: "ঈসা মসীহের মোবারক মানুষ",
    refLabel: "MAT 5:1",
    dir: "ltr",
  });
  assert.match(cardBn, /<svg\b/);
  assert.match(cardBn, /পাতা 1 \/ 27 · BN-BD/);
  assert.match(cardBn, /ঈসা মসীহের মোবারক মানুষ/);
  assert.doesNotMatch(cardBn, /\bstyle="/i);
  assert.doesNotMatch(cardBn, /DEL SEÑOR JESÚS/i);
});

test("SLICE_R4_14_explicit_plate_query_stays_on_plate_1_without_quotient_override", async () => {
  const { resolveFelicesPlateCoord, parseInitialRouteAndLocale } = await import("../../web/mostrador/evangelios.js");
  const { bootBrowserMostrador } = await import("../../web/mostrador.js");

  const route = parseInitialRouteAndLocale({ search: "?work=felices&plate=1", pathname: "/" });
  assert.equal(route.work, "felices");
  assert.equal(route.plate, 1);
  assert.equal(route.ref, "MAT.5.1");
  assert.equal(resolveFelicesPlateCoord("MAT", 5, 1, 1, { explicitPlateRequested: true }), 1);
  assert.equal(resolveFelicesPlateCoord("MAT", 5, 1, 1), 25);

  const plateEl = { textContent: "", setAttribute() { } };
  const fakeDoc = {
    documentElement: {
      lang: "es",
      dir: "ltr",
      getAttribute: () => "es",
      setAttribute() { },
    },
    getElementById: (id) => (id === "plateIndexText" ? plateEl : null),
    querySelectorAll: () => [],
  };
  const fakeWin = {
    document: fakeDoc,
    location: { search: "?work=felices&plate=1", pathname: "/", href: "http://127.0.0.1/?work=felices&plate=1" },
    navigator: { languages: ["es"], language: "es" },
    history: { replaceState() { }, pushState() { } },
    addEventListener() { },
  };
  const diskSource = {
    async getJson(rel) {
      return JSON.parse(fs.readFileSync(path.join(WEB_DIR, rel), "utf8"));
    },
    async getBytes(rel) {
      const webPath = path.join(WEB_DIR, rel);
      const repoPath = path.resolve(WEB_DIR, "..", rel);
      return new Uint8Array(fs.readFileSync(fs.existsSync(webPath) ? webPath : repoPath));
    },
  };
  const ctrl = await bootBrowserMostrador(fakeWin, { source: diskSource });
  assert.equal(ctrl.state.activeWork, "felices");
  assert.equal(ctrl.state.activePlateIndex, 1);
  assert.equal(plateEl.textContent, "Lámina 1 / 27");

  const { updateFocalPlate, setActivePlateIndex } = await import("../../web/i18n_ui.js");
  const bnImg = { src: "", alt: "", hidden: false };
  const bnHost = { innerHTML: "", hidden: true };
  const bnDoc = { getElementById: (id) => (id === "focalPlateImg" ? bnImg : id === "focalPlateLocalizedArt" ? bnHost : null) };
  updateFocalPlate(bnDoc, "bn-BD", false, "bn-BD", ctrl.state);
  assert.equal(bnImg.hidden, true, "ARB-EKOVOZ-142: plate 01.jpg spanish calligraphy is replaced by localized cover card in non-ES");
  assert.equal(bnHost.hidden, false);
  setActivePlateIndex(24, bnDoc);
  updateFocalPlate(bnDoc, "bn-BD", false, "bn-BD", { ...ctrl.state, activePlateIndex: 24 });
  assert.equal(bnImg.hidden, false, "ARB-EKOVOZ-142: mute Paivio plates 02..27 remain visible for all languages");
  assert.equal(bnHost.hidden, true);

  // SLICE-EKO-HIG3-02: Reconstrucción idempotente 10x del selector de láminas (0 puntos acumulados) + barra inferior localizada en 18 idiomas
  const opt24 = { value: "24", textContent: "Lámina 24 / 27 (Mt 5:12)", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
  const opt25 = { value: "25", textContent: "Lámina 25 / 27 (Mt 5:1)", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
  const plateSel = { value: "24", options: [opt24, opt25] };
  const verseOverlay = { textContent: "", hidden: false, setAttribute() { } };
  const idomDoc = {
    getElementById: (id) =>
      id === "felicesPlateSelect" ? plateSel : id === "focalPlateVerse" ? verseOverlay : id === "focalPlateLocalizedArt" ? bnHost : id === "focalPlateImg" ? bnImg : null,
  };
  for (let pass = 0; pass < 10; pass += 1) {
    updateFocalPlate(idomDoc, "es", false, "es", ctrl.state);
  }
  assert.equal(opt24.textContent, "Lám. 24/27 · Mt 5:12");
  assert.equal(opt25.textContent, "Lám. 25/27 · Mt 5:1");
  assert.equal(opt24.attrs["data-plate-num"], "24");
  assert.equal(verseOverlay.hidden, false, "es muestra verso debajo de lámina JPG");
  updateFocalPlate(idomDoc, "bn-BD", false, "en", ctrl.state);
  assert.equal(opt24.textContent, "Pl. 24/27 · Mt 5:12");
  assert.equal(verseOverlay.hidden, false, "bn-BD muestra verso localizado en barra inferior junto a la lámina JPG");

  // SLICE-EKO-HIG5-15: fallback standalone para #linkSheets/#linkBooklet + ocultar barra negra en lámina localizada
  const stageSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/felices_stage_controller.js"), "utf8");
  const cssSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(stageSrc, /for\s*\(const dlId of \["linkSheets", "linkBooklet"\]\)/);
  assert.match(cssSrc, /#focalPlateFrame:has\(\.felices-localized-plate-host:not\(\[hidden\]\)\)\+\.focal-plate-overlay\s*\{\s*display:\s*none;?\s*\}/);
});

test("SLICE_EKO_HIG11_07: ortogonalidad estricta appLocale vs textLang al abrir persa (fa) sobre UI en espanol", async () => {
  const { syncFelicesWithCorpusLang, updateFocalPlate } = await import("../../web/i18n_ui.js");
  const fakeDoc = {
    documentElement: { lang: "es", dir: "ltr" },
    elements: new Map(),
    getElementById(id) {
      if (!this.elements.has(id)) {
        const attrs = {};
        this.elements.set(id, {
          id,
          hidden: false,
          textContent: "",
          innerHTML: "",
          value: id === "langSelect" ? "es" : "",
          setAttribute(k, v) { attrs[k] = String(v); },
          getAttribute(k) { return attrs[k] ?? null; },
        });
      }
      return this.elements.get(id);
    },
    querySelectorAll: () => [],
  };
  await syncFelicesWithCorpusLang("fa", fakeDoc);
  assert.equal(fakeDoc.documentElement.lang, "es", "<html lang> debe permanecer en appLocale 'es'");
  assert.equal(fakeDoc.documentElement.dir, "ltr", "<html dir> no debe voltearse a 'rtl' al leer texto en persa");
  updateFocalPlate(fakeDoc, "fa", false, "es", { lang: "fa", uiLocale: "es" });
  const plateLabel = fakeDoc.getElementById("plateIndexText").textContent;
  assert.match(plateLabel, /^Lámina\b/, "Etiquetas UI deben conservar español en lugar de degradarse a inglés");
  const verseEl = fakeDoc.getElementById("focalPlateVerse");
  assert.equal(verseEl.getAttribute("dir"), "rtl", "La dirección RTL se aplica localmente al verso persa");
});

test("SLICE_H17A_04_bn_bd_plate_1_replaces_spanish_cover_and_preserves_mute_plates_2_27", async () => {
  const { bindFelicesStageEvents } = await import("../../web/mostrador/felices_stage_controller.js");
  const attrsMap = new Map();
  const elements = new Map();
  const ensure = (id) => {
    if (!elements.has(id)) {
      const attrs = {};
      attrsMap.set(id, attrs);
      elements.set(id, {
        id,
        hidden: id === "focalPlateImg" || id === "felicesSovereignSection" || id === "focalPlateLocalizedArt",
        src: "",
        alt: "",
        textContent: "",
        innerHTML: "",
        classList: { toggle() {}, add() {}, remove() {} },
        setAttribute(k, v) { attrs[k] = String(v); if (k === "hidden") this.hidden = true; },
        getAttribute(k) { return attrs[k] ?? null; },
        removeAttribute(k) {
          delete attrs[k];
          if (k === "hidden") this.hidden = false;
        },
        addEventListener() {},
      });
    }
    return elements.get(id);
  };
  const fakeDoc = { getElementById: (id) => ensure(id) };
  ensure("focalPlateImg");
  ensure("focalPlateFrame");
  ensure("focalPlateLocalizedArt");
  ensure("felicesSovereignSection");
  const ctxBase = {
    targetDoc: fakeDoc,
    getEl: (id, d) => d.getElementById(id),
    navigate: async () => {},
    switchWork: async () => {},
    transitionSheet: async () => {},
    hydrateBookAndChapterSelectors: () => {},
    updateCompassTriggerDom: () => {},
    syncLifeTrailsActiveState: () => {},
    syncUrlFromState: () => {},
    hydrateStudyDrawer: async () => {},
    hydrateImproveDrawer: async () => {},
    hydratePrintDrawerPanels: () => {},
    hydrateShareAndAuditDrawer: () => {},
  };
  bindFelicesStageEvents({
    ...ctxBase,
    state: { activeWork: "felices", lang: "bn-BD", uiLocale: "en", activePlateIndex: 1 },
  });
  assert.equal(ensure("felicesSovereignSection").hidden, false);
  assert.equal(ensure("focalPlateFrame").hidden, false);
  assert.equal(ensure("focalPlateImg").hidden, true, "Plate 01 Spanish calligraphy must stay hidden for bn-BD");
  assert.equal(ensure("focalPlateLocalizedArt").hidden, false);
  assert.match(ensure("focalPlateLocalizedArt").innerHTML, /data-localized-plate="1"/);

  bindFelicesStageEvents({
    ...ctxBase,
    state: { activeWork: "felices", lang: "bn-BD", uiLocale: "en", activePlateIndex: 2 },
  });
  assert.equal(ensure("focalPlateImg").hidden, false, "Mute Paivio plate 02.jpg stays visible for bn-BD");
  assert.equal(ensure("focalPlateImg").src, "assets/felices/plates/02.jpg");
  assert.equal(ensure("focalPlateLocalizedArt").hidden, true);
});

test("SLICE_HIG4_A12: Felices standalone linkSheets uses local plate print without redirecting to Bible drawer", async () => {
  const { bindFelicesStageEvents } = await import("../../web/mostrador/felices_stage_controller.js");
  const handlers = new Map();
  let printCount = 0;
  let sheetTransitions = 0;
  const linkEls = new Map();
  const fakeDoc = {
    getElementById(id) {
      if (!linkEls.has(id)) {
        linkEls.set(id, {
          id,
          hidden: false,
          attributes: { href: id === "linkSheets" ? "dist/es/v1/mostrador/felices-es-v1-sheets.pdf" : "" },
          getAttribute(k) { return this.attributes[k] || ""; },
          addEventListener(ev, fn) { handlers.set(`${id}:${ev}`, fn); },
          classList: { add() {}, toggle() {}, remove() {} },
        });
      }
      return linkEls.get(id);
    },
  };
  const origWin = globalThis.window;
  const origFetch = globalThis.fetch;
  globalThis.window = { print: () => { printCount += 1; } };
  globalThis.fetch = async () => ({ ok: false, status: 404 });
  try {
    bindFelicesStageEvents({
      state: { activeWork: "felices", lang: "es", uiLocale: "es", activePlateIndex: 24 },
      targetDoc: fakeDoc,
      getEl: (id, d) => d.getElementById(id),
      transitionSheet: async () => { sheetTransitions += 1; },
      syncUrlFromState: () => {},
    });
    const clickFn = handlers.get("linkSheets:click");
    assert.equal(typeof clickFn, "function");
    await clickFn({ preventDefault() {} });
    assert.equal(printCount, 1);
    assert.equal(sheetTransitions, 0);
  } finally {
    globalThis.window = origWin;
    globalThis.fetch = origFetch;
  }
});

test("SLICE-HIG17B-03: fa.json and ar.json have zero English/Spanish placeholders or BiDi overrides", () => {
  const esMsgs = JSON.parse(fs.readFileSync(path.join(I18N_DIR, "es.json"), "utf8")).messages || {};
  for (const rtlLang of ["fa", "ar"]) {
    const msgs = JSON.parse(fs.readFileSync(path.join(I18N_DIR, `${rtlLang}.json`), "utf8")).messages || {};
    for (const [k, v] of Object.entries(msgs)) {
      const val = String(v || "").trim();
      assert.ok(val.length > 0, `${rtlLang}.json key '${k}' must not be empty`);
      assert.doesNotMatch(val, /[\u202A-\u202E]/, `${rtlLang}.json key '${k}' must avoid BiDi override chars`);
      if (/^(?:felices|mostrador|nav|top)\./.test(k) && k !== "felices.contactEmailPlaceholder" && val.length > 3) {
        assert.notEqual(val, esMsgs[k], `${rtlLang}.json key '${k}' must not retain Spanish fallback`);
        const stripped = val.replace(/\{[^}]+\}|PDF|PNG|SVG|USB|CC0|SHA-256|SIL|HTML|Letter|Aa/g, "");
        assert.doesNotMatch(stripped, /\b[a-zA-Z]{4,}\b/, `${rtlLang}.json key '${k}' retains untranslated Latin: ${val}`);
      }
    }
  }
});
