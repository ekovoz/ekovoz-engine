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
import { renderMasterCensusBoardSectionHtml } from "../../web/datos/authenticity_lab.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE_R13_11_15: corpora_registry, packs_manifest, web/pdf/<lang>/index.html y sitemap.xml mantienen paridad sin Tier 4 doorway", async () => {
  const manifest = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "packs/packs_manifest.json"), "utf8"));
  const slimCatalog = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/offline_packs_catalog.json"), "utf8"));
  assert.ok(!fs.existsSync(path.join(REPO_ROOT, "web/data/packs/packs_manifest.json")), "D2-RC/HRV2: web/data/packs/packs_manifest.json duplicado debe permanecer eliminado");
  const dm = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/downloads_manifest.json"), "utf8"));
  const fm = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/fonts_zst_manifest.json"), "utf8"));
  const packLangs = manifest.packs.map((p) => String(p.lang)).sort();
  assert.equal((slimCatalog.packs || []).length, packLangs.length, "offline_packs_catalog.json debe reflejar 1:1 packs_manifest.json");
  assert.ok(packLangs.length >= 38, `Se esperaban >= 38 packs en packs_manifest.json, encontrados: ${packLangs.length}`);

  const ssotMetrics = computeCatalogMetrics({ packsManifest: manifest, downloadsManifest: dm, fontsManifest: fm });
  assert.equal(ssotMetrics.totalPacks, packLangs.length);
  assert.equal(ssotMetrics.fontsCount, 34);
  assert.equal(formatCanonLabel("Canon español (66 libros)", "es"), "Canon: Español (66 libros)");
  assert.equal(resolvePdfLandingHref("es"), "pdf/es/");

  const registryToml = fs.readFileSync(path.join(REPO_ROOT, "obras/biblia/corpora_registry.toml"), "utf8");
  assert.doesNotMatch(registryToml, /spdx_license\s*=\s*"[^"]*-ND/i, "corpora_registry.toml no puede contener licencias -ND");
  assert.ok(!packLangs.includes("epo"), "epo no debe figurar en packs_manifest.json");
  assert.ok(packLangs.includes("ces") && !packLangs.includes("ces1613") && !packLangs.includes("ron"), "Ediciones archaic_hold (ces1613, ron1924) deben quedar fuera de packs activos; ces moderno (ces_bib 0-ND) sustituye a ces1613");

  const pdfRoot = path.join(REPO_ROOT, "web/pdf");
  const pdfDirs = fs
    .readdirSync(pdfRoot, { withFileTypes: true })
    .filter((d) => d.isDirectory())
    .map((d) => d.name)
    .sort();
  assert.deepEqual(
    pdfDirs,
    packLangs,
    "D3-SEO: web/pdf/<lang>/ debe cubrir 100% de packs_manifest.json sin huérfanos ni Tier 4",
  );
  assert.ok(fs.existsSync(path.join(pdfRoot, "index.html")), "Falta hub estático web/pdf/index.html");
  assert.ok(!fs.existsSync(path.join(REPO_ROOT, "web/sitemap_biblia.xml")), "D8-SEO: web/sitemap_biblia.xml (7,164 URLs fantasma) debe permanecer purgado");

  const canonicalOrigin = fs.existsSync(path.join(REPO_ROOT, "web/CNAME"))
    ? `https://${fs.readFileSync(path.join(REPO_ROOT, "web/CNAME"), "utf8").trim().replace(/^https?:\/\//, "").replace(/\/+$/, "")}`
    : "https://ekovoz.github.io";
  const sitemapXml = fs.readFileSync(path.join(REPO_ROOT, "web/sitemap.xml"), "utf8");
  if (!fs.existsSync(path.join(REPO_ROOT, "web/CNAME"))) {
    assert.doesNotMatch(sitemapXml, /ekovoz\.org/, "D2-SEO: sitemap.xml no debe citar ekovoz.org sin web/CNAME");
  }
  const hubHtml = fs.readFileSync(path.join(pdfRoot, "index.html"), "utf8");
  for (const lang of pdfDirs) {
    const htmlPath = path.join(pdfRoot, lang, "index.html");
    assert.ok(fs.existsSync(htmlPath), `Falta ${htmlPath}`);
    const stat = fs.statSync(htmlPath);
    assert.ok(stat.size > 400 && stat.size <= 12288, `web/pdf/${lang}/index.html debe medir <= 12 KB, midió ${stat.size}`);
    const html = fs.readFileSync(htmlPath, "utf8");
    assert.match(html, /DigitalDocument/);
    assert.match(html, /<blockquote/);
    assert.match(html, /property="og:title"/);
    assert.ok(
      html.includes(`&amp;lang=${lang}&amp;ref=`) ||
        html.includes(`&lang=${lang}&ref=`) ||
        html.includes(`&amp;lang=${lang}&amp;book=`) ||
        html.includes(`&lang=${lang}&book=`),
      `web/pdf/${lang}/index.html debe incluir deep-link con ref/book válido`,
    );
    assert.ok(hubHtml.includes(`./${lang}/`), `Hub web/pdf/index.html debe enlazar ./${lang}/`);
    assert.ok(sitemapXml.includes(`${canonicalOrigin}/pdf/${lang}/`), `sitemap.xml debe incluir /pdf/${lang}/`);
  }
  assert.doesNotMatch(sitemapXml, /\/pdf\/(?:tlh|qaa)\//, "Lenguas Tier 4 no deben tener página /pdf/");

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const gridMatch = indexHtml.match(/id="bibleVerifiedCorpusPills"[\s\S]*?<\/div>/);
  assert.ok(gridMatch, "#bibleVerifiedCorpusPills must exist");
  const ssrPillMatches = gridMatch[0].match(/data-corpus-lang="/g) || [];
  assert.ok(ssrPillMatches.length >= 5, "#bibleVerifiedCorpusPills debe conservar >= 5 píldoras semilla SSR");
  assert.doesNotMatch(gridMatch[0], /id="quickLangEs1909"/);

  const defaultWindowHtml = renderVerifiedCorpusPillsHtml(manifest.packs, { activeLang: "es", activeTier: "all" });
  const defaultPills = defaultWindowHtml.match(/data-corpus-lang="/g) || [];
  assert.ok(defaultPills.length <= 12, `L1 default pill window must render <= 12 pills, got ${defaultPills.length}`);

  const dynHtml = renderVerifiedCorpusPillsHtml(manifest.packs, { activeLang: "es", activeTier: "all", limit: 0 });
  const dynPills = dynHtml.match(/data-corpus-lang="/g) || [];
  assert.equal(dynPills.length, packLangs.length, "Renderizado dinámico multi-Tier con limit:0 debe proyectar 100% de packs_manifest.json");
  const tier3Html = renderVerifiedCorpusPillsHtml(manifest.packs, { activeTier: "3", limit: 0 });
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

  const hrvBoardHtml = renderMasterCensusBoardSectionHtml({
    total_living_languages: 7164,
    tier_completeness: {
      copr_audit_coverage_pct: 75.5,
      pct_world_canon_equivalent_l1: 68.42,
      tiers: [
        { tier: "T1", active_count: 50, pct_open_capture: 60.0, pct_intracanon_human_verses: 100.0, pct_world_l1: 66.5 },
      ],
      hrv_waterfall: {
        pct_world_canon_equivalent_l1: 68.42,
        top_bottlenecks: [{ lang_code: "npi", tier: 1, lane: "hygiene", l1_speakers: 16_000_000 }],
      },
    },
  }, "es");
  assert.match(hrvBoardHtml, /66\.50% L1/);
  assert.match(hrvBoardHtml, /Equiv\. Canon L1: 68\.42%/);
  assert.match(hrvBoardHtml, /npi \(T1 · hygiene · 16\.0M L1\)/);
  const hrvBoardEn = renderMasterCensusBoardSectionHtml({
    total_living_languages: 7164,
    tier_completeness: {
      tiers: [{ tier: "T1", active_count: 50, pct_open_capture: 60.0, pct_intracanon_human_verses: 100.0, pct_world_l1: 66.5 }],
      hrv_waterfall: { pct_world_canon_equivalent_l1: 68.42, top_bottlenecks: [{ lang_code: "asm", tier: 1, lane: "zstd_bound", l1_speakers: 15_000_000 }] },
    },
  }, "en");
  assert.match(hrvBoardEn, /Canon Eq\. L1: 68\.42%/);
  assert.match(hrvBoardEn, /Top HRV Bottlenecks/);

  const { resolveDatosContextFromSearch } = await import("../../web/datos/datos.js");
  const ctx = resolveDatosContextFromSearch("?lang=stp&territory=MX", "es");
  assert.equal(ctx.lang, "stp");
  assert.equal(ctx.territory, "MX");
  assert.equal(ctx.backHref, "../?ui=es&lang=stp");
});
