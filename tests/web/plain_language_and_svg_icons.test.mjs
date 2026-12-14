import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE-OPT-B13: svg_icons.js <= 140 LOC, <= 1228 B Gzip-9, emits aria-hidden SVG strokes", async () => {
  const iconPath = path.join(REPO_ROOT, "web/mostrador/svg_icons.js");
  assert.ok(fs.existsSync(iconPath), "Missing web/mostrador/svg_icons.js");
  const raw = fs.readFileSync(iconPath, "utf8");
  const loc = raw.split(/\r?\n/).length;
  const gz = gzipSync(Buffer.from(raw, "utf8"), { level: 9 }).length;
  assert.ok(loc <= 140, `svg_icons.js LOC=${loc} must be <= 140`);
  assert.ok(gz <= 1228, `svg_icons.js gzip-9=${gz} B must be <= 1228 B`);

  const { svgIcon } = await import("../../web/mostrador/svg_icons.js");
  const out = svgIcon("book");
  assert.match(out, /aria-hidden="true"/);
  assert.match(out, /stroke-width="1\.5"/);
  assert.match(svgIcon("check", { filled: true }), /fill="currentColor"/);
});

test("SLICE-OPT-B12 & B14: Non-contradictory vault counter & 24-locale i18n parity without chrome emojis", async () => {
  const { renderVaultStorageManagerHtml } = await import("../../web/mostrador/vault_manager_panel.js");
  const esVaultHtml = renderVaultStorageManagerHtml({ storedPacks: [], quota: { usageBytes: 0, quotaBytes: 0, usagePct: 0 }, activeLang: "es", uiLocale: "es" });
  const enVaultHtml = renderVaultStorageManagerHtml({ storedPacks: [], quota: { usageBytes: 0, quotaBytes: 0, usagePct: 0 }, activeLang: "en", uiLocale: "en" });
  assert.match(esVaultHtml, /Biblias completas: 0 · Capítulos en caché: 0 · En catálogo: 38/);
  assert.doesNotMatch(esVaultHtml, /0 de \d+ Biblias listas|En este dispositivo: 0/);
  assert.match(enVaultHtml, /Complete Bibles: 0 · Cached chapters: 0 · In catalog: 38/);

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
  }
  assert.doesNotMatch(esJson.messages["dose.1.title"], /Dosis 1/i);
  assert.match(esJson.messages["dose.1.title"], /Opción 1/i);
});

test("SLICE-RC-B12: ISO 24495 L1 jargon blacklist, ORDINAL_DAY/LEADER_NAME, JHN 3:16 scope, Sin conexión x1 & /datos/ zero self-link", async () => {
  const esJson = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/es.json"), "utf8"));
  const enJson = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/en.json"), "utf8"));
  assert.doesNotMatch(esJson.messages["corpus.search.placeholder"], /\bISO\b|autónimo/i);
  assert.doesNotMatch(enJson.messages["corpus.search.placeholder"], /\bISO\b|autonym/i);

  const contourSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/print_page_contour_preview.js"), "utf8");
  assert.doesNotMatch(contourSrc, /sha256:\$\{/);
  const workPrintSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/print_work_and_photocopy.js"), "utf8");
  assert.doesNotMatch(workPrintSrc, /Opciones de Biblia \(ancla\)/);

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.doesNotMatch(indexHtml, /id="btnShareSubtabOffline"|id="btnJumpToOfflineFromShare"|id="shareHarelSubtabsBar"/);
  assert.match(indexHtml, /id="bibleOfflineLibrarySheet"[^>]*data-sheet="offline"/);

  const vaultSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/vault_manager_panel.js"), "utf8");
  assert.doesNotMatch(vaultSrc, /Bajar \$\{isMatrix|LRU:/);

  const datosHtml = fs.readFileSync(path.join(REPO_ROOT, "web/datos/index.html"), "utf8");
  const datosJs = fs.readFileSync(path.join(REPO_ROOT, "web/datos/datos.js"), "utf8");
  const authLabSrc = fs.readFileSync(path.join(REPO_ROOT, "web/datos/authenticity_lab.js"), "utf8");
  assert.doesNotMatch(`${datosHtml}\n${datosJs}\n${authLabSrc}`, /href=["']datos\//);

  const { formatFormulaicTemplateCopy } = await import("../../web/mostrador/human_labels.js");
  const tplOut = formatFormulaicTemplateCopy(
    { category: "theophany", parameterized_skeleton: "En el {ORDINAL_DAY} habló a {LEADER_NAME}" },
    "es",
  );
  assert.doesNotMatch(tplOut.skeletonText, /ordinal day|leader name|\{ORDINAL_DAY\}|\{LEADER_NAME\}/i);

  const { renderFormulaicParallelsCardHtml } = await import("../../web/mostrador/study_onomasticon_and_ubs.js");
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
