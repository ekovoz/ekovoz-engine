import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { INTENT_LAYER_CONTRACT, validateTwoLayerContract } from "../../web/mostrador/projection_contract.js";
import { formatEditorialTraditionLabel, formatHumanMetricLabel, formatIsoLangPillBadge } from "../../web/mostrador/human_labels.js";
import { renderAnalyticalThermometerHtml, applySpanish21DiachronicRegister } from "../../web/mostrador/diachronic_register.js";
import { renderCascadeAndLadderHtml, renderWorkshopSubmitTrayHtml } from "../../web/mostrador/mejorar_renderers.js";
import { renderElicitSessionCardHtml, renderModernizeRegisterDiffHtml, bindElicitAndModernizeControls } from "../../web/mostrador/workshop_elicit_and_cldf.js";
import { renderStaticPdfPortalsHtml } from "../../web/mostrador/dosis.js";
import { renderEditorialProvenanceCardHtml } from "../../web/mostrador/provenance_and_support_panel.js";
import { renderProgressiveTwoStrataDiglossicBridge } from "../../web/mostrador/diglossic_chapter_renderer.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("HIG7_SLICE_01_15: Two-layer contract <= 18 details, zero forbidden jargon, and interactive parity", async () => {
  assert.equal(INTENT_LAYER_CONTRACT.maxProdDetails, 18);
  assert.equal(INTENT_LAYER_CONTRACT.requireInteractiveFlow, true);
  assert.equal(validateTwoLayerContract(18).valid, true);
  assert.equal(validateTwoLayerContract(19).valid, false);

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const staticDetailsCount = (indexHtml.match(/<details\b/g) || []).length;
  assert.ok(staticDetailsCount <= INTENT_LAYER_CONTRACT.maxProdDetails, `index.html <details> (${staticDetailsCount}) must stay <= 18`);
  assert.doesNotMatch(indexHtml, /id="btnCalculateImposition"|id="btnCalculateLayout"/);
  assert.doesNotMatch(indexHtml, /🇲🇽|🇺🇸|🇧🇷|🇫🇷|🇮🇱/);
  assert.match(indexHtml, /id="doseScopeSelect"/);

  assert.match(formatHumanMetricLabel("eipen_l", 84.5, "es"), /Fluidez contemporánea: 84\.5/);
  assert.equal(formatEditorialTraditionLabel("ProtestantKjv", "es"), "Edición clásica (66 libros)");
  assert.match(formatIsoLangPillBadge("ES", "Español"), /class="ek-iso-tag">ES<\/span>\s*Español/);

  const thermoHtml = renderAnalyticalThermometerHtml({
    verses: ["En el principio creó Dios los cielos y la tierra."],
    bookCode: "GEN",
    osisRef: "GEN.1.1",
    includeInlineSubstitutionsDetails: true,
    uiLocale: "es",
  });
  const capa1Thermo = thermoHtml.split("<details")[0].replace(/<[^>]+>/g, " ");
  assert.doesNotMatch(capa1Thermo, /Eipen L=|AoA=|Prev=|MDD=|0 aplic\./i);

  const queueHtml = renderCascadeAndLadderHtml({ lang: "es", uiLocale: "es" });
  const trayHtml = renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] });
  assert.doesNotMatch(queueHtml + trayHtml, /🇲🇽|🇺🇸|🇮🇱/);
  assert.match(trayHtml, /id="workshopSubmitPanel"/);

  const items = [
    { verse_id: "GEN.3.1", rung: "Rung1SwadeshAndNsm65", prompt_es: "Item 1", marginal_gain_bits: 60 },
    { verse_id: "ROM.1.16", rung: "Rung2MorphosyntaxAndTamValence", prompt_es: "Item 2", marginal_gain_bits: 55 },
  ];
  const card1 = renderElicitSessionCardHtml(items, "es", { index: 0 });
  const card2 = renderElicitSessionCardHtml(items, "es", { index: 1 });
  assert.match(card1, /1\/2 · GEN\.3\.1/);
  assert.match(card2, /2\/2 · ROM\.1\.16/);

  const diffOut = { innerHTML: "" };
  const proposeInp = { value: "" };
  const handlers = {};
  const tallerHost = { addEventListener(ev, fn) { handlers[ev] = fn; } };
  const st = { uiLocale: "es", elicitSessionIndex: 0 };
  let refreshed = 0;
  let switchedPatch = 0;
  bindElicitAndModernizeControls({
    state: st,
    targetDoc: {},
    getEl: (id) => (id === "tallerArtifactsCatalog" ? tallerHost : id === "workshopModernizeDiffOut" ? diffOut : id === "improveProposedSurfaceInput" ? proposeInp : null),
    modernizeFn: applySpanish21DiachronicRegister,
    refreshFn: () => { refreshed += 1; },
    switchToPatchFn: () => { switchedPatch += 1; },
  });
  handlers.click({ target: { closest: (sel) => (sel === "[data-elicit-step]" ? { getAttribute: () => "1" } : null) } });
  assert.equal(st.elicitSessionIndex, 1);
  assert.equal(refreshed, 1);
  handlers.click({ target: { closest: (sel) => (sel === "[data-elicit-propose]" ? { getAttribute: () => "Texto propuesto" } : null) } });
  assert.equal(proposeInp.value, "Texto propuesto");
  assert.equal(switchedPatch, 1);
  handlers.input({ target: { id: "workshopModernizeInput", value: "Y díjoles Jehová al mancebo." } });
  assert.match(diffOut.innerHTML, /les dijo el Señor/);

  const portalsHtml = renderStaticPdfPortalsHtml("fr", "es");
  assert.match(portalsHtml, /href="pdf\/fr\/index\.html"/);
  assert.ok((portalsHtml.match(/href="pdf\/[^"]+\/index\.html"/g) || []).length >= 25);

  const provHtml = renderEditorialProvenanceCardHtml(null, "es");
  assert.match(provHtml, /id="provenanceLlmsGroupedIndex"/);
  assert.equal((provHtml.match(/href="llms\/(?:biblia|felices)\/[^"]+\.md"/g) || []).length, 34);

  const digHtml = renderProgressiveTwoStrataDiglossicBridge({
    book: "MAT",
    chapter: 5,
    lang: "stp",
    maternalVerses: { "3": "Jix bhai'" },
    bridgeVerses: { "3": "Felices los pobres." },
    sovereignTier: "TIER_2_NT_PLUS_OT_SYNTH",
  });
  assert.match(digHtml, /<sup class="diglossic-verse-sup">3<\/sup>/);

  const mostradorFiles = fs.readdirSync(path.join(REPO_ROOT, "web/mostrador")).filter((f) => f.endsWith(".js"));
  const jsDetailsCount = mostradorFiles.reduce(
    (sum, f) => sum + ((fs.readFileSync(path.join(REPO_ROOT, "web/mostrador", f), "utf8").match(/<details\b/g) || []).length),
    0,
  );
  const grandTotalDetails = staticDetailsCount + jsDetailsCount;
  assert.ok(grandTotalDetails <= 28, `SLICE_EKO_HIG14: grand total <details> (${grandTotalDetails}) stays bounded`);

  const cssBytes = fs.statSync(path.join(REPO_ROOT, "web/mostrador.css")).size;
  assert.ok(cssBytes < 60000, `SLICE_EKO_HIG8_29: mostrador.css (${cssBytes} B) must stay < 60,000 B`);
  assert.doesNotMatch(indexHtml, /🥷/);
  for (const jf of fs.readdirSync(path.join(REPO_ROOT, "web/i18n")).filter((f) => f.endsWith(".json"))) {
    const raw = fs.readFileSync(path.join(REPO_ROOT, "web/i18n", jf), "utf8");
    assert.doesNotMatch(raw, /🥷/, `SLICE_EKO_HIG8_28: ${jf} must purge ninja emoji`);
  }
  const studyDrawerSrc = fs
    .readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_study.js"), "utf8")
    .replace(/\/\/.*$/gm, "")
    .replace(/\/\*[\s\S]*?\*\//g, "");
  assert.doesNotMatch(studyDrawerSrc, /Bóveda Pro|Pro Vault/);
  assert.equal(indexHtml.includes('id="externalAudit8LocksPanel"'), false);
});
