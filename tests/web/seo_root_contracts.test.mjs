import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

const WEB_DIR = path.resolve(import.meta.dirname, "..", "..", "web");

test("SLICE-SEO-01: root index.html uses direct sitemap.xml, valid JSON-LD target and depth-1 pillar footer links", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.match(html, /<link\s+rel="sitemap"[^>]*href="sitemap\.xml"/);
  assert.ok(
    !html.includes("dist/es/v1/mostrador/felices-es-v1-sheets.pdf"),
    "JSON-LD must not reference purged legacy PDF path (HTTP 404)"
  );
  for (const href of ['href="pdf/"', 'href="imprimir/es/"', 'href="evangelios/es/"', 'href="felices/es/"', 'href="datos/"']) {
    assert.ok(html.includes(href), `Root index.html must expose ${href} at click_depth=1`);
  }
});

test("SLICE-B09: Sniper Set /imprimir/es/ ships 13 SSR pages in sitemap.xml and keeps hubSpokes in /pdf/es/", () => {
  const slugs = [
    "salmo-23", "salmo-91", "mateo-5", "mateo-6", "juan-3", "1-corintios-13",
    "romanos-8", "proverbios-31", "salmo-121", "isaias-41", "filipenses-4", "salmo-1",
  ];
  const hubPath = path.join(WEB_DIR, "imprimir", "es", "index.html");
  assert.ok(fs.existsSync(hubPath), "missing web/imprimir/es/index.html");
  const sitemap = fs.readFileSync(path.join(WEB_DIR, "sitemap.xml"), "utf8");
  assert.ok(sitemap.includes("https://ekovoz.github.io/imprimir/es/"), "sitemap missing hub /imprimir/es/");

  let totalBytes = fs.statSync(hubPath).size;
  for (const slug of slugs) {
    const p = path.join(WEB_DIR, "imprimir", "es", slug, "index.html");
    assert.ok(fs.existsSync(p), `missing web/imprimir/es/${slug}/index.html`);
    const sz = fs.statSync(p).size;
    assert.ok(sz <= 4800, `${slug} exceeds 4,800 B (${sz} B)`);
    totalBytes += sz;
    assert.ok(
      sitemap.includes(`https://ekovoz.github.io/imprimir/es/${slug}/`),
      `sitemap missing /imprimir/es/${slug}/`,
    );
  }
  assert.ok(totalBytes <= 65000, `Sniper Set total ${totalBytes} B > 65,000 B`);

  const pdfEs = fs.readFileSync(path.join(WEB_DIR, "pdf", "es", "index.html"), "utf8");
  assert.ok(Buffer.byteLength(pdfEs, "utf8") <= 12288, "pdf/es/index.html exceeds 12,288 B");
  assert.ok(pdfEs.includes('id="hubSpokes"'), "pdf/es/index.html lost hubSpokes");
  assert.ok(pdfEs.includes("imprimir/es/"), "pdf/es/index.html must link to imprimir/es/");
});

test("SLICE-SEO-02: robots.txt advertises direct sitemap.xml", () => {
  const robots = fs.readFileSync(path.join(WEB_DIR, "robots.txt"), "utf8");
  assert.match(robots, /^Sitemap:\s*https:\/\/ekovoz\.github\.io\/sitemap\.xml\s*$/m);
});

test("SLICE-SEO-03: datos/index.html ships canonical, Dataset JSON-LD and static SSR summary", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "datos", "index.html"), "utf8");
  assert.match(html, /<link\s+rel="canonical"\s+href="https:\/\/ekovoz\.github\.io\/datos\/">/);
  assert.match(html, /"@type":"Dataset"/);
  assert.ok(!html.includes("Cargando Censo Maestro Universal"), "Must not ship empty loading placeholder");
  assert.match(html, /7,164 lenguas vivas/);
  assert.match(html, /262 ediciones verificadas/);
  for (const href of ['href="../pdf/"', 'href="../evangelios/es/"', 'href="../felices/es/"']) {
    assert.ok(html.includes(href), `datos/index.html must link back to ${href}`);
  }
});

