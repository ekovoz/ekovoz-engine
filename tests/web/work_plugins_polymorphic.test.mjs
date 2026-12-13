import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  REQUIRED_PLUGIN_PORTS,
  getWorkPlugin,
  listWorkPlugins,
  registerWorkPlugin,
} from "../../web/mostrador/work_plugins.js";
import { renderArchiveFullEditionsSummaryHtml } from "../../web/mostrador/print_page_contour_preview.js";
import { renderEvangeliosPrintSheetHtml } from "../../web/mostrador/evangelios_v2_print_sheet.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE-OPT-A07: WorkPlugin 4-port contract scales O(1) to N+1 synthetic work", () => {
  const baseline = listWorkPlugins().map((p) => p.workId);
  assert.deepEqual(baseline.slice(0, 3), ["biblia", "felices", "evangelios"]);

  for (const id of ["biblia", "felices", "evangelios"]) {
    const p = getWorkPlugin(id);
    for (const port of REQUIRED_PLUGIN_PORTS) {
      assert.equal(typeof p[port], "function", `Work '${id}' must expose ${port}()`);
    }
  }

  const mockCalls = [];
  const mock = registerWorkPlugin({
    workId: "salterio_mock",
    sectionId: "salterioSection",
    tabButtonId: "tabWorkSalterio",
    langCatalogKey: "salterio",
    mountStage: (ctx) => { mockCalls.push(["stage", ctx?.workId]); return { ok: true }; },
    mountPrint: (ctx) => { mockCalls.push(["print", ctx?.workId]); return { ok: true }; },
    mountStudy: () => ({ ok: true }),
    mountShare: () => ({ ok: true }),
  });
  assert.equal(getWorkPlugin("salterio_mock"), mock);
  mock.mountStage({ workId: "salterio_mock" });
  mock.mountPrint({ workId: "salterio_mock" });
  assert.equal(mockCalls.length, 2);
});

test("SLICE-OPT-A10: evangeliosPlugin.mountPrint renders real 1..N/4N sheet without dead toggle-print clicks", async () => {
  const nodes = new Map();
  const sheetChildren = [];
  const mkEl = (id, tag = "div") => {
    const listeners = new Map();
    return {
      id,
      tagName: tag.toUpperCase(),
      hidden: false,
      innerHTML: "",
      attrs: {},
      children: [],
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
      insertAdjacentElement(_pos, child) { sheetChildren.push(child); child.parentNode = this; },
      insertBefore(child) { sheetChildren.push(child); child.parentNode = this; },
      addEventListener(ev, fn) { listeners.set(ev, fn); },
      querySelector(sel) {
        if (sel.includes("data-eva-print-action")) return this.innerHTML.includes("data-eva-print-action") ? {} : null;
        return null;
      },
    };
  };
  const sheetEl = mkEl("biblePrintEditionsSheet", "section");
  nodes.set("biblePrintEditionsSheet", sheetEl);

  const fakeDoc = {
    getElementById: (id) => nodes.get(id) || null,
    createElement: (tag) => {
      const el = mkEl("", tag);
      return new Proxy(el, {
        set(target, prop, val) {
          target[prop] = val;
          if (prop === "id" && val) nodes.set(val, target);
          return true;
        },
      });
    },
  };

  const plugin = getWorkPlugin("evangelios");
  const res = plugin.mountPrint({
    state: {
      activeWork: "evangelios",
      lang: "es",
      uiLocale: "es",
      evangeliosArchiveIndex: {
        editions: {
          es: [{ label: "Marcos 1..N A4", archive_pdf_url: "https://archive.org/download/eva-es/mrk.pdf" }],
        },
      },
    },
    targetDoc: fakeDoc,
    getEl: (id) => nodes.get(id) || null,
    dispatchWorker: async () => ({ url: "blob:eva" }),
    renderPrintSheet: renderEvangeliosPrintSheetHtml,
  });
  assert.equal(res.mounted, true);
  assert.equal(sheetEl.getAttribute("data-print-work-mode"), "evangelios");
  const hostedHost = nodes.get("evangeliosHostedPrintSheetHost");
  assert.ok(hostedHost, "Expected #evangeliosHostedPrintSheetHost created inside sheet");
  assert.match(hostedHost.innerHTML, /data-eva-set="binding:book-a4"/);
  assert.match(hostedHost.innerHTML, /https:\/\/archive\.org\/download\/eva-es\/mrk\.pdf/);
  assert.match(hostedHost.innerHTML, /data-work-print-toggle-bible="true"/);
});

test("SLICE-OPT-A11: renderArchiveFullEditionsSummaryHtml handles 218+ object-keyed Archive.org entries", () => {
  const archiveJson = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, "web/data/archive_full_editions.json"), "utf8"),
  );
  assert.ok(Object.keys(archiveJson.editions || {}).length >= 218);

  const htmlEs = renderArchiveFullEditionsSummaryHtml(archiveJson, "es", "es");
  assert.match(htmlEs, /https:\/\/archive\.org\/download\/ekovoz-bible-/);
  assert.doesNotMatch(htmlEs, /sha256:/);
  assert.match(htmlEs, /MB/);

  const htmlArr = renderArchiveFullEditionsSummaryHtml(
    { total_editions: 1, editions: [{ lang: "en", title: "Legacy Array Edition", url: "https://archive.org/download/x/x.pdf" }] },
    "en",
    "en",
  );
  assert.match(htmlArr, /Legacy Array Edition/);
});

test("SLICE-HIG17A-02: createWorkPluginHost mounts exclusively with AbortController teardown and retries on load failure", async () => {
  const { createWorkPluginHost } = await import("../../web/mostrador/work_plugin_host.js");
  const signals = [];
  let unmounts = 0;
  let loadAttempts = 0;

  const registry = {
    biblia: {
      workId: "biblia",
      mountStage(ctx) {
        signals.push({ workId: "biblia", signal: ctx.signal });
        return { unmount: () => { unmounts += 1; } };
      },
    },
    flaky: {
      workId: "flaky",
      async load() {
        loadAttempts += 1;
        if (loadAttempts === 1) throw new Error("Simulated 2G timeout");
        return {
          mountStage(ctx) {
            signals.push({ workId: "flaky", signal: ctx.signal });
            return { mounted: true };
          },
        };
      },
    },
  };

  const host = createWorkPluginHost({ resolvePlugin: (id) => registry[id] });
  const r1 = await host.activateWork("biblia", {});
  assert.equal(r1.mounted, true);
  assert.equal(host.getActiveWorkId(), "biblia");
  assert.equal(r1.signal.aborted, false);

  await assert.rejects(() => host.activateWork("flaky", {}), /Simulated 2G timeout/);
  assert.equal(signals[0].signal.aborted, true, "Previous mount signal must abort on switch");
  assert.equal(unmounts, 1);

  const r2 = await host.activateWork("flaky", {});
  assert.equal(r2.mounted, true);
  assert.equal(loadAttempts, 2, "Failed lazy load must evict cache so next attempt succeeds");
});

test("SLICE-HIG17B-02_05: Felices direct PDF mount removes routed-to-print and alternates cleanly biblia->felices->evangelios->biblia", async () => {
  const studyBtn = { hidden: false };
  const fieldBtn = { hidden: false };
  const pdfGroup = { hidden: true, removeAttribute: (a) => { if (a === "hidden") pdfGroup.hidden = false; } };
  const sec = { hidden: true, attrs: {}, setAttribute: (k, v) => { sec.attrs[k] = v; }, querySelector: () => pdfGroup };
  const byId = {
    felicesSovereignSection: sec,
    bibleSovereignSection: { hidden: false, setAttribute() {} },
    evangeliosSovereignSection: { hidden: false, setAttribute() {} },
    bibleEasyDrawer: studyBtn,
    btnOpenFieldWorkshopSheet: fieldBtn,
  };
  let popClosed = 0;
  const ctx = {
    targetDoc: { getElementById: (id) => byId[id] || null },
    getEl: (id) => byId[id] || null,
    state: { activeWork: "biblia", closeAppearancePopover: () => { popClosed += 1; } },
  };
  const fel = getWorkPlugin("felices");
  const stRes = fel.mountStage(ctx);
  assert.equal(stRes.directPdfVisible, true);
  assert.equal(stRes.routedToPrint, false);
  assert.equal(pdfGroup.hidden, false);
  assert.equal(studyBtn.hidden, true);
  assert.equal(fieldBtn.hidden, true);
  assert.equal(popClosed, 1);

  const eva = getWorkPlugin("evangelios");
  eva.mountStage(ctx);
  assert.equal(studyBtn.hidden, true);

  const bib = getWorkPlugin("biblia");
  bib.mountStage(ctx);
  assert.equal(studyBtn.hidden, false);
  assert.equal(fieldBtn.hidden, false);
});
