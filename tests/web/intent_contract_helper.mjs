import assert from "node:assert/strict";

export function assertRegisterSelectorContract(html) {
  const headerEnd = html.indexOf('id="bibleSovereignSection"');
  assert.ok(headerEnd > 0, "Missing primary stage #bibleSovereignSection");
  const chromeSlice = html.slice(0, headerEnd);
  assert.match(chromeSlice, /id="languagePickerDialog"/, "Language picker dialog missing outside <header>");
  assert.match(chromeSlice, /id="bibleRegisterSelector"/, "Reading register control missing");
  assert.match(chromeSlice, /id="btnRegClasica"/, "Classic 1909 register trigger missing");
  assert.match(chromeSlice, /id="bibleBridgeLangSelect"/, "Bridge language selector missing");
  const appearanceStart = chromeSlice.indexOf('id="appearancePopover"');
  const appearanceEnd = chromeSlice.indexOf('</header>', appearanceStart);
  assert.match(
    chromeSlice.slice(appearanceStart, appearanceEnd),
    /id="bibleRegisterSelector"/,
    "Reading register & orthography controls belong inside Aa (#appearancePopover)",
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
