import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

import {
  EXCLUSIVE_VISIBILITY_SLOTS,
  SURFACE_SLOT_MANIFEST,
} from "../../web/mostrador/projection_contract.js";
import { assertSlotVisibilityOwnership } from "../../web/mostrador/surface_compositor.js";
import { renderOfflineMeshEcoCardHtml } from "../../web/mostrador/offline_mesh.js";
import {
  renderCascadeAndLadderHtml,
  renderWorkshopSubmitTrayHtml,
} from "../../web/mostrador/mejorar_renderers.js";
import { renderPolyglotRecycledWindow } from "../../web/mostrador/polyglot_picker_view.js";
import { renderDecoupledLanguageSelectorHtml } from "../../web/mostrador/language_selector_view.js";
import { renderCompactPdfPortalsSelectHtml } from "../../web/mostrador/print_work_and_photocopy.js";
import { assertRegisterSelectorContract } from "./intent_contract_helper.mjs";
import { renderStaticPdfPortalsHtml } from "../../web/mostrador/dosis.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

test("SLICE_EKO_HIG13_01_03: CSS 4 modular sources, zero !important/unlayered, <=52KB, and visibility ownership", () => {
  const modularFiles = [
    "styles/tokens_and_base.src.css",
    "styles/chrome_and_reading.src.css",
    "styles/drawers_and_studio.src.css",
    "styles/states_and_visibility.src.css",
  ];
  for (const rel of modularFiles) {
    assert.ok(fs.existsSync(path.join(REPO_ROOT, rel)), `Missing modular CSS source ${rel}`);
  }
  assert.equal(fs.existsSync(path.join(REPO_ROOT, "styles/mostrador.src.css")), false, "DEB-HIG13-01 legacy CSS purged");
  assert.equal(fs.existsSync(path.join(REPO_ROOT, "styles/studio_and_modals.src.css")), false, "DEB-HIG13-01 legacy CSS purged");

  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const cssGzip = gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length;
  assert.ok(cssGzip <= 12288, `CSS Gzip-9 budget <= 12288 B, got ${cssGzip}`);
  assert.equal(fs.existsSync(path.join(WEB_DIR, "mostrador/studio_layer.css")), false, "OPT-B01 studio_layer.css purged");
  assert.equal(fs.existsSync(path.join(WEB_DIR, "mostrador/studio_layer_controller.js")), false, "OPT-B01 studio_layer_controller.js purged");
  assert.equal(/!important/i.test(css), false);
  assert.match(css, /@layer visibility\{[^}]*\[hidden\]\{display:none;?\}/);
  assert.doesNotMatch(css, /\.hig-pro-exit-pill/);
  assert.ok(Object.keys(SURFACE_SLOT_MANIFEST).length >= 10);
  assert.equal(EXCLUSIVE_VISIBILITY_SLOTS.bibleEasyDrawerPanel?.owner, "surface_compositor");
  assert.equal(EXCLUSIVE_VISIBILITY_SLOTS.bibleOfflineLibrarySheet?.owner, "surface_compositor");

  const mkEl = (hidden) => ({ hidden });
  const domMap = new Map([
    ["bibleEasyDrawerPanel", mkEl(false)],
    ["biblePrintEditionsSheet", mkEl(true)],
    ["bibleFieldWorkshopSheet", mkEl(true)],
    ["bibleShareAndAuditSheet", mkEl(true)],
  ]);
  const chk = assertSlotVisibilityOwnership({ getElementById: (id) => domMap.get(id) || null }, { activeSheet: "study", activeSubtabBySheet: {} });
  assert.equal(chk.ok, true);
});

test("SLICE_EKO_HIG13_04_07: Share delegation, single pack pill, orthogonal top doors, Taller live audit & BiDi", async () => {
  const shareSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/drawer_share.js"), "utf8");
  assert.doesNotMatch(shareSrc, /sharePacksDetailsEl\?\.removeAttribute\?\.\("hidden"\)/);
  assert.doesNotMatch(shareSrc, /shareSheetEl\.removeAttribute\?\.\("hidden"\)/);

  const { createEkovozStore, openSheet, setSheetSubtab } = await import("../../web/mostrador/state_store.js");
  const { projectSurfaceLayoutFromState } = await import("../../web/mostrador/surface_compositor.js");
  const shareEls = new Map([
    ["bibleShareAndAuditSheet", { hidden: true }],
    ["biblePrintEditionsSheet", { hidden: true }],
    ["mobileSheetBackdrop", { hidden: true }],
  ]);
  const shareDoc = {
    defaultView: { innerWidth: 360 },
    documentElement: { setAttribute() {}, style: { setProperty() {} } },
    getElementById: (id) => shareEls.get(id) || null,
    querySelectorAll: () => [],
  };
  const shStore = createEkovozStore({}, { backingState: {} });
  openSheet(shStore, "share", { window: { innerWidth: 360 } });
  setSheetSubtab(shStore, "share", "card");
  projectSurfaceLayoutFromState(shStore.getState(), shareDoc);
  assert.equal(shareEls.get("bibleShareAndAuditSheet").hidden, false);
  assert.equal(shareEls.get("mobileSheetBackdrop").hidden, false);

  const offlineHtml = renderOfflineMeshEcoCardHtml({ lang: "es", uiLocale: "es" });
  assert.doesNotMatch(offlineHtml, /data-offline-ekpacks-24-pill-list/);
  assert.match(offlineHtml, /eco-pack-download-link/);

  const studioSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/chrome_and_plane_bindings.js"), "utf8");
  assert.doesNotMatch(studioSrc, /Salir de Colaborar/);
  const indexSrcStudio = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(indexSrcStudio, /id="workspaceModeSwitch"/);

  const cascadeEs = renderCascadeAndLadderHtml({ lang: "es", uiLocale: "es", currentRef: "JHN.3.16" });
  assert.match(cascadeEs, /data-workshop-queue-lang="es"/);

  const idleTrayHtml = renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] });
  assert.match(idleTrayHtml, /id="workshopSubmitPanel"/);
  assert.match(idleTrayHtml, /id="btnSubmitWorkshopBatch"[^>]*disabled/);

  const mejSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/mejorar_renderers.js"), "utf8");
  assert.doesNotMatch(mejSrc, /uqPageSize|Votos de consenso|PATCH-STP-/);

  const created = [];
  const host = { attrs: {}, setAttribute(k, v) { this.attrs[k] = v; }, appendChild(el) { created.push(el); } };
  const doc = { createElement: () => ({ hidden: false, innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; }, removeAttribute() {} }) };
  renderPolyglotRecycledWindow(host, [{ code: "ar", iso639_3: "ara", displayLabel: "العربية" }], { targetDoc: doc });
  assert.match(created[0].innerHTML, /<bdi dir="auto">/);

  const dec = renderDecoupledLanguageSelectorHtml({ entries: [{ code: "ar", iso639_3: "ara", displayLabel: "العربية" }], activeLang: "ar", uiLocale: "es" });
  assert.match(dec, /<bdi dir="auto">/);
});

test("SLICE_EKO_HIG13_08_11: Purified Aa, decoupled App Lang & Register, R11 no static draft langs, single print CTA", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.ok((html.match(/<[a-zA-Z][^>]*>/g) || []).length <= 750);
  assert.doesNotMatch(html, /<option value="aud">/);
  assert.doesNotMatch(html, /<option value="kgv">/);

  assert.equal((html.match(/id="ulsTriggerBtn"/g) || []).length, 1, "Unico selector ULS de idioma app");
  assertRegisterSelectorContract(html);
  assert.doesNotMatch(html, /id="desktopContextActionsBar"/);
  assert.match(html, /id="bibleEasyDrawer"/);
  assert.match(html, /<main id="bibleSovereignSection"/);
  assert.ok((html.match(/<details\b/g) || []).length <= 18);

  const doseSlice = html.slice(html.indexOf('id="doseScopeSelect"'), html.indexOf("</select>", html.indexOf('id="doseScopeSelect"')));
  assert.match(doseSlice, /value="preset:evangelios4"/);
  assert.equal((doseSlice.match(/Biblia completa/gi) || []).length, 1);

  const compactPortals = renderCompactPdfPortalsSelectHtml(renderStaticPdfPortalsHtml("es", "es"), "es");
  assert.doesNotMatch(compactPortals, /class="btn-modal-action"/);
});
