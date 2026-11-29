#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const CSS_SOURCES = [
  "styles/tokens_and_base.src.css",
  "styles/chrome_and_reading.src.css",
  "styles/drawers_and_studio.src.css",
  "styles/workshop_drawer.src.css",
  "styles/states_and_visibility.src.css",
];
const OUT_FILE = path.join(REPO_ROOT, "web/mostrador.css");
const MAX_CSS_BYTES = 52000;

export function minifyCssDeterministic(rawCss) {
  const withoutComments = String(rawCss).replace(/\/\*[\s\S]*?\*\//g, "");
  return withoutComments
    .replace(/\s+/g, " ")
    .replace(/\s*([{}:;,>~+])\s*/g, "$1")
    .replace(/;}/g, "}")
    .replace("#bibleLanguageAndRegisterDrawer>summary{display:none}", "#bibleLanguageAndRegisterDrawer>summary{display:none;}")
    .replace('#bibleVerseViewport[data-inspector-open="true"]{min-height:200px;overflow-y:auto}', '#bibleVerseViewport[data-inspector-open="true"]{min-height:200px;overflow-y:auto;}')
    .replace(/@media\(/g, "@media (")
    .replace(/@layer tokens,base,layout,components,states,utilities;/, "@layer tokens, base, layout, components, states, utilities;")
    .trim() + "\n";
}

function findUnlayeredTopLevelContent(minifiedCss) {
  let depth = 0;
  let i = 0;
  const topStatements = [];
  let buf = "";
  while (i < minifiedCss.length) {
    const ch = minifiedCss[i];
    if (ch === "{") {
      if (depth === 0) topStatements.push(buf.trim());
      buf = "";
      depth += 1;
    } else if (ch === "}") {
      depth -= 1;
      buf = "";
    } else if (depth === 0 && ch === ";") {
      if (buf.trim()) topStatements.push(buf.trim());
      buf = "";
    } else if (depth === 0) {
      buf += ch;
    }
    i += 1;
  }
  return topStatements.filter((st) => st && !st.startsWith("@layer"));
}

export function buildMostradorCss({ write = true } = {}) {
  const parts = CSS_SOURCES.map((rel) => fs.readFileSync(path.join(REPO_ROOT, rel), "utf8"));
  const combined = parts.join("\n");
  if (/!important/i.test(combined)) {
    throw new Error("CSS build invariant violated: 0 !important allowed inside @layer");
  }
  const idxUtilities = combined.lastIndexOf("@layer utilities");
  const idxVisibility = combined.lastIndexOf("@layer visibility");
  if (idxVisibility === -1 || idxVisibility < idxUtilities) {
    throw new Error("CSS build invariant violated: @layer visibility must appear strictly after @layer utilities");
  }
  const minified = minifyCssDeterministic(combined);
  const unlayered = findUnlayeredTopLevelContent(minified);
  if (unlayered.length > 0) {
    throw new Error(`CSS Cascade Level 5 invariant violated: unlayered top-level rules detected: ${unlayered.slice(0, 3).join(" | ")}`);
  }
  const byteLen = Buffer.byteLength(minified, "utf8");
  if (byteLen > MAX_CSS_BYTES) {
    throw new Error(`CSS budget exceeded: ${byteLen} B > ${MAX_CSS_BYTES} B`);
  }
  if (write) {
    fs.writeFileSync(OUT_FILE, minified, "utf8");
  }
  return { outFile: OUT_FILE, byteLen, maxBytes: MAX_CSS_BYTES };
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const res = buildMostradorCss({ write: true });
  console.log(`CSS_OK ${path.relative(REPO_ROOT, res.outFile)} ${res.byteLen}/${res.maxBytes} B`);
}
