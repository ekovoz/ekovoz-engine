// Utilidad de prueba soberana: ejecuta un módulo del navegador en un proceso Node aislado con
// `globalThis.process = undefined`, demostrando que el módulo de `web/` no depende de Node.
// Cuando se invoca directamente (`node tests/no_process_runner.mjs`), descubre y ejecuta las
// suites reubicadas en `tests/web/*.test.mjs` verificando que `web/` contenga `0` archivos `.test.mjs` (`SLICE-V2C-08`).
import { spawnSync } from "node:child_process";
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

const invokedDirectly =
  typeof process !== "undefined" &&
  Array.isArray(process.argv) &&
  process.argv[1] &&
  import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href;

if (invokedDirectly) {
  const includeAll = process.argv.includes("--all");
  const webSuites = discoverRelocatedWebSuites();
  if (webSuites.length < 19) {
    console.error(`Expected >= 19 relocated suites in tests/web/, found ${webSuites.length}`);
    process.exit(1);
  }
  const suites = includeAll ? discoverAllTestSuites() : webSuites;
  const run = spawnSync(process.execPath, ["--test", ...suites], {
    stdio: "inherit",
    timeout: 600000,
  });
  process.exit(run.status ?? 1);
}
