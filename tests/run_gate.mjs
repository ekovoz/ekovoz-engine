// Dispatcher único de bucle rápido < 15 s para ekovoz (SLICE-HRV-EKO-01).
// Ejecuta en una sola pasada Fail-Collect el preflight estático + pruebas Node sin compilar Rust.
import { spawnSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { runPreflightFast } from "../scripts/preflight_fast.mjs";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const RUNNER_PATH = path.join(REPO_ROOT, "tests", "no_process_runner.mjs");

const args = process.argv.slice(2);
const asJson = args.includes("--json");
const includeAll = args.includes("--all");
const changedOnly = args.includes("--changed");
const maxArg = args.find((a) => a.startsWith("--max-findings="));
const maxFindings = maxArg ? Math.max(1, Number.parseInt(maxArg.split("=")[1], 10) || 30) : 30;

const t0 = performance.now();
const preflight = await runPreflightFast({ rootDir: REPO_ROOT, maxFindings });

const runnerArgs = [RUNNER_PATH, "--skip-build"];
if (includeAll) runnerArgs.push("--all");
if (changedOnly) runnerArgs.push("--changed");

const tTests0 = performance.now();
const testRun = spawnSync(process.execPath, runnerArgs, {
  cwd: REPO_ROOT,
  stdio: asJson ? "pipe" : "inherit",
  encoding: "utf8",
  timeout: 600000,
});
const testsElapsedMs = Math.round(performance.now() - tTests0);
const totalElapsedMs = Math.round(performance.now() - t0);
const testsOk = (testRun.status ?? 1) === 0;
const overallOk = preflight.ok && testsOk;

if (asJson) {
  process.stdout.write(
    `${JSON.stringify(
      {
        ok: overallOk,
        preflight,
        testsOk,
        testsElapsedMs,
        totalElapsedMs,
      },
      null,
      2,
    )}\n`,
  );
} else {
  if (!preflight.ok) {
    console.error(`[run_gate] Preflight FAIL (${preflight.findings.length} hallazgo(s), ${preflight.elapsedMs} ms):`);
    for (const f of preflight.findings) {
      console.error(`  - [${f.rule}] ${f.file}: ${f.message}`);
    }
  } else {
    console.log(`[run_gate] Preflight OK (${preflight.checkedJsFiles} JS, ${preflight.elapsedMs} ms)`);
  }
  console.log(
    `[run_gate] Suites web=${testsOk ? "PASS" : "FAIL"} (${testsElapsedMs} ms) | Total=${totalElapsedMs} ms`,
  );
}

process.exit(overallOk ? 0 : 1);
