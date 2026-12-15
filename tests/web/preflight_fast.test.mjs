import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:os";
import * as _imp3 from "node:path";
import * as _imp4 from "node:test";
import * as _imp5 from "node:url";
import * as _imp6 from "../../scripts/preflight_fast.mjs";

// === [preflight_fast.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const os = _imp2.default ?? _imp2;
const path = _imp3.default ?? _imp3;
const test = _imp4.default ?? _imp4;
const { fileURLToPath } = _imp5;
const { runPreflightFast } = _imp6;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

function makeSyntheticRepo(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "ekovoz-preflight-"));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  fs.mkdirSync(path.join(dir, "web", "mostrador"), { recursive: true });
  fs.mkdirSync(path.join(dir, "ergos"), { recursive: true });
  fs.mkdirSync(path.join(dir, "packs"), { recursive: true });

  fs.writeFileSync(path.join(dir, "web", "index.html"), '<main id="btnReal"></main>');
  fs.writeFileSync(path.join(dir, "web", "mostrador.css"), "body{margin:0}");
  fs.writeFileSync(path.join(dir, "web", "mostrador.js"), "const broken = (;");
  fs.writeFileSync(
    path.join(dir, "web", "sw.js"),
    'const SHELL_CORE_ASSETS = ["/index.html", "/mostrador/no_existe.js"];\n',
  );
  fs.writeFileSync(
    path.join(dir, "web", "ui_capabilities.toml"),
    [
      "[capability.a]",
      'selector = "#btnReal"',
      "[capability.b]",
      'selector = "#btnReal"',
      "",
    ].join("\n"),
  );
  fs.writeFileSync(
    path.join(dir, "ergos", "tour.toml"),
    'action_js = "(() => { el.hidden = false; return true; })()"\n',
  );
  fs.writeFileSync(path.join(dir, "packs", "packs_manifest.json"), "{ invalid json");
  return dir;
}

test("SLICE_HRV_EKO_01_fail_collect_accumulates_all_defects_and_honors_max_findings", async (t) => {
  const synthDir = makeSyntheticRepo(t);
  const full = await runPreflightFast({ rootDir: synthDir, maxFindings: 30 });
  assert.equal(full.ok, false);
  const rules = new Set(full.findings.map((f) => f.rule));
  assert.ok(rules.has("web_js_syntax"), "Debe reportar sintaxis JS rota");
  assert.ok(rules.has("ui_capabilities_selector_collision"), "Debe reportar colision de selector");
  assert.ok(rules.has("tour_toml_no_dom_overrides"), "Debe reportar override DOM en tour.toml");
  assert.ok(rules.has("packs_manifest_json"), "Debe reportar JSON corrupto en packs_manifest.json");
  assert.ok(rules.has("sw_shell_core_assets"), "Debe reportar ruta faltante en SW");
  assert.ok(full.findings.length >= 5, `Esperados >= 5 hallazgos juntos, got ${full.findings.length}`);

  const capped = await runPreflightFast({ rootDir: synthDir, maxFindings: 2 });
  assert.equal(capped.ok, false);
  assert.equal(capped.findings.length, 2, "Debe respetar maxFindings=2 sin exceder");
});

test("SLICE_HRV_EKO_01_repo_real_preflight_passes_cleanly", async () => {
  const rep = await runPreflightFast({ rootDir: REPO_ROOT, maxFindings: 30 });
  assert.equal(
    rep.ok,
    true,
    `Preflight fast sobre ekovoz real fallo: ${JSON.stringify(rep.findings, null, 2)}`,
  );
  assert.ok(rep.checkedJsFiles >= 40, `Esperados >= 40 archivos JS, got ${rep.checkedJsFiles}`);
});
}
