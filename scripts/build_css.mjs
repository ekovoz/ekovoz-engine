#!/usr/bin/env node
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const CSS_SOURCES = [
  "styles/tokens_and_base.src.css",
  "styles/workspace_layout.src.css",
  "styles/chrome_and_reading.src.css",
  "styles/drawers_and_studio.src.css",
  "styles/workshop_drawer.src.css",
  "styles/evangelios_v2.src.css",
  "styles/states_and_visibility.src.css",
];
const OUT_FILE = path.join(REPO_ROOT, "web/mostrador.css");
const MAX_CSS_GZIP_BYTES = 12288;

export function assertBalancedCssBraces(label, rawCss) {
  const withoutComments = String(rawCss).replace(/\/\*[\s\S]*?\*\//g, "");
  let depth = 0;
  let line = 1;
  for (let i = 0; i < withoutComments.length; i += 1) {
    const ch = withoutComments[i];
    if (ch === "\n") {
      line += 1;
    } else if (ch === "{") {
      depth += 1;
    } else if (ch === "}") {
      depth -= 1;
      if (depth < 0) {
        throw new Error(`CSS brace underflow in ${label} at line ${line}`);
      }
    }
  }
  if (depth !== 0) {
    throw new Error(`CSS unbalanced braces in ${label}: unclosed depth=${depth}`);
  }
}

export function minifyCssDeterministic(rawCss) {
  const withoutComments = String(rawCss).replace(/\/\*[\s\S]*?\*\//g, "");
  return withoutComments
    .replace(/\s+/g, " ")
    .replace(/\s*([{}:;,>~])\s*/g, "$1")
    .replace(/@media\(/g, "@media (")
    .replace(/@layer tokens,base,layout,components,states,utilities;/, "@layer tokens, base, layout, components, states, utilities;")
    .trim() + "\n";
}

export function assertBudgetContractComponentPathsExist() {
  const contractPath = path.join(REPO_ROOT, "budget_contract.json");
  if (!fs.existsSync(contractPath)) return;
  const contract = JSON.parse(fs.readFileSync(contractPath, "utf8"));
  for (const [name, spec] of Object.entries(contract.components || {})) {
    if (spec && typeof spec.path === "string" && !fs.existsSync(path.join(REPO_ROOT, spec.path))) {
      throw new Error(`bundle-budget-unmatched: component "${name}" points to missing "${spec.path}"`);
    }
  }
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

export function buildMostradorCss({ write = true, fromHeadTokens = false } = {}) {
  const parts = CSS_SOURCES.map((rel) => {
    const raw = fromHeadTokens && rel === "styles/tokens_and_base.src.css"
      ? execFileSync("git", ["show", "HEAD:styles/tokens_and_base.src.css"], {
          cwd: REPO_ROOT,
          encoding: "utf8",
        })
      : fs.readFileSync(path.join(REPO_ROOT, rel), "utf8");
    assertBalancedCssBraces(rel, raw);
    return raw;
  });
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
  assertBalancedCssBraces("web/mostrador.css", minified);
  const unlayered = findUnlayeredTopLevelContent(minified);
  if (unlayered.length > 0) {
    throw new Error(`CSS Cascade Level 5 invariant violated: unlayered top-level rules detected: ${unlayered.slice(0, 3).join(" | ")}`);
  }
  const byteLen = Buffer.byteLength(minified, "utf8");
  const gzipLen = gzipSync(Buffer.from(minified, "utf8"), { level: 9 }).length;
  if (gzipLen > MAX_CSS_GZIP_BYTES) {
    throw new Error(`CSS Gzip-9 budget exceeded (IW10 gate): ${gzipLen} B > ${MAX_CSS_GZIP_BYTES} B`);
  }

  if (write) {
    fs.writeFileSync(OUT_FILE, minified, "utf8");
  }
  assertBudgetContractComponentPathsExist();
  return {
    outFile: OUT_FILE,
    byteLen,
    gzipLen,
    maxGzipBytes: MAX_CSS_GZIP_BYTES,
  };
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const fromHeadTokens = process.argv.includes("--from-head-tokens");
  const res = buildMostradorCss({ write: true, fromHeadTokens });
  console.log(`CSS_OK ${path.relative(REPO_ROOT, res.outFile)} ${res.byteLen} B raw (gzip-9 ${res.gzipLen}/${res.maxGzipBytes} B)`);
}
