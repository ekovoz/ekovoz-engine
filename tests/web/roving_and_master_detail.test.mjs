import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  attachRovingTabindex,
  bindTopLayerDialogInspector,
  enforceAccordionDisclosureBudget,
  renderWordMasterDetailHtml,
} from "../../web/mostrador/roving_and_master_detail.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

function createRovingMockItem(id, { selected = false, disabled = false } = {}) {
  const attrs = {
    role: "tab",
    "aria-selected": selected ? "true" : "false",
    tabindex: selected ? "0" : "-1",
  };
  return {
    id,
    disabled,
    hidden: false,
    focused: false,
    attrs,
    getAttribute(k) { return attrs[k] ?? null; },
    setAttribute(k, v) { attrs[k] = String(v); },
    hasAttribute(k) { return Object.prototype.hasOwnProperty.call(attrs, k); },
    focus() { this.focused = true; },
    closest(sel) { return sel.includes("tab") ? this : null; },
  };
}

test("SLICE_EKO_HIG15_09: attachRovingTabindex supports ArrowRight/ArrowLeft/Home/End and skips disabled without MutationObserver", () => {
  const src = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/roving_and_master_detail.js"), "utf8");
  assert.doesNotMatch(src, /new\s+MutationObserver/);

  const items = [
    createRovingMockItem("t0", { selected: true }),
    createRovingMockItem("t1", { disabled: true }),
    createRovingMockItem("t2"),
  ];
  const listeners = new Map();
  const container = {
    querySelectorAll: () => items,
    addEventListener: (ev, fn) => listeners.set(ev, fn),
    removeEventListener: (ev) => listeners.delete(ev),
  };

  const ctrl = attachRovingTabindex(container, '[role="tab"]');
  assert.ok(ctrl);
  assert.equal(items[0].getAttribute("tabindex"), "0");
  assert.equal(items[1].getAttribute("tabindex"), "-1");
  assert.equal(items[2].getAttribute("tabindex"), "-1");

  const onKeyDown = listeners.get("keydown");
  let prevented = 0;
  // ArrowRight from t0 skips disabled t1 -> focuses t2
  onKeyDown({ key: "ArrowRight", target: items[0], preventDefault() { prevented += 1; } });
  assert.equal(items[2].getAttribute("tabindex"), "0");
  assert.equal(items[0].getAttribute("tabindex"), "-1");
  assert.equal(items[2].focused, true);

  // Home returns to t0
  onKeyDown({ key: "Home", target: items[2], preventDefault() { prevented += 1; } });
  assert.equal(items[0].getAttribute("tabindex"), "0");

  // End jumps to t2
  onKeyDown({ key: "End", target: items[0], preventDefault() { prevented += 1; } });
  assert.equal(items[2].getAttribute("tabindex"), "0");
  assert.equal(prevented, 3);
});

test("SLICE_EKO_HIG15_09B: renderWordMasterDetailHtml projects horizontal strip + single 15-col detail card", () => {
  const html = renderWordMasterDetailHtml(
    [
      {
        surface: "Ἐν",
        strongId: "G1722",
        descriptors: [
          { key: "strong", label: "Strong", value: "G1722" },
          { key: "pos", label: "POS", value: "Prep" },
        ],
      },
      {
        surface: "ἀρχῇ",
        strongId: "G746",
        descriptors: [{ key: "strong", label: "Strong", value: "G746" }],
      },
    ],
    1,
    { isEn: true },
  );
  assert.match(html, /role="tablist"/);
  assert.match(html, /data-master-idx="1"[^>]*aria-selected="true"/);
  assert.match(html, /<strong>ἀρχῇ<\/strong>/);
  assert.match(html, /data-md-nav="prev"/);
});

test("SLICE_H17A_17: bindTopLayerDialogInspector enforces Escape/backdrop & <= 8 open details", () => {
  const details = Array.from({ length: 10 }, () => ({ tagName: "DETAILS", open: true, hidden: false }));
  const listeners = new Map();
  let triggerFocused = false;
  const triggerEl = { focus() { triggerFocused = true; } };
  const dialogEl = {
    open: false,
    attrs: {},
    showModal() { this.open = true; },
    close() { this.open = false; },
    setAttribute(k, v) { this.attrs[k] = String(v); },
    removeAttribute(k) { delete this.attrs[k]; },
    addEventListener(ev, fn) { listeners.set(ev, fn); },
    removeEventListener(ev) { listeners.delete(ev); },
    querySelectorAll: () => details,
  };
  const ctl = bindTopLayerDialogInspector(dialogEl, { triggerEl, maxOpenDetails: 8 });
  assert.ok(ctl);
  ctl.open();
  assert.equal(ctl.isOpen(), true);
  assert.equal(details.filter((d) => d.open).length, 8);
  listeners.get("cancel")?.({ preventDefault() { } });
  assert.equal(ctl.isOpen(), false);
  assert.equal(triggerFocused, true);
  assert.equal(enforceAccordionDisclosureBudget(dialogEl, 8) <= 8, true);
});
