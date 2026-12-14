import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE_R10_04: MAT 1:23 LN:23.46..60 never projects food gloss and formulaic index shows 4,200 OT verses", async () => {
  const { formatHumanReadable15ColFields, renderStudyStrataCards } = await import(
    "../../web/mostrador/estudio.js"
  );
  const { renderFormulaicParallelsCardHtml } = await import(
    "../../web/mostrador/study_onomasticon_and_ubs.js"
  );

  const f1 = formatHumanReadable15ColFields(
    {
      c07_strong_id: "G1064",
      c11_semantic_domain: "LN:23.50",
      c13_nsm_65: "PRIM:ALIMENTO O BEBIDA QUE SE COME PARA SEGUIR CON VIDA | CLICS3:FOOD~EAT~DRINK",
    },
    "es",
  );
  assert.doesNotMatch(f1.nsmHuman, /Alimento o bebida/i);
  assert.match(f1.nsmHuman, /Nacimiento, gestación y vida nueva/i);

  const mat123 = renderStudyStrataCards(
    {
      book: "MAT",
      chapter: 1,
      rows: [
        {
          verse: 23,
          c04_word_pos: 5,
          c05_orig_text: "γαστρὶ",
          c07_strong_id: "G1064",
          c11_semantic_domain: "LN:23.50",
          c12_gloss_es: "vientre",
          c13_nsm_65: "PRIM:ALIMENTO O BEBIDA QUE SE COME PARA SEGUIR CON VIDA",
        },
        {
          verse: 23,
          c04_word_pos: 8,
          c05_orig_text: "τέξεται",
          c07_strong_id: "G5088",
          c11_semantic_domain: "LN:23.52",
          c12_gloss_es: "dará a luz",
          c13_nsm_65: "PRIM:ALIMENTO O BEBIDA QUE SE COME PARA SEGUIR CON VIDA",
        },
      ],
    },
    { book: "MAT", chapter: 1, verse: 23, uiLocale: "es" },
  );
  assert.doesNotMatch(mat123.nsmHtml, /Alimento o bebida/i);

  const cardHtml = renderFormulaicParallelsCardHtml({
    book: "MAT",
    chapter: 1,
    verse: 23,
    formulaicIndex: { total_deduplicated_ot_verses: 4200, ot_in_nt_quotations: [] },
    uiLocale: "es",
  });
  assert.match(cardHtml, /4,200/);
  assert.match(cardHtml, /data-deduplicated-ot-verses="4200"/);
});

test("SLICE_R10_05: Rosetta search sits above collapsed audit summary and PMI/OOV/chrF++ sit inside details", async () => {
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_study.js");
  const { renderPhilologyRosettaInspectorHtml } = await import(
    "../../web/mostrador/estudio_rosetta_and_realia.js"
  );

  const inspectorHtml = renderPhilologyRosettaInspectorHtml([], {
    book: "PSA",
    chapter: 23,
    verse: 1,
    uiLocale: "es",
  });
  assert.match(inspectorHtml, /Familia de Raíces y Paralelos/);
  assert.match(inspectorHtml, /href="datos\/#calibracion"/);
  assert.doesNotMatch(inspectorHtml, /(?:OOV\s*=|chrF\+\+|5 Clases de Residuos|444,364|Inspector Rosetta)/i);

  const makeNode = (tag) => {
    const node = {
      tagName: String(tag || "DIV").toUpperCase(),
      id: "",
      className: "",
      textContent: "",
      innerHTML: "",
      style: {},
      dataset: {},
      children: [],
      appendChild(child) {
        this.children.push(child);
        if (child.id) reg.set(child.id, child);
        return child;
      },
      addEventListener() { },
      removeEventListener() { },
      setAttribute(k, v) {
        this[k] = v;
      },
      querySelector() {
        return null;
      },
      querySelectorAll() {
        return [];
      },
    };
    return node;
  };
  const children = [
    Object.assign(makeNode("select"), { id: "rosettaFilterCategorySelect" }),
    Object.assign(makeNode("input"), { id: "rosettaSearchInput" }),
    Object.assign(makeNode("div"), { id: "rosettaExplorerResultsRows" }),
  ];
  const staticHost = {
    id: "philologyRosettaStaticHost",
    innerHTML: "rosettaExplorerResultsRows",
    style: {},
    dataset: {},
    children,
    appendChild(child) {
      this.children.push(child);
      if (child.id) reg.set(child.id, child);
      return child;
    },
    insertBefore() {
      throw new Error("insertBefore must NOT be called to push #rosettaSearchInput below the fold");
    },
    addEventListener() { },
    setAttribute() { },
    querySelector() {
      return null;
    },
    querySelectorAll() {
      return [];
    },
  };
  const reg = new Map([
    ["philologyRosettaStaticHost", staticHost],
    ["leipzig14ColStratumAction", makeNode("div")],
    ["nsm65StratumCard", makeNode("div")],
    ["realiaMetrologyStratumCard", makeNode("div")],
    ["tskCrossRefsStratumCard", makeNode("div")],
    ["studyFormulaicParallelsHost", makeNode("div")],
    ["rosettaFilterCategorySelect", children[0]],
    ["rosettaSearchInput", children[1]],
    ["rosettaExplorerResultsRows", children[2]],
  ]);
  const docMock = {
    createElement: (t) => makeNode(t),
    getElementById: (id) => reg.get(id) || null,
    querySelector: () => null,
    querySelectorAll: () => [],
  };
  const dlMock = {
    loadChapter: async () => ({ book: "GEN", chapter: 1, verses: { 1: "En el principio" } }),
    loadMatrixChapter: async () => ({ book: "GEN", chapter: 1, rows: [] }),
    loadMatrixTier0Chapter: async () => ({ book: "GEN", chapter: 1, rows: [] }),
    loadPhilologyRosettaIndex: async () => ({ concepts: [] }),
  };
  await hydrateStudyDrawerPanel({
    state: { book: "GEN", chapter: 1, verse: 1, lang: "es", uiLocale: "es", activeWork: "biblia" },
    dataLayer: dlMock,
    targetDoc: docMock,
    getEl: (id) => reg.get(id) || null,
    loadStudyModule: async () => await import("../../web/mostrador/estudio.js"),
    navigate: () => { },
  });
  const lastChild = staticHost.children[staticHost.children.length - 1];
  assert.equal(lastChild.id, "rosettaCalibrationAuditDetails");
  assert.equal(staticHost.children[1].id, "rosettaSearchInput");
});

test("SLICE_R10_06_07: Sauvola single contrast badge, unified verse ratio, and drawer LOC < 950", async () => {
  for (const rel of [
    "web/mostrador/drawer_print.js",
    "web/mostrador/drawer_share.js",
    "web/mostrador/drawer_workshop.js",
  ]) {
    const loc = fs.readFileSync(path.join(REPO_ROOT, rel), "utf8").split(/\r?\n/).length;
    assert.ok(loc < 950, `${rel} must be < 950 LOC, got ${loc}`);
  }
  const { renderEditorialGraphicsAndPrintSpecsCard, formatPhotocopySimBadgeText, simulateKanungoSauvolaGeneration } =
    await import("../../web/mostrador/social_and_photocopy_cards.js");
  const activeVerse = "En el principio creó Dios los cielos y la tierra.";
  const sim = simulateKanungoSauvolaGeneration(3, 0.25, 300, { lang: "es", text: activeVerse });
  const badgeText = formatPhotocopySimBadgeText(sim);
  assert.ok(badgeText.includes(sim.contrastLabel));
  const cardHtml = renderEditorialGraphicsAndPrintSpecsCard({
    book: "GEN",
    chapter: 1,
    verse: 1,
    text: activeVerse,
    lang: "es",
    activeGen: 3,
    sauvolaK: 0.25,
    uiLocale: "es",
    precomputedActiveSim: sim,
    showHeaderContrastBadge: false,
  });
  assert.doesNotMatch(cardHtml, /id="photocopyActiveStatusBadge"/);
  assert.match(cardHtml, /photocopy-segmented-bar/);
});

test("SLICE_R10_08_09: Berne 15.3 SHA-256 WebCrypto verifier, dist_merkle_roots, Onomasticon and llms link live in L2 lab (0 in L1 modal)", async () => {
  const { verifyBerneCommitmentSha256, renderEditorialAuditAttestationHtml, renderEditorialProvenanceCardHtml } = await import(
    "../../web/datos/authenticity_lab.js"
  );
  const { renderAuthenticityAndLicenseSheetHtml } = await import(
    "../../web/mostrador/authenticity_sheet.js"
  );
  const preimage = "ekovoz-r10-berne-test";
  const digestBuf = await globalThis.crypto.subtle.digest("SHA-256", new TextEncoder().encode(preimage));
  const expectedHex = Array.from(new Uint8Array(digestBuf)).map((b) => b.toString(16).padStart(2, "0")).join("");
  const ok = await verifyBerneCommitmentSha256(preimage, expectedHex);
  assert.equal(ok.matched, true);
  const bad = await verifyBerneCommitmentSha256("wrong-preimage", expectedHex);
  assert.equal(bad.matched, false);

  const consumerHtml = renderAuthenticityAndLicenseSheetHtml({ uiLocale: "es" });
  assert.match(consumerHtml, /CC0 1\.0/);
  assert.match(consumerHtml, /href="datos\/\?work=biblia&amp;lang=es#autenticidad"|href="datos\/#autenticidad"/);
  assert.doesNotMatch(consumerHtml, /llms\.txt|downloads_manifest\.json|10\.5281\/zenodo\.ekovoz|Berna 15\.3|Frame 0/i);

  const provHtml = renderEditorialProvenanceCardHtml(null, "es", { includeBerneForm: true });
  assert.doesNotMatch(provHtml.split("<details")[0], /id="bernePreimageInput"|Berna 15\.3|OpenTimestamps/);
  assert.match(provHtml, /<details[^>]*id="berneForensicDetails"[^>]*data-forensic-berne="true"[^>]*>[\s\S]*id="bernePreimageInput"[\s\S]*id="btnVerifyBerneCommitment"[\s\S]*<\/details>/);
  assert.doesNotMatch(provHtml, /<details[^>]*id="berneForensicDetails"[^>]*\bopen\b/);
  assert.match(provHtml, /id="distMerkleRootsTable"/);
  assert.match(provHtml, /onomasticon_3657\.json\.zst/);
  assert.match(provHtml, /manifest-version="1\.0\.0"/);

  const attTech = renderEditorialAuditAttestationHtml({ uiLocale: "es", surfacePlane: "technical" });
  assert.doesNotMatch(attTech, /OpticalABI|CoreScore|Fonts28|Bilateral=|CRDT WAL|disk corpora/);
});

test("SLICE_R10_10: Workshop 3-tab queue stays scoped to active language with zero false Audio/Rung/propagation jargon", async () => {
  const { renderCascadeAndLadderHtml, renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar_renderers.js");
  const queueHtml = renderCascadeAndLadderHtml({ lang: "stp", uiLocale: "es" });
  assert.doesNotMatch(queueHtml, /0 Bytes Audio/);
  assert.doesNotMatch(queueHtml, /Rung 1/);
  assert.doesNotMatch(queueHtml, /\(H=[\d.]+b\)/);

  const trayHtml = renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] });
  assert.match(trayHtml, /id="workshopSubmitPanel"/);
  assert.match(trayHtml, /href="datos\/"/);
  assert.doesNotMatch(trayHtml, /PATCH-STP-L2-0001/);
});

test("SLICE_R10_13_14_15: SW assets, ui_capabilities parity, BIBLIA_V2 <= 25,600 B, and CSS < 65,000 B", async () => {
  const { SHELL_CORE_ASSETS } = await import("../../web/mostrador/sw_routing_core.js");
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/workshop_inbox_client.js"));
  assert.equal(SHELL_CORE_ASSETS.includes("/mostrador/workshop_audit_and_langs.js"), false);
  const swSrc = fs.readFileSync(path.join(REPO_ROOT, "web/sw.js"), "utf8");
  assert.ok(swSrc.includes('"/mostrador/workshop_inbox_client.js"'));
  const capToml = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  for (const cap of [
    "creator_commitment_merkle_verifier",
    "open_research_data_portal",
    "workshop_anonymous_inbox_v1",
    "typology_print_integrated_picker",
    "field_pdfs_and_worker_progress",
    "zstd_fonts_and_matrix_tier0_vault",
    "llms_dual_head_explorer",
  ]) {
    assert.ok(capToml.includes(`[capability.${cap}]`), `Missing capability: ${cap}`);
  }
  const bibliaBytes = fs.statSync(path.join(REPO_ROOT, "obras/biblia/BIBLIA_V2.md")).size;
  assert.ok(bibliaBytes <= 25600, `BIBLIA_V2.md must stay <= 25,600 B, got ${bibliaBytes}`);
  const cssBytes = fs.statSync(path.join(REPO_ROOT, "web/mostrador.css")).size;
  assert.ok(cssBytes < 65000, `web/mostrador.css must stay < 65,000 B, got ${cssBytes}`);
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/language_selector_view.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/authenticity_sheet.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/print_stage_ribbon.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/print_guide_and_progress.js"));
  assert.ok(swSrc.includes('"/mostrador/print_stage_ribbon.js"'));
  assert.ok(swSrc.includes('"/mostrador/print_guide_and_progress.js"'));
  const html = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.match(html, /id="quickLangStp"[^>]*><span class="ek-iso-tag">STP<\/span>\s*O'dam Tepehuano \(27 NT\s*\+\s*Taller\s+AT\)</);
  assert.doesNotMatch(html, /id="printFirstStageRibbon"/);
  assert.match(html, /id="btnOpenPrintEditionsSheet"/);
  const capsToml = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  const draftMatches = capsToml.match(/\[capability\.([^\]]+)\][^\[]*?release_stage\s*=\s*"draft"/gs) || [];
  assert.equal(draftMatches.length, 0, "Zero draft capabilities remain after Evangelios V2 public promotion");
  assert.match(capsToml, /\[capability\.evangelios_polyglot_7_lang_selector\][^\[]*?release_stage\s*=\s*"public"/s);
  assert.match(capsToml, /\[capability\.evangelios_unified_header_and_print\][^\[]*?release_stage\s*=\s*"public"/s);
  assert.match(capsToml, /\[capability\.print_first_stage_ribbon\][^\[]*?exposure_tier\s*=\s*"primary-stage"/s);
  assert.match(capsToml, /\[capability\.compass_concordance_tab\]/);
  for (const tourName of ["tour_reader_desktop.toml", "tour_reader_mobile.toml", "tour_datos_lab.toml"]) {
    const tSrc = fs.readFileSync(path.join(REPO_ROOT, "ergos", tourName), "utf8");
    const actCount = (tSrc.match(/\[\[acts\]\]/g) || []).length;
    assert.ok(actCount > 0 && actCount <= 8, `${tourName} debe tener <= 8 actos (actual: ${actCount})`);
    assert.match(tSrc, /auto_discover_routes\s*=\s*false/);
    assert.doesNotMatch(tSrc, /\.hidden\s*=\s*false/);
  }
});

test("SLICE_EKO_HIG3_14: single-owner capability contracts pass and cloned ribbon CTA stays absent", async () => {
  const { auditSingleOwnerContract } = await import("../../web/mostrador/dom_projection_contracts.js");
  const { CLI_BRIDGE_SURFACE_MAP, DEEP_PROJECTION_SUBKEYS } = await import("../../web/mostrador/lab_and_cli_contract.js");
  const { FORBIDDEN_L1_LEAK_TOKENS } = await import("../../web/mostrador/surface_contract_l1.js");
  const html = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const res = auditSingleOwnerContract(html);
  assert.equal(res.ok, true, `Single-owner violations: ${JSON.stringify(res.duplicateForbidden)}`);
  assert.doesNotMatch(html, /id="btnStageRibbonShareOffline"/);
  assert.doesNotMatch(html, /id="shareProBovedaDetails"/);
  assert.match(html, /id="shareAuthenticityUnifiedCard"[^>]*data-unified-authenticity-card="true"/);
  assert.ok(Array.isArray(DEEP_PROJECTION_SUBKEYS["blind_calibration_report.json"]));
  assert.equal(Object.keys(CLI_BRIDGE_SURFACE_MAP).length, 22);
  assert.ok(FORBIDDEN_L1_LEAK_TOKENS.includes("fountain_lt_probe_packets"));
  assert.ok(FORBIDDEN_L1_LEAK_TOKENS.includes("ubsicap"));
  assert.ok(FORBIDDEN_L1_LEAK_TOKENS.includes("13 web + 2 campo"));
  const capsToml = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  assert.doesNotMatch(capsToml, /web_live\s*=\s*\[[^\]]*"(Census|ExtractRosetta|ExportTaller|CldfMirror|ModernizeRegister|ApplyCascade)"/s);
  assert.equal(CLI_BRIDGE_SURFACE_MAP.ApplyCascade.tier, "l2");
});
