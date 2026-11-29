import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { renderVerifiedCorpusPillsHtml } from "../../web/mostrador/polyglot_picker_view.js";
import {
  computeCatalogMetrics,
  formatCanonLabel,
  resolvePdfLandingHref,
} from "../../web/mostrador/catalog_counts_ssot.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE_R13_11_15: corpora_registry, packs_manifest, web/pdf/<lang>/index.html y sitemap.xml mantienen paridad sin Tier 4 doorway", () => {
  const manifest = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "packs/packs_manifest.json"), "utf8"));
  const dm = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/downloads_manifest.json"), "utf8"));
  const fm = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/fonts_zst_manifest.json"), "utf8"));
  const packLangs = manifest.packs.map((p) => String(p.lang)).sort();
  assert.ok(packLangs.length >= 38, `Se esperaban >= 38 packs en packs_manifest.json, encontrados: ${packLangs.length}`);

  const ssotMetrics = computeCatalogMetrics({ packsManifest: manifest, downloadsManifest: dm, fontsManifest: fm });
  assert.equal(ssotMetrics.totalPacks, packLangs.length);
  assert.equal(ssotMetrics.fontsCount, 34);
  assert.equal(formatCanonLabel("Canon español (66 libros)", "es"), "Canon: Español (66 libros)");
  assert.equal(resolvePdfLandingHref("es"), "pdf/es/");

  const registryToml = fs.readFileSync(path.join(REPO_ROOT, "obras/biblia/corpora_registry.toml"), "utf8");
  assert.doesNotMatch(registryToml, /spdx_license\s*=\s*"[^"]*-ND/i, "corpora_registry.toml no puede contener licencias -ND");
  assert.ok(!packLangs.includes("epo"), "epo no debe figurar en packs_manifest.json");
  assert.ok(!packLangs.includes("ces") && !packLangs.includes("ron"), "Ediciones archaic_hold (ces1613, ron1924) deben permanecer fuera de packs activos hasta existir edición moderna 0-ND");

  const pdfRoot = path.join(REPO_ROOT, "web/pdf");
  const pdfDirs = fs
    .readdirSync(pdfRoot, { withFileTypes: true })
    .filter((d) => d.isDirectory())
    .map((d) => d.name)
    .sort();
  if (packLangs.length <= 50) {
    assert.deepEqual(pdfDirs, packLangs, "Solo deben existir directorios web/pdf/<lang>/ para packs verificados (0 Tier 4 doorway)");
  } else {
    assert.ok(pdfDirs.length <= 50, `Top static PDF landings <= 50, got ${pdfDirs.length}`);
    assert.ok(fs.existsSync(path.join(pdfRoot, "index.html")), "Falta fallback dinámico web/pdf/index.html cuando packs > 50");
  }

  const sitemapXml = fs.readFileSync(path.join(REPO_ROOT, "web/sitemap.xml"), "utf8");
  for (const lang of pdfDirs) {
    const htmlPath = path.join(pdfRoot, lang, "index.html");
    assert.ok(fs.existsSync(htmlPath), `Falta ${htmlPath}`);
    const stat = fs.statSync(htmlPath);
    assert.ok(stat.size > 200 && stat.size < 4096, `web/pdf/${lang}/index.html debe medir < 4,096 B, midió ${stat.size}`);
    const html = fs.readFileSync(htmlPath, "utf8");
    assert.match(html, /DigitalDocument/);
    assert.ok(html.includes(`/?work=biblia&ui=${lang}&lang=${lang}`));
    assert.ok(sitemapXml.includes(`https://ekovoz.github.io/pdf/${lang}/`), `sitemap.xml debe incluir /pdf/${lang}/`);
  }
  assert.doesNotMatch(sitemapXml, /\/pdf\/(?:tlh|qaa)\//, "Lenguas Tier 4 no deben tener página /pdf/");

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const gridMatch = indexHtml.match(/id="bibleVerifiedCorpusPills"[\s\S]*?<\/div>/);
  assert.ok(gridMatch, "#bibleVerifiedCorpusPills must exist");
  const ssrPillMatches = gridMatch[0].match(/data-corpus-lang="/g) || [];
  assert.ok(ssrPillMatches.length >= 5, "#bibleVerifiedCorpusPills debe conservar >= 5 píldoras semilla SSR");
  assert.doesNotMatch(gridMatch[0], /id="quickLangEs1909"/);

  const dynHtml = renderVerifiedCorpusPillsHtml(manifest.packs, { activeLang: "es", activeTier: "all" });
  const dynPills = dynHtml.match(/data-corpus-lang="/g) || [];
  assert.equal(dynPills.length, packLangs.length, "Renderizado dinámico multi-Tier debe proyectar 100% de packs_manifest.json");
  const tier3Html = renderVerifiedCorpusPillsHtml(manifest.packs, { activeTier: "3" });
  assert.match(tier3Html, /data-corpus-lang="arp"/);
  assert.match(dynHtml, /Українська/);
  assert.doesNotMatch(dynHtml, />\s*UKR\s*<\/span>\s*<bdi[^>]*>\s*UKR\s*<\/bdi>/i);
  assert.match(dynHtml, /Adang/);
  const tooltipHtml = renderVerifiedCorpusPillsHtml([
    { lang: "ar", tier: 1, autonym: "العربية", translationName: "Ketab El Hayat", publicationYear: 2012, spdxLicense: "CC-BY-SA-4.0" },
    { lang: "ces", tier: 1, autonym: "Čeština", status: "archaic_hold", readingRegister: "archaic_hold" },
  ]);
  assert.match(tooltipHtml, /Ketab El Hayat \(2012\) · CC-BY-SA-4\.0/);
  assert.doesNotMatch(tooltipHtml, /data-corpus-lang="ces"/);
  const packsUkrBooksPath = path.join(REPO_ROOT, "packs/book_names/ukr.json");
  const webUkrBooksPath = path.join(REPO_ROOT, "web/data/book_names/ukr.json");
  const ukrBooksPath = fs.existsSync(packsUkrBooksPath) ? packsUkrBooksPath : webUkrBooksPath;
  if (fs.existsSync(ukrBooksPath)) {
    const ukrBooks = JSON.parse(fs.readFileSync(ukrBooksPath, "utf8"));
    assert.equal(ukrBooks.name_source, "usfm_toc2");
    const gen = ukrBooks.books?.find((b) => b.code === "GEN");
    assert.ok(gen && gen.name && gen.name !== "Génesis", `Expected native Ukrainian GEN name, got ${gen?.name}`);
  }
});
