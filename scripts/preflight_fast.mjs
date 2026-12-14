// Preflight Fail-Collect < 15 s para ekovoz (SLICE-HRV-EKO-01).
// Verifica sintaxis JS web, contratos en web/ui_capabilities.toml, ausencia de overrides DOM en ergos/tour.toml,
// integridad JSON de packs_manifest.json, presupuesto gzip-9 IW10 y rutas reales de SHELL_CORE_ASSETS en web/sw.js.
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import zlib from "node:zlib";

const DEFAULT_REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

export const PREFLIGHT_BUDGETS = Object.freeze({
  MAX_MOSTRADOR_CSS_GZIP9_BYTES: 12288,
  MAX_INDEX_HTML_GZIP9_BYTES: 24576,
});

function walkJsFiles(dir) {
  const out = [];
  if (!fs.existsSync(dir)) return out;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      out.push(...walkJsFiles(full));
    } else if (entry.isFile() && entry.name.endsWith(".js")) {
      out.push(full);
    }
  }
  return out.sort();
}

export function listWebJsFiles(rootDir = DEFAULT_REPO_ROOT) {
  const webDir = path.join(rootDir, "web");
  const files = [];
  for (const top of ["mostrador.js", "sw.js", "i18n_ui.js", "bible_constants.js"]) {
    const p = path.join(webDir, top);
    if (fs.existsSync(p)) files.push(p);
  }
  files.push(...walkJsFiles(path.join(webDir, "mostrador")));
  files.push(...walkJsFiles(path.join(webDir, "datos")));
  return [...new Set(files)].sort();
}

function checkSingleJsSyntax(filePath) {
  return new Promise((resolve) => {
    const child = spawn(process.execPath, ["--check", filePath], {
      stdio: ["ignore", "ignore", "pipe"],
    });
    let stderr = "";
    child.stderr.on("data", (chunk) => {
      stderr += String(chunk);
    });
    child.on("close", (code) => {
      resolve({ ok: code === 0, filePath, stderr: stderr.trim() });
    });
    child.on("error", (err) => {
      resolve({ ok: false, filePath, stderr: err.message });
    });
  });
}

export async function checkSyntaxBatch(files, concurrency = 4) {
  const errors = [];
  const queue = [...files];
  const workerCount = Math.max(1, Math.min(concurrency, queue.length));
  async function worker() {
    while (queue.length > 0) {
      const next = queue.shift();
      if (!next) break;
      const res = await checkSingleJsSyntax(next);
      if (!res.ok) errors.push(res);
    }
  }
  await Promise.all(Array.from({ length: workerCount }, () => worker()));
  return errors;
}

export function extractTomlCapabilities(tomlText) {
  const capabilities = [];
  let current = null;
  for (const rawLine of String(tomlText || "").split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line || line.startsWith("#")) continue;
    const secMatch = line.match(/^\[capability\.([A-Za-z0-9_.-]+)\]$/);
    if (secMatch) {
      current = { id: secMatch[1] };
      capabilities.push(current);
      continue;
    }
    if (line.startsWith("[")) {
      current = null;
      continue;
    }
    if (!current) continue;
    const kv = line.match(/^([A-Za-z0-9_]+)\s*=\s*"([^"]*)"/);
    if (kv) {
      current[kv[1]] = kv[2];
    }
  }
  return capabilities;
}

function collectSearchableWebCorpus(rootDir) {
  const parts = [];
  for (const htmlRel of ["web/index.html", "web/datos/index.html"]) {
    const htmlFile = path.join(rootDir, htmlRel);
    if (fs.existsSync(htmlFile)) parts.push(fs.readFileSync(htmlFile, "utf8"));
  }
  for (const jsFile of listWebJsFiles(rootDir)) {
    parts.push(fs.readFileSync(jsFile, "utf8"));
  }
  return parts.join("\n");
}

function selectorPresentInCorpus(selector, htmlAndJsCorpus) {
  const trimmed = String(selector || "").trim();
  if (!trimmed) return false;
  const idMatch = trimmed.match(/#([A-Za-z0-9_-]+)/);
  if (idMatch) {
    return htmlAndJsCorpus.includes(idMatch[1]);
  }
  const attrValMatch = trimmed.match(/\[([A-Za-z0-9_-]+)=["']([^"']+)["']\]/);
  if (attrValMatch) {
    return htmlAndJsCorpus.includes(attrValMatch[2]);
  }
  const attrOnlyMatch = trimmed.match(/\[([A-Za-z0-9_-]+)\]/);
  if (attrOnlyMatch) {
    return htmlAndJsCorpus.includes(attrOnlyMatch[1]);
  }
  const classMatch = trimmed.match(/\.([A-Za-z0-9_-]+)/);
  if (classMatch) {
    return htmlAndJsCorpus.includes(classMatch[1]);
  }
  return true;
}

function extractShellCoreAssets(swSource) {
  const m = String(swSource || "").match(/const\s+SHELL_CORE_ASSETS\s*=\s*\[([\s\S]*?)\];/);
  if (!m) return null;
  const assets = [];
  for (const item of m[1].matchAll(/"([^"]+)"/g)) {
    assets.push(item[1]);
  }
  return assets;
}

export async function runPreflightFast({
  rootDir = DEFAULT_REPO_ROOT,
  maxFindings = 30,
  changedFiles = null,
} = {}) {
  const startedMs = performance.now();
  const findings = [];
  const pushFinding = (finding) => {
    if (findings.length < maxFindings) {
      findings.push(finding);
    }
  };

  // 1. Sintaxis JS web (node --check)
  let jsFiles = listWebJsFiles(rootDir);
  if (Array.isArray(changedFiles) && changedFiles.length > 0) {
    const normalizedSet = new Set(changedFiles.map((f) => path.resolve(rootDir, f)));
    const filtered = jsFiles.filter((f) => normalizedSet.has(path.resolve(f)));
    if (filtered.length > 0) jsFiles = filtered;
  }
  const syntaxErrors = await checkSyntaxBatch(jsFiles, 4);
  for (const err of syntaxErrors) {
    pushFinding({
      rule: "web_js_syntax",
      severity: "error",
      file: path.relative(rootDir, err.filePath).replace(/\\/g, "/"),
      message: err.stderr || "Error de sintaxis JavaScript",
    });
  }

  // 2. Contratos en web/ui_capabilities.toml
  const capPath = path.join(rootDir, "web", "ui_capabilities.toml");
  if (!fs.existsSync(capPath)) {
    pushFinding({
      rule: "ui_capabilities_toml",
      severity: "error",
      file: "web/ui_capabilities.toml",
      message: "Falta web/ui_capabilities.toml",
    });
  } else {
    const capText = fs.readFileSync(capPath, "utf8");
    const capLines = capText.split(/\r?\n/);
    let inSection = false;
    capLines.forEach((rawLine, idx) => {
      const trimmed = rawLine.trim();
      if (!trimmed || trimmed.startsWith("#")) return;
      if (trimmed.startsWith("[")) {
        inSection = true;
        return;
      }
      if (!inSection && /^[A-Za-z0-9_]+\s*=/.test(trimmed)) {
        pushFinding({
          rule: "ui_capabilities_top_level_key",
          severity: "error",
          file: `web/ui_capabilities.toml:${idx + 1}`,
          message: `Clave TOML desplazada fuera de tabla: '${trimmed}'`,
        });
      }
    });
    const caps = extractTomlCapabilities(capText);
    const seenSelectors = new Map();
    const corpus = collectSearchableWebCorpus(rootDir);
    for (const cap of caps) {
      if (cap.selector) {
        if (seenSelectors.has(cap.selector)) {
          pushFinding({
            rule: "ui_capabilities_selector_collision",
            severity: "error",
            file: "web/ui_capabilities.toml",
            message: `Colision de selector '${cap.selector}' entre '${seenSelectors.get(cap.selector)}' y '${cap.id}'`,
          });
        } else {
          seenSelectors.set(cap.selector, cap.id);
        }
        if (!selectorPresentInCorpus(cap.selector, corpus)) {
          pushFinding({
            rule: "ui_capabilities_missing_anchor",
            severity: "error",
            file: "web/ui_capabilities.toml",
            message: `Selector '${cap.selector}' de capability '${cap.id}' no aparece en HTML ni JS`,
          });
        }
      }
      if (cap.module) {
        const modPath = path.join(rootDir, "web", cap.module);
        if (!fs.existsSync(modPath)) {
          pushFinding({
            rule: "ui_capabilities_missing_module",
            severity: "error",
            file: "web/ui_capabilities.toml",
            message: `Modulo '${cap.module}' de capability '${cap.id}' no existe en web/`,
          });
        }
      }
    }
  }

  // 2b. Cruce estatico CSS :not([open]) vs etiqueta HTML real (evita vaciado por migracion <details> -> <div>)
  const indexHtmlForCss = fs.existsSync(path.join(rootDir, "web", "index.html"))
    ? fs.readFileSync(path.join(rootDir, "web", "index.html"), "utf8")
    : "";
  const cssForCheckPath = path.join(rootDir, "web", "mostrador.css");
  const stylesDirPath = path.join(rootDir, "styles");
  const cssInputs = [];
  if (fs.existsSync(cssForCheckPath)) cssInputs.push(["web/mostrador.css", fs.readFileSync(cssForCheckPath, "utf8")]);
  if (fs.existsSync(stylesDirPath)) {
    for (const ent of fs.readdirSync(stylesDirPath, { withFileTypes: true })) {
      if (ent.isFile() && ent.name.endsWith(".css")) {
        cssInputs.push([`styles/${ent.name}`, fs.readFileSync(path.join(stylesDirPath, ent.name), "utf8")]);
      }
    }
  }
  for (const [cssRel, cssTxt] of cssInputs) {
    for (const m of cssTxt.matchAll(/#([A-Za-z0-9_-]+)\s*:not\(\[open\]\)/g)) {
      const targetId = m[1];
      const tagMatch = indexHtmlForCss.match(new RegExp(`<([A-Za-z0-9-]+)\\b[^>]*\\bid=["']${targetId}["']`, "i"));
      if (tagMatch && !/^(details|dialog)$/i.test(tagMatch[1])) {
        pushFinding({
          rule: "css_open_selector_tag_mismatch",
          severity: "error",
          file: cssRel,
          message: `Selector '#${targetId}:not([open])' apunta a <${tagMatch[1]}> (no <details>/<dialog>)`,
        });
      }
    }
  }

  // 3. Cero overrides DOM forzados en ergos/tour*.toml
  const ergosDir = path.join(rootDir, "ergos");
  if (fs.existsSync(ergosDir)) {
    const tourFiles = fs
      .readdirSync(ergosDir, { withFileTypes: true })
      .filter((e) => e.isFile() && /^tour.*\.toml$/.test(e.name))
      .map((e) => e.name)
      .sort();
    for (const tourName of tourFiles) {
      const tourPath = path.join(ergosDir, tourName);
      const tourLines = fs.readFileSync(tourPath, "utf8").split(/\r?\n/);
      tourLines.forEach((line, idx) => {
        if (/\.hidden\s*=\s*false\b|\.style\.display\s*=/.test(line)) {
          pushFinding({
            rule: "tour_toml_no_dom_overrides",
            severity: "error",
            file: `ergos/${tourName}:${idx + 1}`,
            message: `Override DOM prohibido en action_js de ergos/${tourName}`,
          });
        }
      });
    }
  }

  // 4. Integridad JSON de packs/packs_manifest.json
  const packsManifestPath = path.join(rootDir, "packs", "packs_manifest.json");
  if (fs.existsSync(packsManifestPath)) {
    try {
      const parsed = JSON.parse(fs.readFileSync(packsManifestPath, "utf8"));
      if (!parsed || typeof parsed !== "object" || (!Array.isArray(parsed.packs) && typeof parsed.routes !== "object")) {
        pushFinding({
          rule: "packs_manifest_json",
          severity: "error",
          file: "packs/packs_manifest.json",
          message: "Estructura invalida en packs_manifest.json: falta packs[] o routes{}",
        });
      }
    } catch (err) {
      pushFinding({
        rule: "packs_manifest_json",
        severity: "error",
        file: "packs/packs_manifest.json",
        message: `JSON invalido: ${err.message}`,
      });
    }
  }

  // 5. Presupuesto gzip-9 IW10 (solo activos criticos en bytes comprimidos reales)
  const cssPath = path.join(rootDir, "web", "mostrador.css");
  if (fs.existsSync(cssPath)) {
    const gzBytes = zlib.gzipSync(fs.readFileSync(cssPath), { level: 9 }).length;
    if (gzBytes > PREFLIGHT_BUDGETS.MAX_MOSTRADOR_CSS_GZIP9_BYTES) {
      pushFinding({
        rule: "iw10_gzip9_budget",
        severity: "error",
        file: "web/mostrador.css",
        message: `mostrador.css gzip-9=${gzBytes} B excede techo IW10=${PREFLIGHT_BUDGETS.MAX_MOSTRADOR_CSS_GZIP9_BYTES} B`,
      });
    }
  }
  const indexPath = path.join(rootDir, "web", "index.html");
  if (fs.existsSync(indexPath)) {
    const gzBytes = zlib.gzipSync(fs.readFileSync(indexPath), { level: 9 }).length;
    if (gzBytes > PREFLIGHT_BUDGETS.MAX_INDEX_HTML_GZIP9_BYTES) {
      pushFinding({
        rule: "iw10_gzip9_budget",
        severity: "error",
        file: "web/index.html",
        message: `index.html gzip-9=${gzBytes} B excede techo=${PREFLIGHT_BUDGETS.MAX_INDEX_HTML_GZIP9_BYTES} B`,
      });
    }
  }

  // 6. Integridad de rutas SHELL_CORE_ASSETS en web/sw.js
  const swPath = path.join(rootDir, "web", "sw.js");
  if (fs.existsSync(swPath)) {
    const assets = extractShellCoreAssets(fs.readFileSync(swPath, "utf8"));
    if (!assets || assets.length === 0) {
      pushFinding({
        rule: "sw_shell_core_assets",
        severity: "error",
        file: "web/sw.js",
        message: "No se encontro SHELL_CORE_ASSETS valido en web/sw.js",
      });
    } else {
      for (const routeAsset of assets) {
        const clean = routeAsset.replace(/^\//, "");
        const relDisk = clean === "" ? "index.html" : (clean.endsWith("/") ? `${clean}index.html` : clean);
        const target = path.join(rootDir, "web", relDisk);
        if (!fs.existsSync(target)) {
          pushFinding({
            rule: "sw_shell_core_assets",
            severity: "error",
            file: "web/sw.js",
            message: `Activo SW inexistente en disco: ${routeAsset} (esperado web/${relDisk.replace(/\\/g, "/")})`,
          });
        }
      }
    }
  }

  // 7. Aislamiento L1: cero fuga de telemetria L2/Rust en web/index.html
  if (fs.existsSync(indexPath)) {
    const indexHtml = fs.readFileSync(indexPath, "utf8");
    for (const token of [
      "raw_preview",
      "core_surface_score",
      "fountain_lt_probe_packets",
      "MACULA:",
      "concepticon",
      "chrF++",
      "Zstd -54%",
      "Juan Simplex",
      "screen-to-camera",
      "optical_qr_rx",
    ]) {
      if (indexHtml.toLowerCase().includes(token.toLowerCase())) {
        pushFinding({
          rule: "l1_no_technical_leak",
          severity: "error",
          file: "web/index.html",
          message: `Token tecnico L2/Rust filtrado en L1: ${token}`,
        });
      }
    }
  }

  const elapsedMs = Math.round(performance.now() - startedMs);
  return {
    ok: findings.length === 0,
    checkedJsFiles: jsFiles.length,
    maxFindings,
    findings,
    elapsedMs,
  };
}

const invokedDirectly =
  typeof process !== "undefined" &&
  Array.isArray(process.argv) &&
  process.argv[1] &&
  import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href;

if (invokedDirectly) {
  const args = process.argv.slice(2);
  const asJson = args.includes("--json");
  const maxArg = args.find((a) => a.startsWith("--max-findings="));
  const maxFindings = maxArg ? Math.max(1, Number.parseInt(maxArg.split("=")[1], 10) || 30) : 30;
  const result = await runPreflightFast({ rootDir: DEFAULT_REPO_ROOT, maxFindings });
  if (asJson) {
    process.stdout.write(`${JSON.stringify(result, null, 2)}\n`);
  } else if (result.ok) {
    console.log(`[preflight_fast] PASS (${result.checkedJsFiles} JS web verificados, 0 hallazgos, ${result.elapsedMs} ms)`);
  } else {
    console.error(`[preflight_fast] FAIL (${result.findings.length} hallazgo(s), limite ${maxFindings}, ${result.elapsedMs} ms):`);
    for (const f of result.findings) {
      console.error(`  - [${f.rule}] ${f.file}: ${f.message}`);
    }
  }
  process.exit(result.ok ? 0 : 1);
}
