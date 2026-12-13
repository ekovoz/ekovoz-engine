import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { createDataLayer } from "../../web/mostrador/data_layer.js";
import { formatReadableCitation, resolveFelicesPlateCoord } from "../../web/mostrador/evangelios.js";
import { renderPhilologyRosettaInspectorHtml } from "../../web/mostrador/estudio.js";
import { renderCensusCard } from "../../web/datos/datos.js";
import { renderVaultStorageManagerHtml } from "../../web/mostrador/vault_manager_panel.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT_DIR = path.resolve(__dirname, "../..");
const WEB_DIR = path.join(ROOT_DIR, "web");
const MOSTRADOR_DIR = path.join(WEB_DIR, "mostrador");

function countLines(filePath) {
  return fs.readFileSync(filePath, "utf8").split(/\r?\n/).length;
}

function getDirTotalBytes(dirPath) {
  let total = 0;
  for (const entry of fs.readdirSync(dirPath, { withFileTypes: true })) {
    const full = path.join(dirPath, entry.name);
    if (entry.isDirectory()) total += getDirTotalBytes(full);
    else total += fs.statSync(full).size;
  }
  return total;
}

test("SLICE_R4_17_ssot_zero_hidden_zero_inline_styles_and_zero_erg20_leaks", async () => {
  const workshopSrc = fs.readFileSync(path.join(MOSTRADOR_DIR, "drawer_workshop.js"), "utf8");
  const shareSrc = fs.readFileSync(path.join(MOSTRADOR_DIR, "drawer_share.js"), "utf8");
  assert.equal(/\.\s*hidden\s*=/.test(workshopSrc), false, "drawer_workshop.js must have 0 .hidden = mutations");
  assert.equal(/\.\s*hidden\s*=/.test(shareSrc), false, "drawer_share.js must have 0 .hidden = mutations");

  const jsFiles = [
    path.join(WEB_DIR, "mostrador.js"),
    ...fs
      .readdirSync(MOSTRADOR_DIR)
      .filter((f) => f.endsWith(".js"))
      .map((f) => path.join(MOSTRADOR_DIR, f)),
  ];
  for (const file of jsFiles) {
    const nonCommentLines = fs
      .readFileSync(file, "utf8")
      .split(/\r?\n/)
      .filter((l) => !/^\s*\/\//.test(l));
    assert.equal(
      nonCommentLines.some((l) => /\bstyle="/.test(l)),
      false,
      `${path.relative(ROOT_DIR, file)} must contain 0 inline style="..." attributes`,
    );
  }

  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(indexHtml, /Dispensador\s+B[íi]blico\s+Pol[íi]glota/i);
  assert.doesNotMatch(
    indexHtml,
    /<h1[^>]*id="workTitle"[^>]*>\s*The\s+Blessed/i,
    "web/index.html default static h1 must match lang=es",
  );
  assert.match(
    indexHtml,
    /<meta\s+name="description"[\s\S]*?imprimir/i,
    "web/index.html meta description must highlight print-first value",
  );

  const i18nFiles = fs.readdirSync(path.join(WEB_DIR, "i18n")).filter((f) => f.endsWith(".json") && f !== "index.json");
  assert.equal(i18nFiles.length, 24);
  for (const file of i18nFiles) {
    const raw = fs.readFileSync(path.join(WEB_DIR, "i18n", file), "utf8");
    assert.doesNotMatch(raw, /Dispensador\s+B[íi]blico|Polyglot\s+Bible\s+Dispenser/i, `${file} must not leak Dispensador/Dispenser`);
  }

  const i18nSrc = fs.readFileSync(path.join(MOSTRADOR_DIR, "i18n.js"), "utf8");
  assert.doesNotMatch(i18nSrc, /μ=80\.6|ΔAoA/);

  const leakRe = /ekovoz_vault_v2|ekovoz_fonts_bundle_v1|annotation_index_report\.json|blind_calibration_report\.json|LXX_VG_MT|root_notes_stp\.json/;
  const visibleRosetta = renderPhilologyRosettaInspectorHtml([], { book: "GEN", chapter: 1, verse: 1, uiLocale: "es" }).replace(/<[^>]+>/g, " ");
  const visibleVault = renderVaultStorageManagerHtml({ uiLocale: "es" }).replace(/<[^>]+>/g, " ");
  const visibleWorkshop = renderCensusCard().replace(/<[^>]+>/g, " ");
  for (const [label, txt] of [
    ["rosetta", visibleRosetta],
    ["vault", visibleVault],
    ["workshop", visibleWorkshop],
  ]) {
    assert.doesNotMatch(txt, leakRe, `INV-ERG-20 leak found in ${label}`);
  }
});

test("SLICE_R4_17_physical_budgets_onomasticon_3657_felices_plate_and_readable_citation", async () => {
  assert.ok(fs.statSync(path.join(WEB_DIR, "mostrador.css")).size < 65000, "mostrador.css must be < 65,000 B");
  assert.ok(countLines(path.join(WEB_DIR, "mostrador.js")) < 1200, "mostrador.js must be < 1,200 LOC");
  assert.ok(fs.statSync(path.join(WEB_DIR, "i18n_ui.js")).size < 12000, "i18n_ui.js must be < 12,000 B");
  assert.ok(fs.statSync(path.join(ROOT_DIR, "obras", "biblia", "BIBLIA_V2.md")).size <= 25600, "BIBLIA_V2.md must be <= 25,600 B");
  assert.ok(getDirTotalBytes(WEB_DIR) < 30000000, "web/ total must be < 30,000,000 B");

  const ssotMod = await import("../../web/mostrador/catalog_counts_ssot.js");
  assert.equal(ssotMod.SEED_PACKS_FALLBACK_COUNT, 262, "SLICE-H17A-05: SSOT pack count must be 262");
  const indexRaw = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(indexRaw, /263 ediciones|PDFs \(263\)|263 Biblias/i, "SLICE-H17A-06: zero stale 263 literals in index.html");

  const dl = createDataLayer({
    source: {
      async getJson(rel) {
        return JSON.parse(fs.readFileSync(path.join(WEB_DIR, rel), "utf8"));
      },
      async getBytes(rel) {
        return new Uint8Array(fs.readFileSync(path.join(WEB_DIR, rel)));
      },
    },
  });
  const catalog = await dl.loadOnomasticonCatalog();
  assert.equal(catalog.total_count, 3657);
  assert.equal(catalog.entries.length, 3657);

  assert.equal(resolveFelicesPlateCoord("MAT", 5, 1, 1, { explicitPlateRequested: true }), 1);
  assert.equal(resolveFelicesPlateCoord("MAT", 5, 1, 24), 25);
  assert.equal(formatReadableCitation("MC 1:16-20", "es"), "Marcos 1:16–20");
});
