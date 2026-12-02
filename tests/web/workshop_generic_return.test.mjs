import test from "node:test";
import assert from "node:assert/strict";
import {
  buildGithubPatchIssueUrl,
  formatHumanReviewSummaryText,
  renderImproveDrawerHtml,
  renderWorkshopSubmitTrayHtml,
} from "../../web/mostrador/mejorar_renderers.js";
import {
  clearWorkshopTray,
  loadWorkshopTray,
} from "../../web/mostrador/workshop_inbox_client.js";
import { bindImproveFormControlsInDrawer } from "../../web/mostrador/drawer_workshop.js";

test("buildGithubPatchIssueUrl emits [EKOVOZ-PATCH] title and valid TOML body", () => {
  const url = buildGithubPatchIssueUrl({
    lang: "ron",
    ref: "JHN.3.16",
    strongId: "G26",
    oldSurface: "iubire veche",
    newSurface: "dragoste curată",
    note: "Natural Romanian register",
    uiLocale: "en",
  });
  assert.ok(url.startsWith("https://github.com/ekovoz/ekovoz/issues/new?"));
  const parsed = new URL(url);
  assert.equal(parsed.searchParams.get("labels"), "community-batch");
  assert.equal(parsed.searchParams.get("title"), "[EKOVOZ-BATCH] [ron] (1 items)");
  const body = parsed.searchParams.get("body") || "";
  assert.match(body, /"version": "ekovoz-batch-v1"/);
  assert.match(body, /"lang": "ron"/);
  assert.match(body, /"ref": "JHN\.3\.16"/);
  assert.match(body, /"strong_id": "G26"/);
  assert.match(body, /"old_text": "iubire veche"/);
  assert.match(body, /"new_text": "dragoste curată"/);
  assert.match(body, /"note": "Natural Romanian register"/);
});

test("formatHumanReviewSummaryText renders anonymous batch review summary", () => {
  const summary = formatHumanReviewSummaryText({
    lang: "stp",
    reviews: [{ ref: "MAT.5.3", status: "approved", oldText: "Ji'x kai'ñ" }],
    uiLocale: "es",
  });
  assert.match(summary, /STP/);
  assert.match(summary, /MAT\.5\.3/);
});

test("renderImproveDrawerHtml and renderWorkshopSubmitTrayHtml expose WSH1 tray and direct GitHub link", () => {
  const drawerHtml = renderImproveDrawerHtml({
    lang: "vie",
    locale: "en",
    ref: "JHN.1.1",
    osis: "JHN.1.1",
    strongId: "G3056",
    currentSurface: "Ngôi Lời",
    newSurface: "Lời Hằng Sống",
  });
  assert.match(drawerHtml, /id="improveOldSurfaceInput"/);
  assert.match(drawerHtml, /id="improveNewSurfaceInput"/);
  assert.match(drawerHtml, /id="btnAddSuggestionToTray"/);

  const trayHtml = renderWorkshopSubmitTrayHtml({
    lang: "vie",
    uiLocale: "en",
    trayItems: [
      {
        id: "wsh_1",
        kind: "suggestion",
        lang: "vie",
        ref: "JHN.1.1",
        old_text: "Ngôi Lời",
        new_text: "Lời Hằng Sống",
        reason_tag: "naturalness",
        note: "Natural wording",
      },
    ],
  });
  assert.match(trayHtml, /id="btnSubmitWorkshopBatch"/);
  assert.doesNotMatch(trayHtml, /id="linkWorkshopDirectGithub"/);
  assert.match(trayHtml, /id="linkWorkshopOpenDataPortal"/);
});

test("bindImproveFormControlsInDrawer enqueues anonymous suggestion into session tray", () => {
  clearWorkshopTray();
  const listeners = new Map();
  const makeEl = (id, extras = {}) => ({
    id,
    attrs: {},
    hidden: false,
    textContent: "",
    ...extras,
    setAttribute(k, v) {
      this.attrs[k] = String(v);
      if (k === "hidden") this.hidden = true;
    },
    removeAttribute(k) {
      delete this.attrs[k];
      if (k === "hidden") this.hidden = false;
    },
    addEventListener(type, fn) {
      listeners.set(`${id}:${type}`, fn);
    },
  });
  const docElements = new Map([
    ["improveOldSurfaceInput", makeEl("improveOldSurfaceInput", { value: "staré znění" })],
    ["improveNewSurfaceInput", makeEl("improveNewSurfaceInput", { value: "nové znění" })],
    ["improveReasonSelect", makeEl("improveReasonSelect", { value: "naturalness" })],
    ["improveNoteInput", makeEl("improveNoteInput", { value: "Claridad pastoral" })],
    ["workshopValidationNotice", makeEl("workshopValidationNotice")],
    ["btnAddSuggestionToTray", makeEl("btnAddSuggestionToTray")],
    ["btnApproveVerseReview", makeEl("btnApproveVerseReview")],
  ]);
  const targetDoc = {
    getElementById: (id) => docElements.get(id) || null,
  };
  let refreshedStatus = null;
  const state = {
    lang: "es",
    book: "ROM",
    chapter: 8,
    verse: 28,
    uiLocale: "es",
    activeStrongId: "G26",
    refreshWorkshopSubmitTray(msg) {
      refreshedStatus = msg;
    },
  };
  try {
    bindImproveFormControlsInDrawer(null, { state, targetDoc, getEl: (id, d) => d.getElementById(id) });
    const addHandler = listeners.get("btnAddSuggestionToTray:click");
    assert.equal(typeof addHandler, "function");
    addHandler();
    const tray = loadWorkshopTray().filter((it) => it.lang === "es" && it.ref === "ROM.8.28");
    assert.equal(tray.length, 1);
    assert.equal(tray[0].new_text, "nové znění");
    assert.equal(refreshedStatus, "");
  } finally {
    clearWorkshopTray();
  }
});
