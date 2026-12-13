import assert from "node:assert/strict";

export function assertIntentTriggerPresent(html, intent) {
  assert.match(
    html,
    new RegExp(`data-intent="${intent}"|data-open=`),
    `Missing semantic trigger for intent="${intent}"`,
  );
}

export function assertCapabilityPresent(html, capabilityId) {
  assert.match(
    html,
    new RegExp(`data-capability="${capabilityId}"`),
    `Missing semantic capability marker data-capability="${capabilityId}"`,
  );
}

export function assertRegisterSelectorContract(html) {
  const headerEnd = html.indexOf('id="bibleSovereignSection"');
  assert.ok(headerEnd > 0, "Missing primary stage #bibleSovereignSection");
  const chromeSlice = html.slice(0, headerEnd);
  assert.match(chromeSlice, /id="bibleRegisterSelector"/, "Reading register control must live in top chrome/popover");
  assert.match(chromeSlice, /id="btnRegClasica"/, "Classic 1909 register trigger missing");
  assert.match(chromeSlice, /id="bibleBridgeLangSelect"/, "Bridge language selector missing");
  assert.doesNotMatch(
    chromeSlice.slice(Math.max(0, chromeSlice.indexOf('id="bibleLanguageAndRegisterDrawer"'))),
    /id="langSelect"/,
    "App locale selector (#langSelect) must not leak into Corpus Language Drawer",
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
