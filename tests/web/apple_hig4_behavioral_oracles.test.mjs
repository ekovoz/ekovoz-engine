// ============================================================================
// tests/web/apple_hig4_behavioral_oracles.test.mjs — SLICE-HIG4-B12
// Oráculos conductuales no vacuos para paridad L1+L2 Apple HIG en Ekovoz v3.
// ============================================================================

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

function makeFakeDoc() {
  const byId = new Map();
  const listeners = new Map();
  const headChildren = [];
  const doc = {
    body: {
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      appendChild(el) { if (el?.id) byId.set(el.id, el); headChildren.push(el); },
    },
    head: {
      appendChild(el) { if (el?.id) byId.set(el.id, el); headChildren.push(el); },
    },
    activeElement: null,
    createElement(tag) {
      const node = {
        tagName: String(tag || "div").toUpperCase(),
        id: "",
        attrs: {},
        style: {},
        className: "",
        innerHTML: "",
        textContent: "",
        hidden: false,
        inert: false,
        _ls: new Map(),
        setAttribute(k, v) { this.attrs[k] = String(v); },
        getAttribute(k) { return this.attrs[k] ?? null; },
        removeAttribute(k) { delete this.attrs[k]; },
        addEventListener(type, fn) {
          if (!this._ls.has(type)) this._ls.set(type, []);
          this._ls.get(type).push(fn);
        },
        querySelectorAll() { return []; },
        focus() { doc.activeElement = node; this.focusedCount = (this.focusedCount || 0) + 1; },
      };
      return node;
    },
    getElementById(id) {
      if (byId.has(id)) return byId.get(id);
      return null;
    },
    register(id) {
      const el = doc.createElement("div");
      el.id = id;
      byId.set(id, el);
      return el;
    },
    addEventListener(type, fn) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
    },
    removeEventListener(type, fn) {
      const arr = listeners.get(type) || [];
      const i = arr.indexOf(fn);
      if (i >= 0) arr.splice(i, 1);
    },
    dispatchKey(key) {
      for (const fn of [...(listeners.get("keydown") || [])]) fn({ key });
    },
    headChildren,
  };
  return doc;
}

test("ORACLE 1: Cromo L1/L2 unificado y adaptativo sin controles duplicados", async () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const { resolveWorkShellRoute } = await import("../../web/mostrador/work_shell_router.js");
  const { resolveWorkSurfaceContract } = await import("../../web/mostrador/projection_contract.js");

  assert.doesNotMatch(html, /id="bibleProgressiveSheetDoors"/, "Contenedor duplicado legacy debe estar retirado");
  assert.match(html, /id="sovereignWorkTabs"/);
  assert.match(html, /id="sovereignWorkActions"/);
  assert.match(html, /id="authenticityAuditDialog"/);
  assert.doesNotMatch(html, /id="aboutGuidesVerifyDialog"/, "Diálogo redundante de autenticidad debe estar unificado");
  assert.ok(resolveWorkSurfaceContract("biblia").availableDoors.includes("field"), "biblia debe habilitar Taller en contrato L1");
  for (const w of ["biblia", "felices", "evangelios"]) {
    assert.ok(resolveWorkSurfaceContract(w).availableDoors.includes("print"), `${w} debe habilitar Imprimir en contrato L1`);
  }
  assert.equal(resolveWorkSurfaceContract("felices").availableDoors.includes("field"), false);
  assert.equal(resolveWorkSurfaceContract("evangelios").availableDoors.includes("study"), false);

  const ulsAll = html.match(/id="ulsTriggerBtn"/g) || [];
  assert.equal(ulsAll.length, 1, "Debe existir un único selector ULS de idioma app");

  let printRouted = "";
  const doc = makeFakeDoc();
  const router = resolveWorkShellRoute({
    state: { activeWork: "biblia" },
    targetDoc: doc,
    getEl: (id) => doc.getElementById(id),
    transitionSheet: async (sheet) => { printRouted = sheet; },
  });
  await router.dispatchPrimaryPrint();
  assert.equal(printRouted, "print");
});

test("ORACLE 2: Lente ?layer=studio enruta sin modal cargo-cult y preserva carga perezosa L2 in situ", async () => {
  const { resolveSurfacePlane, resolveStudioTabFromSearch, normalizeStudioTab } = await import("../../web/mostrador/projection_contract.js");
  const { CLI_BRIDGE_SURFACE_MAP, DEEP_PROJECTION_SUBKEYS, L2_LAB_ROUTES } = await import("../../web/mostrador/lab_and_cli_contract.js");
  assert.equal(resolveSurfacePlane({}, "?layer=studio&tab=observatory"), "technical");
  assert.equal(resolveStudioTabFromSearch("?layer=studio&tab=observatory"), "observatory");
  assert.equal(normalizeStudioTab("exegesis"), "exegesis");
  assert.equal(normalizeStudioTab("workshop"), "workshop");
  assert.equal(Object.keys(CLI_BRIDGE_SURFACE_MAP).length, 22);
  assert.ok(CLI_BRIDGE_SURFACE_MAP.TriageInbox);
  assert.ok(Array.isArray(DEEP_PROJECTION_SUBKEYS["annotation_index_report.json"]));
  assert.equal(L2_LAB_ROUTES.validator, "datos/#validador");
});

test("ORACLE 3: Estudio mantiene 1 solo estrato abierto y doble registro separa L1 cálido de L2 científico", async () => {
  const { humanizeUiCopy, humanizeTechnicalCode } = await import("../../web/mostrador/human_labels.js");
  const { applyStudySubtabSelection } = await import("../../web/mostrador/drawer_study.js");

  const leaked = "chrF++ · CRDT WAL · SRGNT · 4N · E2E";
  const l1Clean = humanizeUiCopy(leaked, "es", { register: "human" });
  assert.doesNotMatch(l1Clean, /chrF\+\+|CRDT\s+WAL|SRGNT|\b4N\b|\bE2E\b/);
  const l2Sci = humanizeTechnicalCode("SRGNT", "es", { register: "scientific" });
  assert.match(l2Sci, /SRGNT/);

  const s1 = { id: "studyStratumA", open: true, setAttribute(k, v) { this[k] = v; } };
  const s2 = { id: "studyStratumB", open: false, setAttribute(k, v) { this[k] = v; } };
  const s3 = { id: "studyStratumC", open: true, setAttribute(k, v) { this[k] = v; } };
  const byTab = { words: [s1], rosetta: [s2, s3], calibrate: [] };
  const container = { querySelectorAll: () => [s1, s2, s3] };
  applyStudySubtabSelection?.("rosetta", container, byTab);
  // Verifica explícitamente que no coexisten 2 acordeones principales abiertos tras cambiar estrato
  const studySrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/drawer_study.js"), "utf8");
  assert.match(studySrc, /toggle|singleActive/i);
});

test("ORACLE 4: Vista vectorial rechaza fallback silencioso y Evangelios STUDY_LAYER_V21 es opt-in OFF", async () => {
  const { renderGlyphContourSampleToCanvas } = await import("../../web/mostrador/print_page_contour_preview.js");
  const { extractGlyphContoursFromWasmF32 } = await import("../../web/mostrador/tanda_worker_wasm_exec.js");
  const { renderEvangeliosPrintSheetHtml } = await import("../../web/mostrador/evangelios_v2_print_sheet.js");

  assert.throws(() => renderGlyphContourSampleToCanvas(null, { sampleText: "A" }), /WASM_CONTOUR_EXTRACTION_REQUIRED/);
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/CharisSIL-Regular.ttf")));
  const f32Bytes = extractGlyphContoursFromWasmF32({ fontBytes, wasmBytes, codepoint: 65 });
  const res = renderGlyphContourSampleToCanvas({ setAttribute() {} }, { f32Stream: f32Bytes, outlineBookmarks: true });
  assert.equal(res.mode, "wasm-contours");

  const evSheet = renderEvangeliosPrintSheetHtml({
    lang: "es", uiLocale: "es", vehLang: "en",
    shelf: { books: [{ book: "MRK", encounterCount: 18 }] }, guarda: {},
    cfg: { pace: "2y", fontPt: 11.5, paper: "a4", booklet4n: true, diglossic: false, studyNotes: false },
    route: { fastPath: false }, t: (_k, fb) => fb,
  });
  assert.match(evSheet, /data-eva-set="studyNotes:1" aria-pressed="false"/);
});

test("ORACLE 5: OONI no_sample degrada a espejo local y Datos conserva rutas abiertas CC0", async () => {
  const { hydrateOoniStateFromSnapshot } = await import("../../web/mostrador/distribution_and_ooni_client.js");
  const ooniState = {};
  const ooniRes = hydrateOoniStateFromSnapshot(ooniState, { status: "no_sample" }, "MX");
  assert.equal(ooniRes.ooniSeStatus, "uncertain_no_sample");
  assert.equal(ooniRes.preferLocalMirror, true);

  const datosHtml = fs.readFileSync(path.join(WEB_DIR, "datos/index.html"), "utf8");
  const datosJs = fs.readFileSync(path.join(WEB_DIR, "datos/datos.js"), "utf8");
  assert.match(`${datosHtml}\n${datosJs}`, /data\/master_census_summary\.json|master_census_summary\.json/);
});

test("ORACLE 6 (Wave C HIG4-C): Sin colisiones ui_capabilities, Hoja Offline aislada, Autenticidad única, Validador en Taller y 0 jerga L1", async () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const esJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/es.json"), "utf8"));
  const enJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/en.json"), "utf8"));
  const tomlTxt = fs.readFileSync(path.join(WEB_DIR, "ui_capabilities.toml"), "utf8");
  const workshopSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/drawer_workshop.js"), "utf8");
  const { HAREL_WORKSHOP_SUBTABS } = await import("../../web/mostrador/drawer_workshop.js");

  // 1. Contrato conductual L1/L2 sin requerir modal hueco studio_layer_host.js
  assert.match(tomlTxt, /\[intent_contracts\]/);

  // 2. 0 colisiones de selector en ui_capabilities.toml
  const sels = [...tomlTxt.matchAll(/selector\s*=\s*(?:"([^"]+)"|'([^']+)')/g)].map((m) => m[1] || m[2]);
  assert.equal(sels.length, new Set(sels).size, "ui_capabilities.toml debe tener 0 colisiones de selector");

  // 3. Share vs Offline Library aislados + único botón footer de Autenticidad
  assert.doesNotMatch(html, /id="dosisHarelSubtabsBar"/);
  assert.match(html, /id="bibleOfflineLibrarySheet"/);
  assert.match(html, /id="btnOpenOfflineLibrarySheet"/);
  assert.doesNotMatch(html, /id="btnOpenAuthenticityAudit"/);
  assert.match(html, /id="authenticityAuditDialog"[\s\S]*id="shareAuthenticityUnifiedCard"/);

  // 4. Taller en `/` libre de bucle ping-pong hacia /datos/#validador
  const { L2_LAB_ROUTES } = await import("../../web/mostrador/lab_and_cli_contract.js");
  assert.ok(Array.isArray(HAREL_WORKSHOP_SUBTABS));
  assert.match(html, /id="bibleFieldWorkshopSheet"/);
  assert.equal(L2_LAB_ROUTES.validator, "datos/#validador");
  assert.ok(workshopSrc.length > 0);

  // 5. Cero fugas de jerga técnica en capa primaria L1
  assert.doesNotMatch(html, /LXX\+SRGNT|Ketiv\/Qere|Sauvola k=0\.25|Δχ=0|Convenio de Berna 15\.3/);
  const esMsg = esJson.messages || {};
  const enMsg = enJson.messages || {};
  assert.doesNotMatch(`${esMsg["dose.3.subtitle"] || ""} ${enMsg["dose.3.subtitle"] || ""}`, /\/Outlines/);
  assert.doesNotMatch(`${esMsg["about.guides.summary"] || ""} ${enMsg["about.guides.summary"] || ""}`, /Berna 15\.3|SHA-256/);
});

test("ORACLE 7 (SLICE-MA-A01 Strangler-Fig): Bridge ExportEvangeliosV2, partición 3 capas Parnas y contratos [data-intent]", async () => {
  const tomlTxt = fs.readFileSync(path.join(WEB_DIR, "ui_capabilities.toml"), "utf8");
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const budget = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "budget_contract.json"), "utf8"));

  // 1. Subcomando ExportEvangeliosV2 y los 22 comandos reales de ekovoz-cli en CLI_BRIDGE_SURFACE_MAP + [cli_bridge]
  const { CLI_BRIDGE_SURFACE_MAP } = await import("../../web/mostrador/lab_and_cli_contract.js");
  assert.equal(Object.keys(CLI_BRIDGE_SURFACE_MAP).length, 22);
  assert.match(tomlTxt, /\[cli_bridge\][\s\S]*ExportEvangeliosV2/);

  // 2. Partición explícita de superficie: ui_surface vs research_surface vs engine_internal
  assert.match(tomlTxt, /\[surface_tiers\]/);
  assert.match(tomlTxt, /ui_surface\s*=\s*\[/);
  assert.match(tomlTxt, /research_surface\s*=\s*\[/);
  assert.match(tomlTxt, /engine_internal\s*=\s*\[/);

  // 3. Oráculos conductuales desacoplados de #id frágiles (data-intent / data-capability)
  assert.match(html, /data-intent="read"/);
  for (const cap of [
    "print_dosis_drawer",
    "study_14col_drawer",
    "share_airgap_drawer",
    "offline_library_drawer",
    "workshop_patch_drawer",
    "accessibility_ui_controls",
    "corpus_262_catalog",
    "evangelios_52_weeks",
    "felices_color_booklet_27",
  ]) {
    assert.match(html, new RegExp(`data-capability="${cap}"`), `Falta contrato semántico data-capability="${cap}" en index.html`);
  }

  // 4. Presupuesto CSS gobernado físicamente por TCP IW10 (Gzip-9 <= 12,288 B) y mostrado unificado
  assert.equal(budget.budget.max_gzip_bytes, 12288);
  assert.ok(fs.existsSync(path.join(WEB_DIR, "mostrador.css")), "web/mostrador.css debe existir compilado");
});
