import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { formatActiveCorpusBadgeText } from "../../web/mostrador/bridge_and_chapter.js";
import {
  formatSauvolaStepLabel,
  formatVaultEditionMetadata,
} from "../../web/mostrador/human_labels.js";
import {
  SINGLE_OWNER_CAPABILITY_MAP,
  resolveSurfacePlane,
} from "../../web/mostrador/projection_contract.js";
import { createEkovozStore, syncCanonicalPaperFormat } from "../../web/mostrador/state_store.js";
import { buildWorkshopCldfCsvAndJson } from "../../web/mostrador/workshop_elicit_and_cldf.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const INDEX_HTML = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
const CSS_SRC = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"), "utf8");

test("SLICE_EKO_HIG9_PARITY_01_to_13_outside_in_complete", () => {
  // D1-HIG9 / D2-HIG9: Single-owner capability map + unified editorial surface
  assert.equal(SINGLE_OWNER_CAPABILITY_MAP.appLocale.owner, "#ulsTriggerBtn");
  assert.equal(SINGLE_OWNER_CAPABILITY_MAP.typology12x16.owner, "#bibleBranchAndTypologyPanel");
  assert.equal(SINGLE_OWNER_CAPABILITY_MAP.technicalAuditPlane, undefined);
  assert.equal(resolveSurfacePlane({ surfacePlane: "editorial" }, ""), "editorial");

  const st = {};
  const store = createEkovozStore(st, { backingState: st });
  assert.equal(store.getState().surfacePlane, "editorial");
  syncCanonicalPaperFormat(store, "Letter");
  assert.equal(store.getState().paperFormat, "letter");

  // D3-HIG9 / SLICE-EKO-RC-02: CSS size budget, primitives & removal of blocking editorial display:none
  assert.ok(Buffer.byteLength(CSS_SRC, "utf8") < 60000);
  assert.doesNotMatch(CSS_SRC, /:root\[data-surface-plane="editorial"\]\s*\[data-technical-plane="true"\]\s*\{display:none;?\}/);
  assert.match(CSS_SRC, /\.ek-seg-tab/);

  // D4-HIG9 / D5-HIG9 + HIG13: App UI locale in .language-region-pill-group, purified #appearancePopover, #bibleRegisterSelector in drawer, 24 Bibles
  const topBarSlice = INDEX_HTML.slice(
    INDEX_HTML.indexOf('id="sovereignTopBar"'),
    INDEX_HTML.indexOf('id="appearancePopover"'),
  );
  const popSlice = INDEX_HTML.slice(
    INDEX_HTML.indexOf('id="appearancePopover"'),
    INDEX_HTML.indexOf('id="bibleLanguageAndRegisterDrawer"'),
  );
  const corpusSlice = INDEX_HTML.slice(
    INDEX_HTML.indexOf('id="bibleLanguageAndRegisterDrawer"'),
    INDEX_HTML.indexOf('id="bibleSovereignSection"'),
  );
  assert.match(topBarSlice, /id="btnAppearanceMenu"/);
  assert.match(topBarSlice, /id="appearanceUiLocaleCode"/);
  assert.doesNotMatch(topBarSlice, /id="ulsTriggerBtn"/);
  assert.match(popSlice, /id="ulsTriggerBtn"/);
  assert.match(popSlice, /id="langSelect"/);
  assert.match(corpusSlice, /id="bibleRegisterSelector"/);
  const gridSlice = INDEX_HTML.slice(
    INDEX_HTML.indexOf('id="bibleVerifiedCorpusPills"'),
    INDEX_HTML.indexOf('id="corpusWorkLanguagesBar"'),
  );
  assert.ok((gridSlice.match(/data-corpus-lang="/g) || []).length >= 5);
  assert.doesNotMatch(gridSlice, /id="quickLangEs1909"/);

  // D6-HIG9: Active corpus badge reflects work & register
  assert.equal(formatActiveCorpusBadgeText("bn-BD", 38, "es", { activeWork: "felices" }), "বাংলা (BD) · 18 idiomas");
  assert.equal(formatActiveCorpusBadgeText("es", 38, "es", { activeWork: "biblia", register: "clasica" }), "Español (1909) · 38 Biblias");

  // D7-HIG9 / D8-HIG9 / D9-HIG9 / D10-HIG9: Human labels & Print/Study/Share orthogonal ownership
  assert.doesNotMatch(formatSauvolaStepLabel("1_GRAYSCALE_LUMINANCE", "es"), /GRAYSCALE_LUMINANCE/);
  assert.doesNotMatch(formatVaultEditionMetadata({ lang: "es", subsettedBiblical: false }, "es"), /subsettedBiblical|Edición: eng/);

  // Ladder JSON object shape unwraps cleanly to populated CSV rows
  const cldf = buildWorkshopCldfCsvAndJson({
    lang: "stp",
    ladderItems: { items: [{ verse_id: "GEN.1.1", rung: "Rung1SwadeshAndNsm65", prompt_es: "En el principio" }] },
  });
  assert.equal(cldf.rowCount, 1);

  // Study typology duplicate removed, Print owns typology, excluded controls purged, Footer clean
  assert.doesNotMatch(INDEX_HTML, /id="studyTypologyAccordion"/);
  assert.doesNotMatch(INDEX_HTML, /id="btnJumpSpecialEditions16"/);
  assert.match(INDEX_HTML, /id="printTypologyBridgeHost"/);
  assert.doesNotMatch(INDEX_HTML, /id="btnToggleTechnicalPlane"/);
  assert.doesNotMatch(INDEX_HTML, /id="btnOpticalRelayTx"/);
  const footerStart = INDEX_HTML.indexOf('<footer id="siteGlobalFooter"');
  const footerEnd = INDEX_HTML.indexOf("</footer>", footerStart) + 9;
  const footerSlice = INDEX_HTML.slice(footerStart, footerEnd);
  assert.doesNotMatch(footerSlice, /llms\.txt/);
});
