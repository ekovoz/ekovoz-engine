import assert from "node:assert/strict";

export function assertRegisterSelectorContract(html) {
  const headerEnd = html.indexOf('id="bibleSovereignSection"');
  assert.ok(headerEnd > 0, "Missing primary stage #bibleSovereignSection");
  const chromeSlice = html.slice(0, headerEnd);
  assert.match(chromeSlice, /id="languagePickerDialog"/, "Language picker dialog missing outside <header>");
  assert.match(chromeSlice, /id="bibleRegisterSelector"/, "Reading register control missing");
  assert.match(chromeSlice, /id="btnRegClasica"/, "Classic 1909 register trigger missing");
  assert.match(chromeSlice, /id="bibleBridgeLangSelect"/, "Bridge language selector missing");
  const pickerStart = chromeSlice.indexOf('id="languagePickerDialog"');
  const pickerEnd = chromeSlice.indexOf('</dialog>', pickerStart);
  assert.match(
    chromeSlice.slice(pickerStart, pickerEnd),
    /id="bibleRegisterSelector"/,
    "Reading register & orthography controls belong inside #languagePickerDialog (SLICE-EKO-B13)",
  );
  const appearanceStart = chromeSlice.indexOf('id="appearancePopover"');
  const appearanceEnd = chromeSlice.indexOf('id="languagePickerDialog"', appearanceStart);
  assert.doesNotMatch(
    chromeSlice.slice(appearanceStart, appearanceEnd),
    /id="bibleRegisterSelector"/,
    "Aa (#appearancePopover) must remain visual-only (SLICE-EKO-B13)",
  );
  assert.doesNotMatch(
    chromeSlice.slice(appearanceStart, appearanceEnd),
    /id="langSelect"/,
    "App locale selector #langSelect must remain inside #languagePickerDialog",
  );
}

export function assertNonOcclusiveStudioActivation(resultOrDom) {
  assert.ok(resultOrDom, "Missing ?layer=studio activation result");
  assert.equal(Boolean(resultOrDom.hasDialogOpen), false, "?layer=studio must never open a blocking <dialog>");
  const active = Boolean(
    resultOrDom.nonOcclusive
      || resultOrDom.mounted
      || resultOrDom.redirectedDatos
      || resultOrDom.activeSheet,
  );
  assert.equal(active, true, "Expected non-occlusive routing to /datos/, active sheet, or legacy host");
}

const GHOST_DOM_IDS_DEB_HIG20_01 = Object.freeze([
  "felicesSocraticWonderCard",
  "stpLexiconSearchInput",
  "bibleCalibrationAndAuditSheet",
  "externalAudit8LocksPanel",
  "studyDeepCorpusMetricsDetails",
  "tallerCc0DownloadsDetails",
  "shareOfflinePacksDetails",
  "stpLexiconExplorerHost",
  "direct14Plus2TechControls",
  "desktopContextActionsBar",
  "dosisHarelSubtabsBar",
  "bibleProgressiveSheetDoors",
  "evangeliosHostedPrintSheetHost",
  "btnWorkshopSubtabLadder",
]);

export function assertNoGhostContractTokens(serializedContract, label = "contract") {
  const haystack = String(serializedContract || "");
  for (const ghostId of GHOST_DOM_IDS_DEB_HIG20_01) {
    assert.equal(
      haystack.includes(ghostId),
      false,
      `DEB-HIG20-01: Ghost ID #${ghostId} must be purged from ${label}`,
    );
  }
}

export function assertSingleOwnerCapabilityContract(capabilityMap = {}, contractsList = []) {
  assert.ok(capabilityMap && typeof capabilityMap === "object", "SINGLE_OWNER_CAPABILITY_MAP must exist");
  const entries = Array.isArray(contractsList)
    ? contractsList
    : contractsList && typeof contractsList === "object"
      ? Object.values(contractsList)
      : [];
  assert.ok(entries.length > 0, "SINGLE_OWNER_CAPABILITY_CONTRACTS must be non-empty");
  for (const c of entries) {
    assert.ok(c.selector || c.canonicalOwner, `Contract missing selector/canonicalOwner: ${JSON.stringify(c)}`);
  }
}
