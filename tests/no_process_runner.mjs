// Utilidad de prueba soberana: ejecuta un módulo del navegador en un proceso Node aislado con
// `globalThis.process = undefined`, demostrando que el módulo de `web/` no depende de Node.
// Cuando se invoca directamente (`node tests/no_process_runner.mjs`), descubre y ejecuta las
// suites reubicadas en `tests/web/*.test.mjs` verificando que `web/` contenga `0` archivos `.test.mjs` (`SLICE-V2C-08`).
//   node tests/no_process_runner.mjs [--all] [--skip-build] [--changed]
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

export function runWithoutProcess(modulePath, body, extraModules = {}) {
  const href = modulePath.startsWith("file://") ? modulePath : pathToFileURL(modulePath).href;
  const imports = Object.entries(extraModules)
    .map(([name, p]) => `const ${name} = await import(${JSON.stringify(p.startsWith("file://") ? p : pathToFileURL(p).href)});`)
    .join("\n");
  const script = `
const out = globalThis.process.stdout;
globalThis.process = undefined;
const m = await import(${JSON.stringify(href)});
${imports}
const result = await (${body})(m);
out.write(JSON.stringify({ processType: typeof process, result }));
`;
  const child = spawnSync(process.execPath, ["--input-type=module", "-e", script], {
    encoding: "utf8",
    timeout: 60000,
    maxBuffer: 64 * 1024 * 1024,
  });
  if (child.status !== 0) {
    throw new Error(`El módulo falló sin process: ${child.stderr || child.stdout}`);
  }
  return JSON.parse(child.stdout);
}

export function runModuleWithoutProcess(moduleUrlOrPath, inlineCode) {
  const href = moduleUrlOrPath.startsWith("file://")
    ? moduleUrlOrPath
    : pathToFileURL(moduleUrlOrPath).href;
  const script = `
globalThis.process = undefined;
const mod = await import(${JSON.stringify(href)});
${inlineCode}
`;
  const child = spawnSync(process.execPath, ["--input-type=module", "-e", script], {
    encoding: "utf8",
    timeout: 60000,
    maxBuffer: 64 * 1024 * 1024,
  });
  if (child.status !== 0) {
    throw new Error(`El módulo falló sin process: ${child.stderr || child.stdout}`);
  }
  return child.stdout;
}

export function runWithProcessUndefined(modulePath, bodyFn) {
  const out = runWithoutProcess(modulePath, String(bodyFn));
  return out.result;
}

function findTestMjsRecursive(dir) {
  const found = [];
  if (!fs.existsSync(dir)) return found;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      found.push(...findTestMjsRecursive(full));
    } else if (entry.isFile() && entry.name.endsWith(".test.mjs")) {
      found.push(full);
    }
  }
  return found.sort();
}

export function discoverRelocatedWebSuites() {
  const testsDir = path.dirname(fileURLToPath(import.meta.url));
  const repoRoot = path.resolve(testsDir, "..");
  const webDir = path.join(repoRoot, "web");
  const leakedInWeb = findTestMjsRecursive(webDir);
  if (leakedInWeb.length > 0) {
    throw new Error(
      `DEB-V2C-12 violation: ${leakedInWeb.length} archivo(s) .test.mjs siguen dentro de web/: ${leakedInWeb.join(", ")}`,
    );
  }
  return findTestMjsRecursive(path.join(testsDir, "web"));
}

function discoverAllTestSuites() {
  const testsDir = path.dirname(fileURLToPath(import.meta.url));
  const webSuites = discoverRelocatedWebSuites();
  const extras = [
    path.join(testsDir, "sw_and_quine.test.mjs"),
    path.join(testsDir, "e2e", "dom_gate.test.mjs"),
    path.join(testsDir, "e2e", "cdp_real_browser.test.mjs"),
  ].filter((p) => fs.existsSync(p));
  return [...webSuites, ...extras];
}

export function computeWebInputDigest(repoRoot) {
  const hash = createHash("sha256");
  const roots = [
    path.join(repoRoot, "web"),
    path.join(repoRoot, "styles"),
    path.join(repoRoot, "packs", "packs_manifest.json"),
  ];
  const collectFiles = (target) => {
    if (!fs.existsSync(target)) return [];
    const stat = fs.statSync(target);
    if (stat.isFile()) return [target];
    const out = [];
    for (const entry of fs.readdirSync(target, { withFileTypes: true })) {
      const full = path.join(target, entry.name);
      if (entry.isDirectory()) out.push(...collectFiles(full));
      else if (entry.isFile()) out.push(full);
    }
    return out.sort();
  };
  for (const r of roots) {
    for (const file of collectFiles(r)) {
      const rel = path.relative(repoRoot, file).replace(/\\/g, "/");
      hash.update(rel);
      hash.update("\0");
      hash.update(fs.readFileSync(file));
      hash.update("\0");
    }
  }
  return hash.digest("hex");
}

function readCachedWebDigest(repoRoot) {
  const cacheFile = path.join(repoRoot, ".cache", "no_process_runner_web_hash.json");
  if (!fs.existsSync(cacheFile)) return null;
  try {
    return JSON.parse(fs.readFileSync(cacheFile, "utf8"));
  } catch {
    return null;
  }
}

function writeCachedWebDigest(repoRoot, digest) {
  const cacheDir = path.join(repoRoot, ".cache");
  fs.mkdirSync(cacheDir, { recursive: true });
  fs.writeFileSync(
    path.join(cacheDir, "no_process_runner_web_hash.json"),
    JSON.stringify({ digest, updatedAt: new Date().toISOString() }, null, 2),
  );
}

const invokedDirectly =
  typeof process !== "undefined" &&
  Array.isArray(process.argv) &&
  process.argv[1] &&
  import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href;

if (invokedDirectly) {
  const testsDir = path.dirname(fileURLToPath(import.meta.url));
  const repoRoot = path.resolve(testsDir, "..");
  const includeAll = process.argv.includes("--all");
  const skipBuild = process.argv.includes("--skip-build") || process.argv.includes("--no-rebuild");
  const changedOnly = process.argv.includes("--changed");
  const webSuites = discoverRelocatedWebSuites();
  if (webSuites.length < 19) {
    console.error(`Expected >= 19 relocated suites in tests/web/, found ${webSuites.length}`);
    process.exit(1);
  }
  if (skipBuild) {
    const digest = computeWebInputDigest(repoRoot);
    const prev = readCachedWebDigest(repoRoot);
    const cacheStatus = prev?.digest === digest ? "HIT" : "MISS";
    console.log(`[no_process_runner] --skip-build activo (Rust omitido) | SHA-256 web=${digest.slice(0, 12)} (${cacheStatus})`);
    writeCachedWebDigest(repoRoot, digest);
  }
  let suites = includeAll ? discoverAllTestSuites() : webSuites;
  if (changedOnly) {
    const st = spawnSync("git", ["-C", repoRoot, "status", "--porcelain", "--", "tests/web"], {
      encoding: "utf8",
    });
    if (st.status === 0) {
      const dirtyTestFiles = new Set(
        String(st.stdout || "")
          .split(/\r?\n/)
          .map((l) => l.slice(3).trim())
          .filter((rel) => rel.endsWith(".test.mjs"))
          .map((rel) => path.resolve(repoRoot, rel)),
      );
      if (dirtyTestFiles.size > 0) {
        const subset = suites.filter((s) => dirtyTestFiles.has(path.resolve(s)));
        if (subset.length > 0) suites = subset;
      }
    }
  }
  const run = spawnSync(process.execPath, ["--test", ...suites], {
    stdio: "inherit",
    timeout: 600000,
  });
  process.exit(run.status ?? 1);
}
