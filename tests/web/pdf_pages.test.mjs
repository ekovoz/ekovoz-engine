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
  assert.match(arHtml, /\.ft\{display:grid;grid-template-columns:repeat\(2,minmax\(0,1fr\)\)/);
});

test("SLICE_EKO_HIG5_16_lector_offline_and_pdf_landing_apple_papyrus_parity", () => {
  for (const lang of ["en", "es", "grc", "he", "stp"]) {
    const p = path.join(webDir, "obras", "biblia", "packs", lang, `lector_offline_${lang}.html`);
    assert.equal(fs.existsSync(p), true, `Missing ${p}`);
    const html = fs.readFileSync(p, "utf8");
    assert.match(html, new RegExp(`href="\\.\\.\\/\\.\\.\\/\\.\\.\\/\\.\\.\\/index\\.html\\?lang=${lang}"`));
    assert.match(html, new RegExp(`href="\\.\\.\\/\\.\\.\\/\\.\\.\\/\\.\\.\\/\\?work=biblia&ui=${lang}&lang=${lang}&intent=vault"`));
    assert.match(html, new RegExp(`href="\\.\\.\\/\\.\\.\\/\\.\\.\\/\\.\\.\\/packs\\/${lang}\\.ekpack"`));
    if (lang === "stp") {
      assert.doesNotMatch(html, /66 libros/);
      assert.match(html, /27 libros del Nuevo Testamento en O'dam \+ ayuda en español/);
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
    assert.ok(Buffer.byteLength(raw, "utf8") < 4096, `${d}/index.html < 4096 B`);
    assert.match(raw, /← Ekovoz/);
    assert.match(raw, /min-height:48px/);
  }
});

