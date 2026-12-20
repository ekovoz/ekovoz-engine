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
  for (const href of ['href="pdf/"', 'href="evangelios/es/"', 'href="felices/es/"', 'href="datos/"']) {
    assert.ok(html.includes(href), `Root index.html must expose ${href} at click_depth=1`);
  }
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
