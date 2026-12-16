import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";
import { createEkovozDevServer } from "../../scripts/dev_server.mjs";
import { buildZeroTyping3LayerFunnel, indexRegionShards } from "../../web/mostrador/lang_funnel.js";
import { formatActiveCorpusBadgeText } from "../../web/mostrador/bridge_and_chapter.js";
import { HAREL_STUDY_SUBTABS } from "../../web/mostrador/drawer_study.js";
import { renderCompactPdfPortalsSelectHtml } from "../../web/mostrador/print_guide_and_imposition.js";

const TEST_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(TEST_DIR, "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

function walkFiles(dirPath, predicate = () => true) {
  const out = [];
  if (!fs.existsSync(dirPath)) return out;
  for (const entry of fs.readdirSync(dirPath, { withFileTypes: true })) {
    const full = path.join(dirPath, entry.name);
    if (entry.isDirectory()) out.push(...walkFiles(full, predicate));
    else if (predicate(full)) out.push(full);
  }
  return out;
}

function readUtf8(relPath) {
  return fs.readFileSync(path.join(REPO_ROOT, relPath), "utf8");
}

test("Oracle 1 (Layout 360px & Scroll Unica): sin doble scroll, sin clip movil, <= 12288 B gz9 y 0 !important", () => {
  const srcCss = readUtf8("styles/chrome_and_reading.src.css");
  const distCss = readUtf8("web/mostrador.css");

  assert.doesNotMatch(
    srcCss,
    /\.bible-verse-viewport\s*\{[^}]*(?:overflow-y\s*:\s*auto|max-height\s*:\s*calc\(100dvh)/i,
    ".bible-verse-viewport no debe atrapar scroll interno",
  );
  assert.doesNotMatch(srcCss, /#evangeliosV2Host\s+\.e2aa\s*\{\s*display\s*:\s*none\s*;?\s*\}/i);
  assert.match(srcCss, /#sovereignWorkTabs,\s*\.top-bar-work-tabs\s*\{[^}]*flex:\s*1\s+1\s+100%/i);
  assert.match(srcCss, /#sovereignCorpusLangBtn\s*\{[^}]*max-width:\s*100%/i);
  assert.doesNotMatch(distCss, /!important\b/, "web/mostrador.css debe mantener 0 !important");

  const distRaw = Buffer.from(distCss, "utf8");
  const distGz9 = gzipSync(distRaw, { level: 9 });
  assert.ok(distRaw.length < 60_000, `mostrador.css raw=${distRaw.length} >= 60000`);
  assert.ok(distGz9.length <= 12_288, `mostrador.css gz9=${distGz9.length} > 12288`);

  const bridgeJs = readUtf8("web/mostrador/bridge_and_chapter.js");
  const viewportJs = readUtf8("web/mostrador/chapter_viewport_and_bridge.js");
  const stageBindingsLines = readUtf8("web/mostrador/stage_dom_bindings.js").split(/\r?\n/).length;

  assert.match(bridgeJs, /data-page-landmark/);
  assert.match(viewportJs, /scrollSelectedVerseIntoViewLazy/);
  assert.match(viewportJs, /IntersectionObserver/);
  assert.doesNotMatch(viewportJs, /\.offsetTop\s*-\s*viewport\.offsetTop/);
  assert.ok(stageBindingsLines < 1400, `stage_dom_bindings.js=${stageBindingsLines} >= 1400 LOC`);
});

test("Oracle 2 (Aislamiento L1/L2 & Proveedor Limpio): 0 fugas datos->mostrador y Merkle/Berne valido", () => {
  const datosJsFiles = walkFiles(path.join(WEB_DIR, "datos"), (f) => f.endsWith(".js"));
  assert.ok(datosJsFiles.length >= 2, "Debe existir carpeta web/datos/ con modulos JS");
  for (const file of datosJsFiles) {
    const src = fs.readFileSync(file, "utf8");
    assert.doesNotMatch(src, /from\s+["'][^"']*mostrador\//, `${path.basename(file)} no debe importar desde mostrador/`);
  }

  for (const sharedMod of [
    "web/shared/primitives.js",
    "web/shared/ekpack_codec.js",
    "web/shared/editorial_locks.js",
    "web/shared/lang_geo_core.js",
    "web/shared/typology_inspector.js",
  ]) {
    assert.ok(fs.existsSync(path.join(REPO_ROOT, sharedMod)), `Falta modulo compartido ${sharedMod}`);
  }

  const prov = JSON.parse(readUtf8("web/data/editorial_provenance.json"));
  assert.match(String(prov.web_merkle_root || ""), /^[0-9a-f]{64}$/, "web_merkle_root debe ser 64 hex");
  assert.equal(prov.berne_article_15_3?.creator_commitment_hash, null, "creator_commitment_hash sin sellar debe ser null");
  assert.equal(prov.berne_article_15_3?.status, "pending_seal");

  const l1Html = readUtf8("web/index.html");
  const l2Html = readUtf8("web/datos/index.html");
  assert.doesNotMatch(l1Html, /inputVerifyLocalEkpack|verifyEkpackOutput/);
  assert.match(l2Html, /id="datosEstudioDetails"/);

  const deployPs1 = readUtf8("deploy_web.ps1");
  assert.match(deployPs1, /"shared"/, "deploy_web.ps1 debe espejar web/shared/ en portal publico");
  for (const dir of ["mostrador", "shared", "datos", "i18n", "data", "wasm", "assets"]) {
    assert.match(deployPs1, new RegExp(`"${dir}"`), `deploy_web.ps1 debe incluir carpeta /${dir}/ de SHELL_CORE_ASSETS`);
  }
});

test("Oracle 3 (Felices 225+ & Embudo <= 12 & Evangelios sin Reintentar en frio)", () => {
  const l1Html = readUtf8("web/index.html");
  const corpusBarMatch = /id="corpusWorkLanguagesBar"[\s\S]*?<\/div>/.exec(l1Html);
  assert.ok(corpusBarMatch, "Debe existir #corpusWorkLanguagesBar");
  assert.doesNotMatch(corpusBarMatch[0], /id="quickWorkLang[A-Z]/, "No debe haber 18 chips hardcoded");

  const badge225 = formatActiveCorpusBadgeText("es", 225, "es", { activeWork: "felices" });
  assert.match(badge225, /\b225\b/);

  const realCatalog = JSON.parse(readUtf8("web/data/catalog.json"));
  const idx = indexRegionShards([], realCatalog);
  const funnel = buildZeroTyping3LayerFunnel(idx, { navigatorLanguages: ["es"], activeWork: "felices", limit: 24 });
  assert.ok(funnel.layer2WorkLanguages.length >= 6 && funnel.layer2WorkLanguages.length <= 12);

  const pickerJs = readUtf8("web/mostrador/polyglot_picker_view.js");
  assert.doesNotMatch(pickerJs, /verifiedBiblesFilterInput[^;\n]*hidden\s*=\s*state\.activeWork\s*!==\s*"biblia"/);

  const ev2Core = readUtf8("web/mostrador/evangelios_v2_core.js");
  assert.match(ev2Core, /loadReadingBtn/);
});

test("Oracle 4 (Poda L2 en Mostrar + Offline Puro R3-R5)", () => {
  const l1Html = readUtf8("web/index.html");
  assert.match(
    l1Html,
    /<details\b[^>]*id="printAdvancedOptionsDetails"[\s\S]*id="printUnified13Plus2Host"[\s\S]*id="printNaturalStagesHost"[\s\S]*id="btnPrintCssPagedMedia"[\s\S]*<\/details>/,
    "Opciones avanzadas de impresion deben vivir dentro de #printAdvancedOptionsDetails",
  );
  assert.doesNotMatch(l1Html, /\(34 fuentes\)/i);

  assert.deepEqual([...HAREL_STUDY_SUBTABS], ["words", "rosetta"]);

  const pdfPortalsHtml = renderCompactPdfPortalsSelectHtml('<a class="btn-modal-action" href="pdf/es/index.html">Español</a>', "es");
  assert.match(pdfPortalsHtml, /id="linkOpenTypoInDatos"[^>]*href="datos\/#tipografia"/);

  const esJson = JSON.parse(readUtf8("web/i18n/es.json"));
  const enJson = JSON.parse(readUtf8("web/i18n/en.json"));
  assert.ok(!String(esJson.messages["workshop.subtab.ladder"] || "").startsWith("2."));
  assert.ok(!String(enJson.messages["workshop.subtab.ladder"] || "").startsWith("2."));

  const mejorarJs = readUtf8("web/mostrador/mejorar.js");
  assert.doesNotMatch(mejorarJs, /escalera completa de 250 preguntas/);

  const drawerPrintJs = readUtf8("web/mostrador/drawer_print.js");
  const drawerShareJs = readUtf8("web/mostrador/drawer_share.js");
  assert.match(drawerPrintJs, /probeFederationShardReachabilityOnce/);
  assert.match(drawerPrintJs, /empiricalRegime[\s\S]*\["R3",\s*"R4",\s*"R5"\]/);
  assert.match(drawerShareJs, /empiricalRegime[\s\S]*resolvePackHeaderInfo/);

  const swCoreJs = readUtf8("web/mostrador/sw_routing_core.js");
  assert.doesNotMatch(swCoreJs, /diachronic_register_es\.json/);
  assert.match(swCoreJs, /ekovoz-mostrador-v85-2e1ee389/);
});

test("Oracle 5 (dev_server.mjs HTTP 200, Accept-Ranges, 206 Partial Content y 416)", async () => {
  const srv = createEkovozDevServer({ projectRoot: REPO_ROOT, port: 0 });
  const port = await srv.listen();
  try {
    const base = `http://127.0.0.1:${port}`;
    const resIndex = await fetch(`${base}/`);
    assert.equal(resIndex.status, 200);
    const indexHtml = await resIndex.text();
    assert.match(indexHtml, /gloria,\s*gloria/, "Texto canonico de Juan 1:14 debe permanecer intacto");

    const resCss = await fetch(`${base}/mostrador.css`);
    assert.equal(resCss.status, 200);
    assert.equal(resCss.headers.get("accept-ranges"), "bytes");

    const resPartial = await fetch(`${base}/mostrador.css`, { headers: { Range: "bytes=0-63" } });
    assert.equal(resPartial.status, 206);
    assert.match(resPartial.headers.get("content-range") || "", /^bytes 0-63\/\d+$/);
    const buf = new Uint8Array(await resPartial.arrayBuffer());
    assert.equal(buf.byteLength, 64);

    const res416 = await fetch(`${base}/mostrador.css`, { headers: { Range: "bytes=9999999-99999999" } });
    assert.equal(res416.status, 416);
  } finally {
    await srv.close();
  }
});

test("Oracle 6 (enunciacion.toml, ARIA 100% espanol y portales /pdf/ 12 regiones + /felices/ 225+)", () => {
  const enun = readUtf8("enunciacion.toml");
  assert.match(enun, /^schema_version\s*=\s*2/m);
  assert.match(enun, /id\s*=\s*"lector"/);
  assert.match(enun, /id\s*=\s*"datos"/);

  const l1Html = readUtf8("web/index.html");
  assert.match(l1Html, /<html[^>]*lang="es"/);
  const ariaMatches = [...l1Html.matchAll(/aria-label="([^"]+)"/g)].map((m) => m[1]);
  assert.ok(ariaMatches.length > 0, "web/index.html debe tener atributos aria-label");
  for (const label of ariaMatches) {
    assert.doesNotMatch(
      label,
      /^(?:Main navigation|Chapter|Previous|Next|Close|Search|Filter|Language|Offline|Print|Share|Study|Workshop)/i,
      `aria-label ingles encontrado en html[lang="es"]: ${label}`,
    );
  }

  const pdfIndexHtml = readUtf8("web/pdf/index.html");
  for (let regionId = 1; regionId <= 12; regionId++) {
    assert.match(pdfIndexHtml, new RegExp(`data-region-id="${regionId}"`), `Falta region ${regionId} en /pdf/index.html`);
  }
  const regionHtml = (id) => {
    const m = new RegExp(`<details[^>]*data-region-id="${id}"[^>]*>[\\s\\S]*?<\\/details>`).exec(pdfIndexHtml);
    assert.ok(m, `No se encontro bloque <details> para region ${id}`);
    return m[0];
  };
  assert.match(regionHtml(4), /href="(?:\.\/)?ydd\/"/, "ydd debe vivir en Region 4");
  assert.match(regionHtml(7), /href="(?:\.\/)?twi\/"/, "twi debe vivir en Region 7");
  assert.match(regionHtml(8), /href="(?:\.\/)?cug\/"/, "cug debe vivir en Region 8");

  const allPdfHtmlFiles = walkFiles(path.join(WEB_DIR, "pdf"), (f) => f.endsWith(".html"));
  for (const pdfFile of allPdfHtmlFiles) {
    const html = fs.readFileSync(pdfFile, "utf8");
    assert.doesNotMatch(html, /\b1 libros\b/i, `${path.relative(REPO_ROOT, pdfFile)} emite "1 libros"`);
    assert.doesNotMatch(html, /_[0-9a-f]{8}\.zip\b/i, `${path.relative(REPO_ROOT, pdfFile)} expone hash hex en ZIP`);
  }

  const felicesHtml = readUtf8("web/felices/index.html");
  assert.match(felicesHtml, /225\+/);

  const webBytes = walkFiles(WEB_DIR).reduce((acc, f) => acc + fs.statSync(f).size, 0);
  assert.ok(webBytes <= 30_000_000, `ekovoz/web=${webBytes} B excede techo de 30,000,000 B`);
});
