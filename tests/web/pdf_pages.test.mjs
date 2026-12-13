// Pruebas de extracción de páginas reales (SLICE-EKO-V2LB-14). Usan los PDFs canónicos reales en
// `web/obras/biblia/campo/` (`refugio_4_hojas.pdf`, `checklist_80_bloques.pdf`) sin depender de `dist_federation/editions-01`.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { extractPdfPages, parsePdf, pageRefs, countPdfPages, PdfRef } from "../../web/mostrador/pdf_pages.js";

const here = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const webDir = path.resolve(here, "..");
const repoRoot = path.resolve(webDir, "..");

function repoPdf(relPath) {
  return new Uint8Array(fs.readFileSync(path.join(repoRoot, relPath)));
}

const samples = [
  "web/obras/biblia/campo/refugio_4_hojas.pdf",
  "obras/biblia/campo/refugio_4_hojas.pdf",
  "web/obras/biblia/campo/checklist_80_bloques.pdf",
  ...(fs.existsSync(path.join(repoRoot, "dist/stp/v1/campo/biblia-stp-v1-booklet.pdf"))
    ? ["dist/stp/v1/campo/biblia-stp-v1-booklet.pdf"]
    : []),
];

test("pdf_hub_flex_gap_prevents_bdi_glued_parentheses", () => {
  const pdfHub = fs.readFileSync(path.join(webDir, "pdf/index.html"), "utf8");
  assert.match(pdfHub, /a\{[^}]*display:flex;align-items:center;gap:\.3rem/);
});

test("extract_returns_requested_page_count", () => {
  for (const relPath of samples) {
    const src = repoPdf(relPath);
    const total = countPdfPages(src);
    const wanted = [1, Math.min(2, total)].filter((v, i, a) => a.indexOf(v) === i);
    const out = extractPdfPages(src, wanted);
    assert.equal(countPdfPages(out), wanted.length, relPath);
  }
});

test("extract_output_reparses_and_keeps_page_content", () => {
  const src = repoPdf(samples[0]);
  const srcPdf = parsePdf(src);
  const total = pageRefs(srcPdf).length;
  const last = total;
  const out = extractPdfPages(src, [last]);
  const outPdf = parsePdf(out);
  const [outPage] = pageRefs(outPdf);
  const srcPage = pageRefs(srcPdf)[last - 1];
  assert.equal(outPage.num, srcPage.num, "la página conserva su objeto");
  const contentsOf = (pdf, ref) => {
    const c = pdf.objects.get(ref.num).value.get("Contents");
    return Array.isArray(c) ? c.map((r) => r.num) : [c.num];
  };
  for (const num of contentsOf(srcPdf, srcPage)) {
    const a = srcPdf.objects.get(num);
    const b = outPdf.objects.get(num);
    assert.equal(
      outPdf.text.slice(b.stream.start, b.stream.end),
      srcPdf.text.slice(a.stream.start, a.stream.end),
      "el flujo de contenido es idéntico"
    );
  }
  for (const key of ["MediaBox", "Resources"]) {
    assert.ok(outPdf.objects.get(outPage.num).value.has(key), `la página trae ${key} (heredado o propio)`);
  }
});

test("extract_output_smaller_than_input", () => {
  let verifiedMulti = 0;
  for (const relPath of samples) {
    const src = repoPdf(relPath);
    if (countPdfPages(src) < 3) continue;
    verifiedMulti += 1;
    const out = extractPdfPages(src, [1]);
    assert.ok(out.length < src.length, `${relPath}: ${out.length} >= ${src.length}`);
  }
  assert.ok(verifiedMulti >= 1, "Debe existir al menos un PDF multipágina (>= 3 págs) real");
});

test("xref_offsets_point_to_objects", () => {
  const src = repoPdf(samples[0]);
  const out = extractPdfPages(src, [1, Math.min(2, countPdfPages(src))]);
  const text = Buffer.from(out).toString("latin1");
  const xrefAt = Number(/startxref\s+(\d+)/.exec(text.slice(text.lastIndexOf("startxref")))[1]);
  const lines = text.slice(xrefAt).split("\n");
  const [, count] = lines[1].split(" ").map(Number);
  for (let n = 1; n < count; n++) {
    const [off, , kind] = lines[2 + n].trim().split(" ");
    if (kind !== "n") continue;
    assert.ok(text.startsWith(`${n} `, Number(off)), `objeto ${n} no está en ${off}`);
  }
});

test("all_references_resolve", () => {
  const out = extractPdfPages(repoPdf(samples[0]), [1]);
  const pdf = parsePdf(out);
  const visit = (value) => {
    if (value instanceof PdfRef) assert.ok(pdf.objects.has(value.num), `referencia colgante ${value.num}`);
    else if (Array.isArray(value)) value.forEach(visit);
    else if (value instanceof Map) for (const v of value.values()) visit(v);
  };
  for (const entry of pdf.objects.values()) visit(entry.value);
  const catalog = pdf.objects.get(pdf.trailer.get("Root").num).value;
  for (const dropped of ["Outlines", "Names", "StructTreeRoot", "Metadata"]) {
    assert.ok(!catalog.has(dropped), `el catálogo no debe traer /${dropped}`);
  }
  assert.ok(!pdf.trailer.has("Info"), "sin /Info (Clase C)");
});

test("rejects_object_streams", () => {
  const file = path.join(
    repoRoot,
    "contexto_felices",
    "ideas_felices",
    "Los Felices del Señor Jesús",
    "2021-08-08 Los Felices del Señor Jesús.pdf"
  );
  const bytes = new Uint8Array(fs.readFileSync(file));
  assert.throws(() => extractPdfPages(bytes, [1]), /ObjStm/);
});

test("rejects_pages_out_of_range", () => {
  const src = repoPdf(samples[0]);
  const total = countPdfPages(src);
  assert.throws(() => extractPdfPages(src, [total + 1]), /fuera de rango/);
  assert.throws(() => extractPdfPages(src, []), /Sin páginas/);
});

test("R45_SLICE_184_pdf_internal_token_classes_demoted", async () => {
  const ns = await import("../../web/mostrador/pdf_pages.js");
  assert.equal(ns.PdfName, undefined, "DEB-R45-10: PdfName must be module-private");
  assert.equal(ns.PdfRawString, undefined, "DEB-R45-10: PdfRawString must be module-private");
  const arHtml = fs.readFileSync(path.join(webDir, "pdf/ar/index.html"), "utf8");
  assert.equal(arHtml.includes(".ekpack للعمل"), false, "SLICE-EKO-HIG2-08: zero BiDi .ekpack in /pdf/ar/");
  assert.match(arHtml, /\.grid\{display:grid;grid-template-columns:repeat\(auto-fit,minmax\(12rem,1fr\)\)/);
});

test("SLICE_EKO_HIG5_16_lector_offline_and_pdf_landing_apple_papyrus_parity", () => {
  for (const lang of ["en", "es", "grc", "he", "stp"]) {
    const p = path.join(webDir, "obras", "biblia", "packs", lang, `lector_offline_${lang}.html`);
    assert.equal(fs.existsSync(p), true, `Missing ${p}`);
    const html = fs.readFileSync(p, "utf8");
    assert.match(html, new RegExp(`href="\\.\\.\\/\\.\\.\\/\\.\\.\\/\\.\\.\\/index\\.html\\?lang=${lang}"`));
    assert.match(html, new RegExp(`href="\\.\\.\\/\\.\\.\\/\\.\\.\\/\\.\\.\\/\\?work=biblia&ui=${lang}&lang=${lang}&intent=(?:vault|offline)"`));
    assert.match(html, new RegExp(`href="\\.\\.\\/\\.\\.\\/\\.\\.\\/\\.\\.\\/packs\\/${lang}\\.ekpack"`));
    if (lang === "stp") {
      assert.doesNotMatch(html, /66 libros/);
      assert.match(html, /27 libros (?:NT O'dam|Nuevo Testamento O'dam \+ español)/);
    }
    if (lang === "grc") {
      assert.doesNotMatch(html, /Paquete bíblico verificado sin conexión/);
      assert.match(html, /Γέφυρα Πακέτου Ἐκτὸς Δικτύου|Βιβλίον ἐκτὸς δικτύου/);
    }
    if (lang === "he") {
      assert.match(html, /<html lang="he" dir="rtl">/);
      assert.doesNotMatch(html, /Paquete bíblico verificado sin conexión/);
      assert.match(html, /התקנה וגשר לחבילת אופליין|מאגר מקרא לא־מקוון/);
    }
    assert.match(html, /#f8f5f0/);
    assert.doesNotMatch(html, /#0d1117|Ã|ðŸ/);
    assert.match(html, /min-height:48px/);
  }
  const pdfRoot = path.join(webDir, "pdf");
  const dirs = fs.readdirSync(pdfRoot).filter((d) => fs.statSync(path.join(pdfRoot, d)).isDirectory());
  assert.ok(dirs.length >= 24, `Se esperaban >= 24 portadas web/pdf/<lang>, encontradas: ${dirs.length}`);
  for (const d of dirs) {
    const f = path.join(pdfRoot, d, "index.html");
    const raw = fs.readFileSync(f, "utf8");
    assert.ok(Buffer.byteLength(raw, "utf8") <= 12288, `${d}/index.html <= 12288 B`);
    assert.match(raw, /← (?:Ekovoz|\d+ Biblias)/);
    assert.match(raw, /min-height:4[48]px/);
  }
});

test("S_UI77_07_pdf_portals_zero_spanish_leak_and_exact_ui_hint", () => {
  const expectedUiByLang = {
    ar: "ar",
    fa: "fa",
    ur: "ur",
    hi: "hi",
    bn: "bn",
    id: "id",
    tr: "tr",
    ru: "ru",
    "zh-Hans": "zh-Hans",
    ko: "ko",
    pt: "pt",
    fr: "fr",
    vie: "vie",
    mya: "mya",
    npi: "npi",
    lao: "lao",
    sw: "sw",
    hau: "hau",
    mey: "ar",
    lin: "fr",
  };
  for (const [lang, expectedUi] of Object.entries(expectedUiByLang)) {
    const html = fs.readFileSync(path.join(webDir, "pdf", lang, "index.html"), "utf8");
    assert.equal(html.includes("Cuadernillo Dúplex"), false, `/pdf/${lang}/ leaked Spanish Cuadernillo Dúplex`);
    assert.equal(html.includes("Biblia PDF Escalonada"), false, `/pdf/${lang}/ leaked Spanish Biblia PDF Escalonada`);
    assert.equal(html.includes("Libros incluidos"), false, `/pdf/${lang}/ leaked Spanish Libros incluidos`);
    assert.match(html, new RegExp(`(?:[?&]|&amp;)ui=${expectedUi}(?:&|&amp;)lang=${lang.replace("-", "\\-")}`), `/pdf/${lang}/ must pass ui=${expectedUi}`);
  }
  const esHtml = fs.readFileSync(path.join(webDir, "pdf", "es", "index.html"), "utf8");
  assert.match(esHtml, /Cuadernillo Dúplex/);
  assert.match(esHtml, /(?:[?&]|&amp;)ui=es(?:&|&amp;)lang=es/);
});

test("S_C77_08_clir_seo_jsonld_graph_and_diglossic_bridges", () => {
  const nyaHtml = fs.readFileSync(path.join(webDir, "pdf", "nya", "index.html"), "utf8");
  const lugHtml = fs.readFileSync(path.join(webDir, "pdf", "lug", "index.html"), "utf8");
  const stpHtml = fs.readFileSync(path.join(webDir, "pdf", "stp", "index.html"), "utf8");
  const linHtml = fs.readFileSync(path.join(webDir, "pdf", "lin", "index.html"), "utf8");

  assert.match(nyaHtml, /(?:[?&]|&amp;)ui=en(?:&|&amp;)lang=nya/, "/pdf/nya/ (MW) must resolve ui=en");
  assert.match(lugHtml, /(?:[?&]|&amp;)ui=en(?:&|&amp;)lang=lug/, "/pdf/lug/ (UG) must resolve ui=en");
  assert.match(stpHtml, /(?:[?&]|&amp;)bridge=es/, "/pdf/stp/ must expose 1-tap bridge=es");
  assert.match(linHtml, /(?:[?&]|&amp;)bridge=fr/, "/pdf/lin/ must expose 1-tap bridge=fr");
  assert.match(nyaHtml, /(?:[?&]|&amp;)edition=01_1col_lectura/, "Print-shop Simplex edition must be linked");

  const nonEnSamples = ["es", "ar", "fa", "ur", "hi", "bn", "id", "tr", "ru", "zh-Hans", "ko", "pt", "fr", "it", "ja", "vie", "mya", "npi", "lao", "sw", "hau", "stp", "lin"];
  for (const lang of nonEnSamples) {
    const html = fs.readFileSync(path.join(webDir, "pdf", lang, "index.html"), "utf8");
    assert.ok(Buffer.byteLength(html, "utf8") <= 12288, `/pdf/${lang}/ exceeds 12,288 B`);
    assert.equal(html.includes("Read and print PDF stages offline at zero cost"), false, `/pdf/${lang}/ leaked English boilerplate`);
    const ldMatch = html.match(/<script type="application\/ld\+json">([^<]+)<\/script>/);
    assert.ok(ldMatch, `/pdf/${lang}/ missing JSON-LD`);
    const ld = JSON.parse(ldMatch[1]);
    assert.equal(ld["@graph"].length, 3, `/pdf/${lang}/ JSON-LD graph must have 3 typed nodes`);
    assert.ok(ld["@graph"][0]["@id"].endsWith(`#doc`));
  }
});

test("S_C77B_08_zero_spanish_exonyms_zero_4n_8_og_cards_41_bridges_and_24_direct_pdfs", () => {
  const pdfRoot = path.join(webDir, "pdf");
  const slugDirs = fs.readdirSync(pdfRoot).filter((d) => fs.statSync(path.join(pdfRoot, d)).isDirectory());
  let bridgePortalCount = 0;
  for (const slug of slugDirs) {
    const html = fs.readFileSync(path.join(pdfRoot, slug, "index.html"), "utf8");
    assert.ok(Buffer.byteLength(html, "utf8") <= 12288, `/pdf/${slug}/ exceeds 12,288 B`);
    assert.equal(html.includes("(4N"), false, `/pdf/${slug}/ leaked (4N jargon`);
    if (/(?:[?&]|&amp;)bridge=[a-zA-Z-]+/.test(html)) {
      bridgePortalCount += 1;
    }
  }
  assert.ok(bridgePortalCount >= 41, `Expected >= 41 portals with &bridge=, got ${bridgePortalCount}`);

  const arHtml = fs.readFileSync(path.join(pdfRoot, "ar", "index.html"), "utf8");
  assert.equal(arHtml.includes("Árabe"), false, "/pdf/ar/ leaked Spanish exonym Árabe");
  assert.match(arHtml, /Arabic \(ar\)/);
  assert.match(arHtml, /og\/og_arab_fa_ur\.png/);
  assert.match(arHtml, /<link rel="alternate" hreflang="x-default"/);
  assert.match(arHtml, /"@type":"DataDownload"/);

  const myaHtml = fs.readFileSync(path.join(pdfRoot, "mya", "index.html"), "utf8");
  assert.match(myaHtml, /og\/og_mya_lao\.png/);
  assert.match(myaHtml, /ekovoz_jhn_mya_simplex\.pdf/);

  const ogDir = path.join(webDir, "og");
  const ogSlugs = ["latn_en", "latn_es", "latn_fr_pt", "arab_fa_ur", "hans_hant", "deva_beng", "mya_lao", "cyrl"];
  let ogTotalBytes = 0;
  for (const s of ogSlugs) {
    const p = path.join(ogDir, `og_${s}.png`);
    assert.equal(fs.existsSync(p), true, `Missing OG card ${p}`);
    const raw = fs.readFileSync(p);
    assert.equal(raw[0] === 0x89 && raw[1] === 0x50 && raw[2] === 0x4e && raw[3] === 0x47, true, `og_${s}.png not PNG`);
    assert.ok(raw.length <= 25600, `og_${s}.png (${raw.length} B) > 25,600 B`);
    ogTotalBytes += raw.length;
  }
  assert.ok(ogTotalBytes <= 204800, `Total OG cards ${ogTotalBytes} > 204,800 B`);

  const manifest = JSON.parse(fs.readFileSync(path.join(repoRoot, "obras/biblia/campo/direct_pdfs_manifest.json"), "utf8"));
  assert.equal(manifest.entries.length, 24);
  for (const e of manifest.entries) {
    assert.match(e.sha256, /^[0-9a-f]{64}$/);
    assert.ok(e.bytes > 5000);
  }

  const robots = fs.readFileSync(path.join(webDir, "robots.txt"), "utf8");
  assert.match(robots, /Sitemap:\s*https:\/\/ekovoz\.github\.io\/sitemap_index\.xml/);
  const sitemap = fs.readFileSync(path.join(webDir, "sitemap.xml"), "utf8");
  assert.match(sitemap, /xhtml:link rel="alternate" hreflang="ar"/);
});

test("S_C77C_01_02_archive_mirror_link_native_enrichment_and_hub_diaspora_zips", () => {
  const pdfRoot = path.join(webDir, "pdf");
  const arHtml = fs.readFileSync(path.join(pdfRoot, "ar", "index.html"), "utf8");
  const myaHtml = fs.readFileSync(path.join(pdfRoot, "mya", "index.html"), "utf8");
  assert.match(arHtml, /href="https:\/\/archive\.org\/download\/ekovoz-open-bible-john-simplex-24\/ekovoz_jhn_ar_simplex\.pdf"/);
  assert.match(myaHtml, /href="https:\/\/archive\.org\/download\/ekovoz-open-bible-john-simplex-24\/ekovoz_jhn_mya_simplex\.pdf"/);
  assert.ok(Buffer.byteLength(arHtml, "utf8") <= 12288, "ar/index.html <= 12,288 B");
  assert.ok(Buffer.byteLength(myaHtml, "utf8") <= 12288, "mya/index.html <= 12,288 B");
  const hubHtml = fs.readFileSync(path.join(pdfRoot, "index.html"), "utf8");
  assert.match(hubHtml, /Paquetes Portátiles para Compartir Offline \/ Diáspora/);
  assert.match(hubHtml, /ekovoz_jhn_mena_arab_fa_ur\.zip/);
});

test("S_HIG17_A10_A11_3nf_hub_search_regions_and_bidi_isolated", () => {
  const pdfRoot = path.join(webDir, "pdf");
  const hubHtml = fs.readFileSync(path.join(pdfRoot, "index.html"), "utf8");
  assert.match(hubHtml, /id="pdfIndexSearchInput"/);
  assert.match(hubHtml, /id="pdfFeaturedAccess"/);
  assert.match(hubHtml, /id="pdfAllRegionsDirectory"/);
  const regMatches = [...hubHtml.matchAll(/<details class="reg-group" data-region-id="(\d+)"/g)].map((m) => Number(m[1]));
  assert.ok(regMatches.length >= 11 && regMatches.includes(1) && regMatches.includes(12), `Expected populated region groups 1..12 in /pdf/index.html, got ${regMatches.join(",")}`);
  const oceaniaMatch = hubHtml.match(/<details class="reg-group" data-region-id="12"[\s\S]*?<\/details>/);
  assert.ok(oceaniaMatch, "Oceania region block (data-region-id=12) must exist");
  for (const nonOceania of ["pol", "hun", "ukr", "tel", "tam"]) {
    assert.equal(oceaniaMatch[0].includes(`./${nonOceania}/`), false, `Non-Oceania ${nonOceania} leaked into region 12`);
  }
  const specLinks = hubHtml.match(/href="\.\/[^/]+\/"/g) || [];
  assert.ok(specLinks.length >= 260, `Expected >= 260 SEO language links in /pdf/index.html, got ${specLinks.length}`);
  assert.doesNotMatch(hubHtml, /242 Editions/);

  const arHtml = fs.readFileSync(path.join(pdfRoot, "ar", "index.html"), "utf8");
  assert.match(arHtml, /<bdi dir="ltr">/);
  assert.doesNotMatch(arHtml, /[\u202A-\u202E\u2066-\u2069]/);
  assert.match(arHtml, /\.tags a,\.tags span\{min-height:48px;min-width:48px;display:inline-flex/);
  for (const movedSlug of ["pol", "hun", "ukr", "tel", "tam"]) {
    const html = fs.readFileSync(path.join(pdfRoot, movedSlug, "index.html"), "utf8");
    assert.match(html, /min-height:48px/);
  }
});

test("S_SEO2_hub_hreflang_clean_sitemap_hat_vehicular_and_uncut_verses", () => {
  const hubHtml = fs.readFileSync(path.join(webDir, "pdf", "index.html"), "utf8");
  assert.match(hubHtml, /<link rel="alternate" hreflang="x-default" href="https:\/\/ekovoz\.github\.io\/pdf\/">/);
  assert.match(hubHtml, /<link rel="alternate" hreflang="es" href="https:\/\/ekovoz\.github\.io\/pdf\/es\/">/);
  assert.match(hubHtml, /<section id="pdfFeaturedAccess"/);
  assert.match(hubHtml, /href="\.\.\/evangelios\/es\/"/);
  assert.match(hubHtml, /href="\.\.\/felices\/es\/"/);

  const sitemap = fs.readFileSync(path.join(webDir, "sitemap.xml"), "utf8");
  assert.equal(sitemap.includes("/llms.txt"), false, "sitemap.xml must not include /llms.txt");
  assert.equal(sitemap.includes("/llms/biblia.md"), false, "sitemap.xml must not include /llms/biblia.md");
  assert.equal(sitemap.includes("?lang="), false, "sitemap.xml must not contain ?lang= URLs");

  const hatHtml = fs.readFileSync(path.join(webDir, "pdf", "hat", "index.html"), "utf8");
  assert.match(hatHtml, /Haitian Creole/);
  assert.match(hatHtml, /(?:[?&]|&amp;)ui=fr(?:&|&amp;)lang=hat/);
  assert.match(hatHtml, /(?:[?&]|&amp;)bridge=fr/);

  const esHtml = fs.readFileSync(path.join(webDir, "pdf", "es", "index.html"), "utf8");
  assert.match(esHtml, /no se pierda, pero tenga vida eterna/);

  for (const workPath of [
    "evangelios/index.html",
    "evangelios/es/index.html",
    "evangelios/en/index.html",
    "felices/index.html",
    "felices/es/index.html",
    "felices/en/index.html",
  ]) {
    const raw = fs.readFileSync(path.join(webDir, workPath), "utf8");
    const plain = raw.replace(/<style[\s\S]*?<\/style>/g, " ").replace(/<script[\s\S]*?<\/script>/g, " ").replace(/<[^>]+>/g, " ");
    const words = plain.trim().split(/\s+/).filter(Boolean);
    assert.ok(words.length >= 200, `${workPath} must have >= 200 words of crawlable prose, got ${words.length}`);
    assert.match(raw, /\/pdf\//);
  }
});

test("S_CLIR_BCP47_01_diglossic_bcp47_star_bridge_hub_spokes_and_decimal_budget", () => {
  const hatHtml = fs.readFileSync(path.join(webDir, "pdf", "hat", "index.html"), "utf8");
  assert.match(hatHtml, /^<!DOCTYPE html>\s*<html lang="ht" dir="ltr">/);
  assert.match(hatHtml, /<h1>Kreyòl ayisyen · Créole haïtien · Haitian Creole \(ht\/hat\)<\/h1>/);
  assert.match(hatHtml, /Bib la/);
  assert.match(hatHtml, /Jean 3:16/);
  assert.equal(hatHtml.includes(">JHN.3.16<"), false);

  const polHtml = fs.readFileSync(path.join(webDir, "pdf", "pol", "index.html"), "utf8");
  assert.match(polHtml, /^<!DOCTYPE html>\s*<html lang="pl" dir="ltr">/);
  assert.match(polHtml, /<h1>Polski · Polish \(pl\/pol\)<\/h1>/);
  assert.match(polHtml, /data-osis="JHN\.3\.16"/);

  const stpHtml = fs.readFileSync(path.join(webDir, "pdf", "stp", "index.html"), "utf8");
  assert.match(stpHtml, /^<!DOCTYPE html>\s*<html lang="es" dir="ltr">/);
  assert.match(stpHtml, /<blockquote class="qt" lang="stp" dir="ltr" data-osis="JHN\.3\.16">/);
  assert.match(stpHtml, /Juan 3:16/);
  assert.match(stpHtml, /"inLanguage":\["stp","es"\]/);
  assert.match(stpHtml, /"Tepehuano del Sur"/);
  assert.match(stpHtml, /"isRelatedTo":\{"@id":"https:\/\/ekovoz\.github\.io\/pdf\/es\/#doc"\}/);
  assert.match(stpHtml, /"translationOfWork":\{"@id":"https:\/\/ekovoz\.github\.io\/pdf\/es\/#book"\}/);

  const esHtml = fs.readFileSync(path.join(webDir, "pdf", "es", "index.html"), "utf8");
  const esTitle = (esHtml.match(/<title>([\s\S]*?)<\/title>/) || ["", ""])[1];
  assert.equal(esTitle.includes("Estados Unidos"), false, "/pdf/es/ <title> must not force Estados Unidos");
  assert.equal(esHtml.includes("(Dual-Anchor)"), false, "/pdf/es/ must not leak (Dual-Anchor)");
  assert.match(esHtml, /<details class="reg-group" id="hubSpokes" open>/);

  const arHtml = fs.readFileSync(path.join(webDir, "pdf", "ar", "index.html"), "utf8");
  const arTitle = (arHtml.match(/<title>([\s\S]*?)<\/title>/) || ["", ""])[1];
  assert.equal(arTitle.includes("Sudan"), false, "/pdf/ar/ <title> must not force Sudan");
  assert.match(arHtml, /Arabic \(ar\)/);

  for (const hub of ["es", "fr"]) {
    const hubHtml = fs.readFileSync(path.join(webDir, "pdf", hub, "index.html"), "utf8");
    assert.match(hubHtml, /<details class="reg-group" id="hubSpokes" open>/, `/pdf/${hub}/ must embed open Hub->Spokes nav`);
  }

  for (const rtlSlug of ["ar", "uig", "ckb", "mey"]) {
    const rtlHtml = fs.readFileSync(path.join(webDir, "pdf", rtlSlug, "index.html"), "utf8");
    assert.match(rtlHtml, /dir="rtl"/, `${rtlSlug} must preserve dir="rtl"`);
  }

  const sitemap = fs.readFileSync(path.join(webDir, "sitemap.xml"), "utf8");
  assert.equal(sitemap.includes("<changefreq>"), false);
  assert.equal(sitemap.includes("<priority>"), false);
  assert.match(sitemap, /<xhtml:link rel="alternate" hreflang="ht" href="https:\/\/ekovoz\.github\.io\/pdf\/hat\/" \/>/);
  const stpUrlBlock = sitemap.split("<url>").find((b) => b.includes("/pdf/stp/</loc>")) || "";
  assert.equal(stpUrlBlock.includes("xhtml:link"), false, "Class C stp must not receive hreflang alternates");

  const robots = fs.readFileSync(path.join(webDir, "robots.txt"), "utf8");
  assert.match(robots, /Sitemap:\s*https:\/\/ekovoz\.github\.io\/sitemap\.xml/);

  let totalWebBytes = 0;
  const walkBytes = (dir) => {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, ent.name);
      if (ent.isDirectory()) walkBytes(full);
      else totalWebBytes += fs.statSync(full).size;
    }
  };
  walkBytes(webDir);
  assert.ok(totalWebBytes <= 30_000_000, `web/ (${totalWebBytes} B) exceeds 30,000,000 B decimal ceiling`);
  assert.equal(fs.existsSync(path.join(webDir, ".ortho")), false, "web/.ortho orphan cache must not exist");
});

