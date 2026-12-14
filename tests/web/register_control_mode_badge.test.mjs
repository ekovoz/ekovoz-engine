import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE-HIG17B-06 / OPT-B08: Passive register indicator prevents mode confusion and controls live inside Aa (#appearancePopover)", async () => {
  const {
    formatRegisterModeBadgeState,
    syncRegisterModeBadgeDom,
    mountReadingRegisterControlsInAppearance,
  } = await import("../../web/mostrador/register_control_view.js");

  const normal = formatRegisterModeBadgeState({ register: "intergeneracional", lang: "es", bridgeLang: "", uiLocale: "es" });
  assert.equal(normal.hidden, false);
  assert.equal(normal.text, "Lectura clara");

  const classic = formatRegisterModeBadgeState({ register: "clasica", lang: "es", bridgeLang: "", uiLocale: "es" });
  assert.equal(classic.hidden, false);
  assert.equal(classic.text, "Clásica 1909");

  const bilingual = formatRegisterModeBadgeState({ register: "bilingue", lang: "stp", bridgeLang: "es", uiLocale: "en" });
  assert.equal(bilingual.hidden, false);
  assert.equal(bilingual.text, "Bilingual (STP+ES)");

  const mkEl = (id) => ({
    id,
    hidden: false,
    textContent: "",
    innerHTML: "",
    value: "",
    attrs: {},
    listeners: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    removeAttribute(k) { delete this.attrs[k]; },
    addEventListener(ev, fn) { this.listeners[ev] = fn; },
  });
  const nodes = new Map([
    ["activeRegisterModeBadge", mkEl("activeRegisterModeBadge")],
    ["registerBridgeChipSlot", mkEl("registerBridgeChipSlot")],
    ["btnRegIntergeneracional", mkEl("btnRegIntergeneracional")],
    ["btnRegClasica", mkEl("btnRegClasica")],
    ["btnRegBilingue", mkEl("btnRegBilingue")],
    ["bibleBridgeLangSelect", mkEl("bibleBridgeLangSelect")],
  ]);
  const doc = { getElementById: (id) => nodes.get(id) || null };
  const state = { lang: "stp", register: "intergeneracional", bridgeLang: "", availableBooksCount: 27, ssotEntry: { country: "MX" }, uiLocale: "es" };
  let popOpened = false;
  let lastNav = null;

  mountReadingRegisterControlsInAppearance({
    state,
    targetDoc: doc,
    getEl: (id) => nodes.get(id) || null,
    navigate: async (patch) => {
      lastNav = patch;
      Object.assign(state, patch);
    },
    openAppearancePopover: () => { popOpened = true; },
  });

  assert.equal(nodes.get("activeRegisterModeBadge").hidden, false);
  assert.match(nodes.get("activeRegisterModeBadge").textContent, /Lectura clara/);
  assert.equal(nodes.get("btnRegIntergeneracional").attrs["aria-pressed"], "true");
  assert.equal(nodes.get("btnRegClasica").attrs["aria-pressed"], "false");
  assert.match(nodes.get("registerBridgeChipSlot").innerHTML, /data-bridge-recommend="es"/);

  await nodes.get("btnRegClasica").listeners.click();
  assert.equal(lastNav.register, "clasica");
  assert.equal(nodes.get("activeRegisterModeBadge").hidden, false);
  assert.match(nodes.get("activeRegisterModeBadge").textContent, /Clásica 1909/);
  assert.equal(nodes.get("btnRegClasica").attrs["aria-pressed"], "true");
  assert.equal(nodes.get("btnRegIntergeneracional").attrs["aria-pressed"], "false");
  assert.equal(popOpened, false);

  syncRegisterModeBadgeDom(doc, (id) => nodes.get(id) || null, {
    lang: "es",
    register: "intergeneracional",
    bridgeLang: "",
    availableBooksCount: 66,
    uiLocale: "es",
  });
  assert.equal(nodes.get("activeRegisterModeBadge").hidden, false);
  assert.match(nodes.get("activeRegisterModeBadge").textContent, /Lectura clara/);
  assert.equal(nodes.get("registerBridgeChipSlot").hidden, true);

  const html = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const appPopStart = html.indexOf('id="appearancePopover"');
  const langDialogStart = html.indexOf('id="languagePickerDialog"');
  const regSelIdx = html.indexOf('id="bibleRegisterSelector"');
  const orthoIdx = html.indexOf('id="bibleOrthographyPills"');
  assert.ok(langDialogStart > appPopStart, "#languagePickerDialog debe situarse fuera de <header> y después de #appearancePopover");
  assert.ok(regSelIdx > appPopStart && regSelIdx < langDialogStart, "#bibleRegisterSelector debe residir dentro de #appearancePopover (Aa)");
  assert.ok(orthoIdx > appPopStart && orthoIdx < langDialogStart, "#bibleOrthographyPills debe residir dentro de #appearancePopover (Aa)");
  assert.match(html, /<span[^>]*id="activeRegisterModeBadge"[^>]*passive-register-indicator/);
  assert.match(html, /id="linkOpenCensusFromFunnel"[^>]*href="datos\/#censo"/);
  assert.doesNotMatch(html, /Biblias listas \(100\)|Biblias verificadas \(100\)|"100 Verified Bibles/);
});

test("SLICE-OPT-B08: Critical JS module LOC ceilings stay strictly bounded", () => {
  const mostradorLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.js"), "utf8").split(/\r?\n/).length;
  const stageBindingsLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/stage_dom_bindings.js"), "utf8").split(/\r?\n/).length;
  const drawerPrintLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_print.js"), "utf8").split(/\r?\n/).length;
  const workPluginsLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/work_plugins.js"), "utf8").split(/\r?\n/).length;
  const regViewLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/register_control_view.js"), "utf8").split(/\r?\n/).length;

  assert.ok(mostradorLoc < 1200, `web/mostrador.js LOC=${mostradorLoc} must be < 1200`);
  assert.ok(stageBindingsLoc < 840, `stage_dom_bindings.js LOC=${stageBindingsLoc} must be < 840`);
  assert.ok(drawerPrintLoc < 750, `drawer_print.js LOC=${drawerPrintLoc} must be < 750`);
  assert.ok(workPluginsLoc <= 280, `work_plugins.js LOC=${workPluginsLoc} must be <= 280`);
  assert.ok(regViewLoc <= 180, `register_control_view.js LOC=${regViewLoc} must be <= 180`);
});
