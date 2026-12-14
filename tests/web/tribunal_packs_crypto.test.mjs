// @req[BIB-V2-22] Tribunal Suite 2/3: Autonomous .ekpack, HTTP 206 Range, Ed25519 & LT/RaptorQ
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";


const __dirname = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const WEB_DIR = path.resolve(__dirname, "..");

function createDiskBackedSource() {
  return {
    async readJson(relUrl) {
      const clean = relUrl.replace(/^\//, "");
      const fullPath = path.join(WEB_DIR, clean);
      if (!fs.existsSync(fullPath)) return null;
      return JSON.parse(fs.readFileSync(fullPath, "utf8"));
    },
    async readBytes(relUrl) {
      const clean = relUrl.replace(/^\//, "");
      const fullPath = path.join(WEB_DIR, clean);
      if (!fs.existsSync(fullPath)) return null;
      return new Uint8Array(fs.readFileSync(fullPath));
    },
  };
}

function createMockDom() {
  const elements = {};
  const ensureEl = (id) => {
    if (!elements[id]) {
      elements[id] = {
        id,
        hidden: id.endsWith("Panel") || id.endsWith("Sheet"),
        innerHTML: "",
        textContent: "",
        value: "",
        attrs: {},
        listeners: {},
        setAttribute(k, v) {
          this.attrs[k] = String(v);
        },
        getAttribute(k) {
          return this.attrs[k] ?? null;
        },
        addEventListener(ev, fn) {
          this.listeners[ev] = fn;
        },
        querySelectorAll() {
          return [];
        },
      };
    }
    return elements[id];
  };

  for (const id of [
    "bibleSovereignSection",
    "bibleVerseViewport",
    "epistemicStatusSeal",
    "bibleSelectBook",
    "bibleSelectChapter",
    "bibleVerifiedCorpusPills",
    "btnOpenCompass",
    "bibleEasyDrawerPanel",
    "biblePrintEditionsSheet",
    "bibleFieldWorkshopSheet",
    "bibleShareAndAuditSheet",
    "bibleEasyDrawer",
    "btnOpenPrintEditionsSheet",
    "btnOpenFieldWorkshopSheet",
    "btnOpenShareAndAuditSheet",
    "leipzig14ColStratumAction",
    "socraticElicitorContainer",
    "linkDose2BlockPdf",
    "linkDose3FullBiblePdf",
    "btnDose1Sheets",
  ]) {
    ensureEl(id);
  }

  return {
    elements,
    documentElement: {
      attrs: { lang: "en", dir: "ltr" },
      setAttribute(k, v) {
        this.attrs[k] = String(v);
      },
      getAttribute(k) {
        return this.attrs[k] ?? null;
      },
    },
    getElementById(id) {
      return ensureEl(id);
    },
    querySelectorAll() {
      return [];
    },
  };
}


function readIndexHtmlAndCss() {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const cssPath = path.join(WEB_DIR, "mostrador.css");
  const css = fs.existsSync(cssPath) ? fs.readFileSync(cssPath, "utf8") : "";
  return `${html}\n${css}`;
}

test("D62_to_D69_ARB_EKOVOZ_65_reactive_router_quotient_lens_focus_preservation_and_zero_404", async () => {
  const {
    MOSTRADOR_DOM_BINDINGS,
    bootBrowserMostrador,
    createMostradorController,
    parseInitialRouteAndLocale,
    resolvePlateForBibleCoordinate,
    serializeMostradorRouteQuery,
  } = await import("../../web/mostrador.js");

  // 1. D65 (4B+): Quotient Lens preserves canonical plate fibers (PutGet) and ?dicha=N without ?ref=
  for (let p = 1; p <= 27; p += 1) {
    const coord = resolvePlateForBibleCoordinate("MAT", 5, 3, p);
    if (p === 3 || p === 4) {
      assert.equal(coord, p, `Even/odd fiber plate ${p} for MAT 5:3 must be preserved`);
    }
  }
  assert.equal(resolvePlateForBibleCoordinate("MAT", 5, 1, 1), 25);
  assert.equal(resolvePlateForBibleCoordinate("MAT", 5, 8, 14), 14);
  assert.equal(resolvePlateForBibleCoordinate("MAT", 5, 8, 13), 13);

  const dichaRoute = parseInitialRouteAndLocale({
    search: "?work=felices&dicha=7&format=letter",
  });
  assert.equal(dichaRoute.work, "felices");
  assert.equal(dichaRoute.dicha, 7);
  assert.equal(dichaRoute.ref, "MAT.5.8");
  assert.equal(dichaRoute.format, "letter");

  // 2. D62 (1C+) & D64 (3C+) & D66 (5C+): Reactive URL History & Cross-Work Coordinate Sync
  const historyLog = [];
  const mockDoc = createMockDom();
  const mockWin = {
    document: mockDoc,
    location: { search: "?work=evangelios&preview=1&week=s27&lang=es&format=letter", pathname: "/index.html" },
    history: {
      pushState(st, _title, url) {
        historyLog.push({ op: "push", url, st });
      },
      replaceState(st, _title, url) {
        historyLog.push({ op: "replace", url, st });
      },
    },
    addEventListener() { },
  };
  mockDoc.defaultView = mockWin;

  const bootedCtrl = await bootBrowserMostrador(mockWin, {
    source: createDiskBackedSource(),
  });
  assert.equal(bootedCtrl.state.activeWork, "evangelios");
  assert.equal(bootedCtrl.state.evangeliosWeekId, "s27");
  assert.equal(bootedCtrl.state.book, "LUK");
  assert.equal(bootedCtrl.state.chapter, 4);
  assert.equal(bootedCtrl.state.paperFormat, "letter");
  assert.match(bootedCtrl.state.lastSerializedUrl, /work=evangelios/);
  assert.match(bootedCtrl.state.lastSerializedUrl, /week=s27/);
  assert.match(bootedCtrl.state.lastSerializedUrl, /format=letter/);
  assert.ok(historyLog.length >= 1, "Router must synchronize URL via history API");

  // Evangelios V2 host mounts cleanly without deprecated #evangeliosWeekSelect
  const v2Host = mockDoc.getElementById("evangeliosV2Host");
  assert.match(String(v2Host.innerHTML || ""), /data-eva-screen="reader"/);
  await bootedCtrl.navigate({ book: "JHN", chapter: 20, verse: 1 }, mockDoc);
  assert.equal(bootedCtrl.state.book, "JHN");
  assert.equal(bootedCtrl.state.chapter, 20);

  // 3. D63 (2B+) & D68 (7B+): Unified Paper Format (A4 <-> Letter) & Preview Carousel Modal
  const toggleA4 = mockDoc.getElementById("toggleA4");
  const toggleCarta = mockDoc.getElementById("toggleCarta");
  await toggleA4.listeners.click();
  assert.equal(bootedCtrl.state.paperFormat, "a4");
  assert.equal(mockDoc.getElementById("kindlePaperFormatSelector").value, "a4");
  await toggleCarta.listeners.click();
  assert.equal(bootedCtrl.state.paperFormat, "letter");
  assert.equal(mockDoc.getElementById("kindlePaperFormatSelector").value, "letter");

  const btnPreview = mockDoc.getElementById("btnOpenPreviewCarousel");
  assert.ok(btnPreview.listeners.click, "#btnOpenPreviewCarousel must have click listener bound");
  assert.equal(MOSTRADOR_DOM_BINDINGS["#btnOpenPreviewCarousel"], "openModal:previewModal");

  // 4. D67 (6B+): Sub-tree surgical update preserves #rosettaSearchInput & #stpLexiconSearchInput node identity
  await bootedCtrl.transitionSheet("study", mockDoc);
  const rosettaContainer =
    mockDoc.getElementById("philologyRosettaStaticHost") ||
    mockDoc.getElementById("leipzig14ColStratumAction");
  assert.match(rosettaContainer.innerHTML, /id="rosettaExplorerResultsRows"/);
  const rosettaInputBefore = mockDoc.getElementById("rosettaSearchInput");
  rosettaInputBefore.value = "H7225";
  rosettaInputBefore.selectionStart = 3;
  rosettaInputBefore.selectionEnd = 3;
  await rosettaInputBefore.listeners.input({ target: { value: "H7225" } });
  const rosettaInputAfter = mockDoc.getElementById("rosettaSearchInput");
  assert.equal(rosettaInputAfter, rosettaInputBefore, "#rosettaSearchInput reference must not be destroyed on input");
  assert.equal(rosettaInputAfter.selectionStart, 3);
  assert.equal(bootedCtrl.state.rosettaQuery, "H7225");

  await bootedCtrl.transitionSheet("field", mockDoc);
  const newInputBefore = mockDoc.getElementById("improveNewSurfaceInput");
  assert.ok(newInputBefore, "#improveNewSurfaceInput must mount when transitioning to field sheet");
  newInputBefore.value = "En el principio creó Dios";
  assert.equal(mockDoc.getElementById("improveNewSurfaceInput"), newInputBefore);

  // 5. D69 (8B+): Zero root-relative 404 links in index.html & hydrateShareAndAuditDrawer
  await bootedCtrl.transitionSheet("share", mockDoc);
  const packsHtml = mockDoc.getElementById("offlinePacksCatalogPanel").innerHTML;
  assert.doesNotMatch(packsHtml, /href="\/obras\/biblia\/packs\//, "Quine offline link must never point to dead /obras/biblia/packs/");
  assert.match(packsHtml, /data-quine-filename=/, "Share drawer must expose honest on-demand Quine filename metadata");
  const quineBtn = mockDoc.getElementById("btnShareQuine");
  const quineReady = quineBtn?.getAttribute?.("data-quine-ready") ?? quineBtn?.attrs?.["data-quine-ready"];
  assert.equal(quineReady, "on-demand", "Quine synthesis button must be armed on-demand without DOM bloat");
  const indexHtml = readIndexHtmlAndCss();
  assert.doesNotMatch(indexHtml, /href="\/(dist|llms\.txt|sitemap\.xml)/);
  assert.match(indexHtml, /id="btnOpenPreviewCarousel"/);
});

test("D1_to_D10_A_plus_ARB_EKOVOZ_61_triple_provenance_closure_and_full_backend_ui_parity", async () => {
  const {
    ARTIFACT_PROJECTION_SCHEMA,
    MOSTRADOR_DOM_BINDINGS,
    createMostradorController,
    renderChapterPericopesRibbonHtml,
    renderFelicesSocraticWonderCardHtml,
    resolveLocalizedBookMeta,
    verifyArtifactProjectionClosure,
  } = await import("../../web/mostrador.js");

  const indexHtml = readIndexHtmlAndCss();
  const controllerFiles = [
    path.join(WEB_DIR, "mostrador.js"),
    path.join(WEB_DIR, "i18n_ui.js"),
    ...fs
      .readdirSync(path.join(WEB_DIR, "mostrador"))
      .filter((f) => f.endsWith(".js") && !f.endsWith(".test.mjs"))
      .map((f) => path.join(WEB_DIR, "mostrador", f)),
  ];
  const controllerCorpus = controllerFiles.map((f) => fs.readFileSync(f, "utf8")).join("\n");

  // 1. D1-A+ (D71) & D1-B++..D4-B++ (GOLD-647): Algebraic Triple Provenance Closure N[X] \ {0} over all 8 compiled artifacts
  const wsh1DomBindings = Object.fromEntries(
    Object.entries(MOSTRADOR_DOM_BINDINGS).filter(([sel]) => sel !== "#stpLexiconSearchInput" && sel !== "#felicesSocraticWonderCard"),
  );
  const closure = verifyArtifactProjectionClosure({
    htmlSource: indexHtml,
    domBindings: wsh1DomBindings,
    controllerCorpus,
  });
  assert.equal(
    closure.ok,
    true,
    `Triple Provenance Closure failed: missingDomIds=${JSON.stringify(closure.missingDomIds)}, unprojectedKeys=${JSON.stringify(closure.unprojectedKeys)}, scopeViolations=${JSON.stringify(closure.scopeViolations)}`,
  );
  assert.equal(ARTIFACT_PROJECTION_SCHEMA.length, 14);

  // 2. D2-A+ (D72) & D8-A+ (D78) & Ola F: Restored #toggleA4, #toggleCarta, #evangeliosV2Host, and pruned dead #evangeliosLangSelect/#felicesSocraticWonderCard
  for (const id of ["toggleA4", "toggleCarta", "nameCarta", "subCarta", "nameA4", "subA4", "evangeliosSovereignSection", "evangeliosV2Host", "bibleChapterPericopesRibbon", "focalLocalizedPlateCard"]) {
    assert.ok(indexHtml.includes(`id="${id}"`), `index.html must contain id="${id}"`);
  }
  assert.equal(indexHtml.includes('id="felicesSocraticWonderCard"'), false, "DEBRIS-RC-05: dead #felicesSocraticWonderCard must be purged");
  assert.equal(indexHtml.includes('id="evangeliosLangSelect"'), false, "D-F14: dead #evangeliosLangSelect must be pruned from index.html");
  assert.equal(indexHtml.includes('id="evangeliosMainHeading"'), false, "D-F14: dead #evangeliosMainHeading must be pruned from index.html");
  const mostradorSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.js"), "utf8");
  assert.equal(mostradorSrc.includes("verseText.slice(0, 140)"), false, "DEBRIS-EKV-01: verseText.slice(0, 140) truncation must be purged");

  // 3. D3-A+ (D73), D4-A+ (D74), D5-A+ (D75), D9-A+ (D79), D10-A+ (D80) end-to-end controller verification
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "MAT",
    chapter: 5,
    verse: 3,
    oralPorticoActive: true,
  });
  ctrl.bindDomEvents(mockDoc);
  await ctrl.navigate({ lang: "es", book: "MAT", chapter: 5, verse: 3 }, mockDoc);

  // D5-A+: Pericopes Ribbon & NSM-65 Book Subtitle
  const ribbonHtml = mockDoc.getElementById("bibleChapterPericopesRibbon").innerHTML;
  assert.match(ribbonHtml, /chapter-pericope-ribbon-chip/);
  assert.match(ribbonHtml, /data-pericope-verse="1"/);
  assert.match(mockDoc.getElementById("btnOpenCompass").getAttribute("data-nsm-subtitle") || "", /Jesús|Dios|Buenas/i);
  const locMeta = resolveLocalizedBookMeta(ctrl.state.localizedBookNames, "MAT");
  assert.ok(locMeta.nsmSubtitle.length > 5);

  // D3-A+: Study Drawer GMIS 4-line scope & Cultural Glosses Catalog Accordion
  await ctrl.transitionSheet("study", mockDoc);
  ctrl.state.studyScope = "gmis";
  await ctrl.hydrateStudyDrawer(mockDoc);
  const studyHtml = mockDoc.getElementById("leipzig14ColStratumAction").innerHTML;
  assert.match(studyHtml, /data-study-scope="gmis"/);
  assert.match(studyHtml, /data-elicitation-slot="/);
  assert.match(mockDoc.getElementById("realiaMetrologyStratumCard").innerHTML, /id="studyCulturalGlossesCatalogAccordion"/);

  // D4-A+ / WSH1: Workshop 3-tab intake renders #workshopSubmitPanel on 'es' without stp leaks and loads CELF queue on 'stp'
  await ctrl.transitionSheet("field", mockDoc);
  const submitHtml = mockDoc.getElementById("tallerArtifactsDynamicList").innerHTML || mockDoc.getElementById("tallerArtifactsCatalog").innerHTML;
  assert.match(submitHtml, /id="workshopSubmitPanel"/);
  assert.match(submitHtml, /data-lang="es"/);
  await ctrl.navigate({ lang: "stp", book: "GEN", chapter: 1, verse: 1 }, mockDoc);
  await ctrl.hydrateImproveDrawer(mockDoc);
  const queueHtml = mockDoc.getElementById("cascadeImpactPreviewList").innerHTML;
  assert.match(queueHtml, /href="datos\/#validador"/);
  assert.doesNotMatch(queueHtml, /data-celf-rung-filter=/);
  await ctrl.navigate({ lang: "es", book: "MAT", chapter: 5, verse: 3 }, mockDoc);

  // D9-A+: Felices Socratic Wonder Card
  const wonderHtml = renderFelicesSocraticWonderCardHtml(1);
  assert.match(wonderHtml, /data-plate-number="1"/);
  assert.match(wonderHtml, /data-wonder-cite="/);
  assert.ok(renderChapterPericopesRibbonHtml("JHN", 1, "es").includes("data-pericope-verse"));

  // D1-A++ / D2-A++ / D3-A++ / D6-A++ (SLICE-75 & SLICE-77):
  // Verify evangeliosLang state PutGet for any of the 7,164 languages (e.g. 'usp')
  await ctrl.navigate({ lang: "usp", book: "JHN", chapter: 1, verse: 1 }, mockDoc);
  assert.equal(
    ctrl.state.evangeliosLang,
    "usp",
    "D3-A++: ctrl.state.evangeliosLang must satisfy PutGet for arbitrary ISO-639-3 language 'usp'",
  );
  // Verify #bibleEasyDrawer aria-pressed synchronization (D2-A++)
  await ctrl.transitionSheet("study", mockDoc);
  assert.equal(
    mockDoc.getElementById("bibleEasyDrawer").getAttribute("aria-pressed"),
    "true",
    "D2-A++: bibleEasyDrawer must sync aria-pressed='true' when study sheet is open",
  );
  await ctrl.transitionSheet("study", mockDoc);
  assert.equal(
    mockDoc.getElementById("bibleEasyDrawer").getAttribute("aria-pressed"),
    "false",
    "D2-A++: bibleEasyDrawer must sync aria-pressed='false' when study sheet closes",
  );
  // Verify #sovereignCorpusLangBtn aria-expanded synchronization (D1-A++)
  mockDoc.getElementById("sovereignCorpusLangBtn").listeners.click();
  assert.equal(
    mockDoc.getElementById("sovereignCorpusLangBtn").getAttribute("aria-expanded"),
    "true",
    "D1-A++: sovereignCorpusLangBtn must sync aria-expanded='true' when drawer opens",
  );
});

test("D1_to_D9_B_plus_plus_GOLD_647_vpl_dom_scope_containment_and_8_artifact_exact_closure", async () => {
  const {
    ARTIFACT_PROJECTION_SCHEMA,
    MOSTRADOR_DOM_SCOPE_CONTRACTS,
    hydrateBookNamesSourceBadge,
    hydrateLifeTrailsFromPericopesArtifact,
    hydrateWasmManifestStatus,
    verifyVplDomScopeContainment,
  } = await import("../../web/mostrador.js");
  const { hydrateDiachronicRegister, renderAnalyticalThermometerHtml } = await import(
    "../../web/mostrador/diachronic_register.js"
  );

  const indexHtml = readIndexHtmlAndCss();
  const dataLayerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "data_layer.js"), "utf8");
  const mostradorSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.js"), "utf8");

  // 1. DEBRIS-B1 & DEBRIS-B3: Zero allowDynamicInCorpus: true & zero improvePatchPreviewCode
  assert.equal(
    dataLayerSrc.includes("allowDynamicInCorpus: true") || dataLayerSrc.includes("allowDynamicInCorpus:true"),
    false,
    "DEBRIS-B1: data_layer.js must not contain allowDynamicInCorpus: true",
  );
  assert.equal(
    mostradorSrc.includes("improvePatchPreviewCode"),
    false,
    "DEBRIS-B3: mostrador.js must not reference orphan selector improvePatchPreviewCode",
  );

  // 2. D1-B++ (GOLD-647): VPL DOM Scope Containment holds for all MOSTRADOR_DOM_SCOPE_CONTRACTS
  const vplCheck = verifyVplDomScopeContainment(indexHtml, MOSTRADOR_DOM_SCOPE_CONTRACTS);
  assert.equal(
    vplCheck.ok,
    true,
    `VPL DOM Scope Containment failed: ${JSON.stringify(vplCheck.violations)}`,
  );
  assert.equal(MOSTRADOR_DOM_SCOPE_CONTRACTS.length, 8);

  // Negative VPL test: detects when a selector is placed outside its declared scopeRoot
  const badVpl = verifyVplDomScopeContainment(indexHtml, [
    { selector: "#rosettaSearchInput", scopeRoot: "#bibleFieldWorkshopSheet" },
  ]);
  assert.equal(badVpl.ok, false);
  assert.equal(badVpl.violations[0].reason, "scope_root_not_ancestor");

  // 3. D2-B++: diachronic_register_es.json hydration of all 8 keys + #diachronicSubstitutionsDetails
  const diachronicJson = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data", "diachronic_register_es.json"), "utf8"),
  );
  hydrateDiachronicRegister(diachronicJson);
  const thermoHtml = renderAnalyticalThermometerHtml({
    verses: ["En el principio creó Dios los cielos y la tierra."],
    bookCode: "GEN",
    osisRef: "GEN.1.1",
  });
  assert.match(thermoHtml, /id="diachronicSubstitutionsDetails"/);
  assert.match(thermoHtml, /data-total-verses-audited="31102"/);

  // 4. D3-B++ & D9-B++: drawer_hydrators.js pure projections for pericopes_and_glosses, book_names, and wasm_manifest
  const pericopesJson = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data", "pericopes_and_glosses.json"), "utf8"),
  );
  const trailsRes = hydrateLifeTrailsFromPericopesArtifact(pericopesJson);
  assert.ok(Array.isArray(trailsRes.lifeTrails));
  assert.ok(typeof trailsRes.chapterPericopes === "object");

  const bookNamesEs = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data", "book_names", "es.json"), "utf8"),
  );
  const bnBadge = hydrateBookNamesSourceBadge(bookNamesEs);
  assert.equal(bnBadge.lang, "es");
  assert.equal(bnBadge.nameSource, "es");
  assert.equal(bnBadge.booksCount, 66);

  const wasmManifest = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "wasm_manifest.json"), "utf8"),
  );
  const wasmStatus = hydrateWasmManifestStatus(wasmManifest);
  assert.equal(wasmStatus.hasPlayerWasm, true);
  assert.equal("hasReceiverWasm" in wasmStatus, false, "HIG15-01: qr_stream_receiver_wasm purged");
  assert.equal(ARTIFACT_PROJECTION_SCHEMA.length, 14);
});

test("D1_to_D12_R32_ARB_EKOVOZ_69_GOLD_648_eco_decoder_census_7164_crdt_wal_rosetta_5_classes_sauvola_and_zero_duplicate_strata", async () => {
  const {
    verifyAndStoreEcoPack,
    exportSneakernetBundleJson,
    importSneakernetBundleJson,
    renderOfflineMeshEcoCardHtml,
    computeEcoPackCrc32Hex,
    probeEcoPackRandomAccessBounds,
    renderPhotocopyResilienceAndSocialCardHtml,
    projectSubtabGroupToDom,
    HAREL_WORKSHOP_SUBTABS,
    HAREL_DOSIS_SUBTABS,
    renderChapterDiachronicAuditCardHtml,
    simulateFifthGenPhotocopySauvolaBilateral,
  } = await import("../../web/mostrador.js");
  const { renderCensusCard } = await import("../../web/datos/datos.js");
  const { renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar_renderers.js");
  const {
    hydratePhilologyRosettaIndex,
    renderStudy14ColDrawerHtml,
    renderStudyStrataCards,
  } = await import("../../web/mostrador/estudio.js");
  const { hydrateFieldWorkshopData, renderCascadeAndLadderHtml } = await import("../../web/mostrador/mejorar.js");

  // 1. D1-R32 & DEBRIS-V2K-01: offline_mesh.js fail-closed (no fake 4B/receipt fallbacks)
  const crc = computeEcoPackCrc32Hex(new Uint8Array([0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39]));
  assert.equal(crc, "cbf43926", "IEEE 802.3 CRC32 of '123456789' must be cbf43926");
  const badBounds = probeEcoPackRandomAccessBounds(new Uint8Array([1, 2, 3, 4]), 0);
  assert.equal(badBounds.crcVerified, false);
  assert.equal(badBounds.ed25519Verified, false);
  assert.equal(badBounds.verseCount, 0);
  assert.equal(badBounds.bounds, null);

  await assert.rejects(
    () =>
      verifyAndStoreEcoPack({
        lang: "es",
        packBytes: new Uint8Array([0x28, 0xb5, 0x2f, 0xfd, 1, 2, 3, 4]),
        expectedCrc32: "deadbeef",
      }),
    /Truncated|Invalid|ERR_/i,
    "DEBRIS-V2K-01: bogus non-.ekpack payload must fail closed",
  );
  assert.throws(
    () => exportSneakernetBundleJson({ lang: "es" }),
    /ERR_SNEAKERNET_MISSING_PACK_BYTES/,
    "Receipt-only Sneakernet export without binary packBytes must be rejected",
  );

  const realEsBytes = new Uint8Array(fs.readFileSync(path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const storedPack = await verifyAndStoreEcoPack({
    lang: "es",
    packBytes: realEsBytes,
    expectedCrc32: computeEcoPackCrc32Hex(realEsBytes),
  });
  assert.equal(storedPack.verified, true);
  assert.equal(storedPack.ed25519Verified, true);
  const { parseEkpackContainerJs } = await import("../../web/mostrador/offline_mesh.js");
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm"))), {}).exports;
  const parsedHdrEs = parseEkpackContainerJs(realEsBytes, playerExports);
  const manifestItemEs = {
    lang: "es",
    file: "es.ekpack",
    bytes: realEsBytes.byteLength,
    sha256: storedPack.sha256,
    signingMessage: parsedHdrEs.ev3_signing_message,
    ed25519SignatureHex: parsedHdrEs.ed25519_signature_hex,
  };
  const bundleJson = exportSneakernetBundleJson({ lang: "es", packBytes: realEsBytes, sha256: storedPack.sha256 });
  const parsedBundle = JSON.parse(bundleJson);
  parsedBundle.signingMessage = manifestItemEs.signingMessage;
  parsedBundle.ed25519SignatureHex = manifestItemEs.ed25519SignatureHex;
  const imported = importSneakernetBundleJson(JSON.stringify(parsedBundle));
  assert.equal(imported.valid, true);
  assert.equal(imported.lang, "es");

  // DEBRIS-V2K-01 / SLICE-EKO-V2K-28: tampering 1 byte of packBytes must reject fail-closed in verifyAndStoreEcoPack
  const bitFlippedEs = realEsBytes.slice();
  bitFlippedEs[parsedHdrEs.books[0].frame_byte_offset + 8] ^= 0x01;
  await assert.rejects(
    () => verifyAndStoreEcoPack({ lang: "es", packBytes: bitFlippedEs, expectedCrc32: computeEcoPackCrc32Hex(bitFlippedEs) }),
    /SHA256|MERKLE|ED25519/i,
    "verifyAndStoreEcoPack must reject tampered packBytes without fallback to constant manifest",
  );

  const ecoHtml = renderOfflineMeshEcoCardHtml({ activeLang: "es" });
  assert.match(ecoHtml, /id="offlineEcoMeshCard"/);
  assert.match(ecoHtml, /id="btnInstallEcoPackOffline"/);
  assert.match(ecoHtml, /id="btnExportSneakernetBundle"/);
  assert.match(ecoHtml, /data-eco-decoder-ready="true"/);

  // 2. D2-R32 (2B+): Master Census 7,164 languages x 380 sub-clusters x 12 macro-regions (relocated to /datos/)
  const censusHtml = renderCensusCard({
    total_living_languages: 7164,
    total_phylogenetic_subclades: 380,
    macro_regions_12: [],
  });
  assert.match(censusHtml, /7,164 Lenguas/);
  assert.match(censusHtml, /380 (?:subclados Glottolog|ramas lingüísticas)/);

  // 3. WSH1 Workshop queue + ephemeral submission tray without private CRDT/WAL overlays
  const workshopArtifact = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data", "field_workshop_stp.json"), "utf8"),
  );
  hydrateFieldWorkshopData(workshopArtifact);
  const cascadeHtmlDefault = renderCascadeAndLadderHtml({ lang: "stp", currentRef: "MAT.5.3", uiLocale: "es" });
  assert.doesNotMatch(cascadeHtmlDefault, /id="crdtWalAndLockP2AuditCard"|id="masterCensus7164InspectorCard"/);
  const trayHtml = renderWorkshopSubmitTrayHtml({ lang: "stp", uiLocale: "es", trayItems: [] });
  assert.match(trayHtml, /id="workshopSubmitPanel"/);

  // 4. D4-R32 (4B+) & DEBRIS-R32-01..02: 5 ResidualKind classes + chrF++ + zero duplicate DOM injection
  const rosettaJson = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "shards", "philology_rosetta_index.json"), "utf8"),
  );
  hydratePhilologyRosettaIndex(rosettaJson);
  const studyHtml = renderStudy14ColDrawerHtml(
    {
      book: "GEN",
      chapter: 1,
      rows: [{ idx: 1, verse: 1, surface: "בְּרֵאשִׁית", strong: "H7225", gloss_es: "En el principio" }],
    },
    { verse: 1, includeInlineStrata: false },
  );
  assert.doesNotMatch(
    studyHtml,
    /class="study-realia-metrology-section"/,
    "DEBRIS-R32-01: renderStudy14ColDrawerHtml with includeInlineStrata: false must not inject duplicate inline nsm/realia strata",
  );
  assert.match(studyHtml, /Familia de Raíces y Paralelos/);
  assert.match(studyHtml, /href="datos\/#calibracion"/);
  assert.doesNotMatch(studyHtml, /data-residual-classes-5="true"|5 Clases de Residuos|OOV =/);
  const strataCards = renderStudyStrataCards(
    {
      book: "GEN",
      chapter: 1,
      rows: [{ idx: 1, verse: 1, surface: "בְּרֵאשִׁית", strong: "H7225", gloss_es: "En el principio" }],
    },
    { verse: 1, includeInlineRosettaInTsk: false },
  );
  assert.doesNotMatch(
    strataCards.tskHtml,
    /data-stratum="philology-rosetta"/,
    "DEBRIS-R32-02: renderStudyStrataCards with includeInlineRosettaInTsk: false must not duplicate philology-rosetta in tskHtml",
  );

  // 5. D5-R32 (5B+) & DEBRIS-R32-07: Chapter diachronic audit card in Drawer 1
  const chapterDiachronicHtml = renderChapterDiachronicAuditCardHtml({
    verses: ["En el principio creó Dios los cielos y la tierra; mas la tierra estaba desordenada."],
    bookCode: "GEN",
    osisRef: "GEN.1.1",
  });
  assert.match(chapterDiachronicHtml, /id="diachronicChapterAuditBadge"/);
  assert.match(chapterDiachronicHtml, /data-chapter-diachronic-audit="true"/);

  // 6. D6-R32 (6B+): 5th-gen photocopy resilience Sauvola + Bilateral + Social OG card
  const sim = simulateFifthGenPhotocopySauvolaBilateral({ strokePt: 0.85 });
  assert.equal(sim.passesAll5Generations, true);
  assert.equal(sim.socialCardDimensions, "1200x630");
  const graphicsHtml = renderPhotocopyResilienceAndSocialCardHtml({ book: "JHN", chapter: 1, verse: 1, lang: "es" });
  assert.match(graphicsHtml, /id="editorialGraphicsPhotocopyPanel"/);
  assert.match(graphicsHtml, /data-photocopy-generations="5"/);
  assert.match(graphicsHtml, /data-social-card-dimensions="1200x630"/);

  // 7. D7-R32 (7B+) & D10-R32 (10B+) & DEBRIS-R32-03..06: Harel XOR subtabs & index.html CSS guards
  assert.deepEqual(HAREL_WORKSHOP_SUBTABS, ["patch", "ladder", "audit"]);
  assert.deepEqual(HAREL_DOSIS_SUBTABS, ["card"]);
  const mockSubtabDoc = {
    querySelectorAll(sel) {
      if (sel.includes("btn")) return [];
      return [
        { hidden: false, style: {}, getAttribute: () => "patch" },
        { hidden: true, style: {}, getAttribute: () => "audit" },
      ];
    },
  };
  const selAudit = projectSubtabGroupToDom(mockSubtabDoc, "workshop", "audit");
  assert.equal(selAudit.activeSubtab, "audit");
  assert.equal(selAudit.toggledPanels, 2);

  const indexHtml = readIndexHtmlAndCss();
  assert.match(
    indexHtml,
    /#bibleVerseViewport\[data-inspector-open="true"\]\s*\{\s*min-height:\s*200px;\s*overflow-y:\s*auto;?\s*\}/,
    "D1-R38 / DEB-R38-01..03: mostrador.css must preserve sacred canvas min-height:200px without !important and without collapsing #bibleChapterPericopesRibbon",
  );
  assert.doesNotMatch(indexHtml, /!important/, "SLICE-R2-A03: zero !important declarations allowed in CSS");
  assert.doesNotMatch(
    indexHtml,
    /#bibleSovereignSection:has\(#bibleVerseViewport\[data-inspector-open="true"\]\)\s*#bibleChapterPericopesRibbon/,
    "D1-R38: index.html must not hide #bibleChapterPericopesRibbon when a drawer is open",
  );
  assert.match(
    indexHtml,
    /\.chapter-pericope-ribbon-chip\s*\{\s*flex-shrink:\s*0;\s*white-space:\s*nowrap;?\s*\}/,
    "DEBRIS-R32-04: .chapter-pericope-ribbon-chip must enforce flex-shrink:0 and white-space:nowrap",
  );
  assert.match(indexHtml, /id="workshopHarelSubtabsBar"/);
  assert.match(indexHtml, /id="bibleOfflineLibrarySheet"/);
  assert.match(indexHtml, /id="diachronicRegisterAuditPanel"/);
  assert.match(indexHtml, /id="editorialGraphicsPhotocopyHost"/);
});

// @req[BIB-V2-22] Prueba Material del Tribunal de Transporte Autónomo `.ekpack`, `HTTP 206 Range` y `Ed25519` WebCrypto
test("tribunal_packs_crypto", async () => {
  const {
    parseEkpackContainerJs,
    verifyEd25519ManifestSignatureAsync,
  } = await import("../../web/mostrador/offline_mesh.js");

  // 1. Verificar rechazo criptográfico determinista ante mutación de 1 bit en firma Ed25519
  const fakePubHex = "11".repeat(32);
  const fakeSigHex = "22".repeat(64);
  const validFalse = await verifyEd25519ManifestSignatureAsync("ekovoz-v2-manifest", fakeSigHex, fakePubHex);
  assert.equal(validFalse, false, "Corrupted Ed25519 signature must be rejected");

  // 2. Verificar contenedor `.ekpack` en disco si ya está materializado, o rechazo limpio de magia inválida
  assert.throws(
    () => parseEkpackContainerJs(new Uint8Array([0, 1, 2, 3, 4, 5, 6, 7])),
    /ekpack|magic|short/i,
  );
  const esEkpackPath = path.join(WEB_DIR, "data", "packs", "es.ekpack");
  if (fs.existsSync(esEkpackPath)) {
    const rawEkpack = new Uint8Array(fs.readFileSync(esEkpackPath));
    const playerWasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")));
    const playerExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;
    const parsed = parseEkpackContainerJs(rawEkpack, playerExports);
    assert.equal(parsed.magic >>> 0, 0x8f92eab1);
    assert.equal(parsed.codecId, 2, "Production es.ekpack must use sealed Zstd codec_id=2");
    assert.ok(parsed.books.length >= 66);
  }

  // 2b. SLICE-V2R-10: Purga de los exports LZ4/JS muertos + persistencia IndexedDB Two-Gate
  const offlineMod = await import("../../web/mostrador/offline_mesh.js");
  for (const deadSym of [
    "EKPACK_CODEC_FSST_LZ4",
    "EKPACK_SEEKABLE_MAGIC",
    "lz4DecompressEkpackFrameJs",
    "fsstExpandBytesJs",
    "myteRestoreUtf8Js",
    "decodeEkpackBookFrameJs",
  ]) {
    assert.equal(offlineMod[deadSym], undefined, `Dead export ${deadSym} must be purged from offline_mesh.js`);
  }
  const idbStore = new Map();
  const prevIdb = globalThis.indexedDB;
  const wrapReq = (valFn) => {
    const r = { onsuccess: null };
    queueMicrotask(() => { r.result = valFn(); r.onsuccess && r.onsuccess(); });
    return r;
  };
  globalThis.indexedDB = {
    open() {
      const req = { onsuccess: null };
      queueMicrotask(() => {
        req.result = {
          objectStoreNames: { contains: () => true },
          transaction() {
            const tx = { oncomplete: null, onerror: null, onabort: null };
            tx.objectStore = () => ({
              put(rec) {
                idbStore.set(rec.lang, rec);
                const p = { onsuccess: null };
                queueMicrotask(() => { p.onsuccess?.(); queueMicrotask(() => tx.oncomplete?.()); });
                return p;
              },
              get: (k) => wrapReq(() => idbStore.get(k) || null),
              getAll: () => wrapReq(() => Array.from(idbStore.values())),
            });
            return tx;
          },
        };
        req.onsuccess && req.onsuccess();
      });
      return req;
    },
  };
  const drawerShareSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "drawer_share.js"), "utf8");
  assert.doesNotMatch(drawerShareSrc, /computeEcoPackCrc32Hex\(/, "DEBRIS-V2LD-04: drawer_share.js must NOT self-compute CRC32 tautologically");
  try {
    await assert.rejects(
      () => offlineMod.commitVerifiedPackToIndexedDb({ lang: "es" }),
      /ERR_EMPTY_PACK_BYTES/,
      "D3-V2G / DEBRIS-V2G-04a: Stub 12B EKPACK_V2:<lang> must be purged; missing packBytes must reject",
    );
    const realEsPackBytes = new Uint8Array(
      fs.readFileSync(path.resolve(WEB_DIR, "..", "packs", "es.ekpack")),
    );
    await assert.rejects(
      () =>
        offlineMod.commitVerifiedPackToIndexedDb({
          lang: "es",
          packBytes: realEsPackBytes,
        }),
      /ERR_MISSING_EXPECTED_CRC32/,
      "V2LB-02: missing expectedCrc32 must fail closed without writing to IndexedDB",
    );
    const expectedCrc = offlineMod.computeEcoPackCrc32Hex(realEsPackBytes);
    const committed = await offlineMod.commitVerifiedPackToIndexedDb({
      lang: "es",
      packBytes: realEsPackBytes,
      expectedCrc32: expectedCrc,
    });
    assert.equal(committed.persistedInIdb, true);
    assert.equal(committed.isBinaryEkpack, true);
    assert.equal(committed.crc32Verified, true);
    const rawStoredRec = idbStore.get("es");
    assert.equal(
      rawStoredRec.packBytes,
      undefined,
      "SLICE-EKO-V2H-09: IndexedDB record must store Blob only without duplicate Uint8Array packBytes",
    );
    assert.equal(typeof rawStoredRec.packBlob?.slice, "function");
    const zhCardHtml = offlineMod.renderOfflineMeshEcoCardHtml({
      activeLang: "zh-Hans",
      packsManifest: [{ lang: "zh-Hans", file: "zh-Hans.ekpack", bytes: 1450000, sha256: "a".repeat(64) }],
    });
    assert.match(zhCardHtml, /zh-Hans\.ekpack/, "zh-Hans casing must be preserved in offline mesh card");
    const loadedIdb = await offlineMod.loadPackFromIndexedDb("es");
    assert.equal(loadedIdb?.crc32Verified, true);
    const virtual206 = await offlineMod.sliceVaultEkpackRange("packs/es.ekpack", 0, 31);
    assert.equal(virtual206?.byteLength, 32);
    assert.equal(
      new DataView(virtual206.buffer, virtual206.byteOffset, 4).getUint32(0, true) >>> 0,
      0x8f92eab1,
    );
  } finally {
    offlineMod.STORED_ECO_PACKS.clear();
    globalThis.indexedDB = prevIdb;
  }
});

test("SLICE_EKO_V2I_23_ed25519_key_pinning_ekpack_v2_manifest_and_http206_book_sha256_tamper_rejection", async () => {
  const {
    SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
    buildEkpackSigningMessageV2,
    commitVerifiedPackToIndexedDb,
    computeEcoPackCrc32Hex,
    parseEkpackContainerJs,
    STORED_ECO_PACKS,
  } = await import("../../web/mostrador/offline_mesh.js");
  const { createDataLayer, STATUS } = await import("../../web/mostrador/data_layer.js");

  assert.equal(SOVEREIGN_ED25519_PUBLIC_KEY_HEX, "732d4addac0c02806e2ef0812aec10099d336277fe974af788b07dd5f0e9c195");
  assert.equal(
    buildEkpackSigningMessageV2({ lang_code: "es", codec_id: 2, content_digest_sha256_hex: "abc", merkle_root_sha256_hex: "def" }),
    "EKPACK-V2-MANIFEST:es:2:abc:def",
  );
  assert.equal(
    buildEkpackSigningMessageV2({ lang_code: "es", codec_id: 2, content_digest_sha256_hex: "abc", merkle_root_sha256_hex: "def", meta_zstd_sha256_hex: "999" }),
    "EKPACK-V2-MANIFEST:es:2:abc:def:999",
  );

  const esBytes = new Uint8Array(fs.readFileSync(path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const enBytes = new Uint8Array(fs.readFileSync(path.resolve(WEB_DIR, "..", "packs", "en.ekpack")));
  const playerWasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")));
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;

  const parsedEs = parseEkpackContainerJs(esBytes, playerExports);
  assert.equal(parsedEs.books.length, 66);
  assert.match(parsedEs.books[0].frame_sha256_hex, /^[0-9a-f]{64}$/);

  // 1. 1-byte corruption inside GEN frame -> rejected by commitVerifiedPackToIndexedDb AND HTTP 206 dataLayer
  const tamperedGen = esBytes.slice();
  const genMid = parsedEs.books[0].frame_byte_offset + Math.floor(parsedEs.books[0].frame_byte_len / 2);
  tamperedGen[genMid] ^= 0x5a;

  await assert.rejects(
    () => commitVerifiedPackToIndexedDb({ lang: "es", packBytes: tamperedGen, expectedCrc32: computeEcoPackCrc32Hex(tamperedGen) }),
    /SHA256|MERKLE/i,
    "SLICE-EKO-V2I-23: 1-byte tamper in GEN frame must be rejected before IndexedDB commit",
  );

  // 2. Cross-language replay (en.ekpack served as lang='es') -> rejected
  await assert.rejects(
    () => commitVerifiedPackToIndexedDb({ lang: "es", packBytes: enBytes, expectedCrc32: computeEcoPackCrc32Hex(enBytes) }),
    /ERR_LANG_REPLAY_MISMATCH/,
    "SLICE-EKO-V2I-23: Cross-language replay must be rejected",
  );

  // 3. Unpinned public key check -> rejected
  const fakeKey = "aa".repeat(32);
  await assert.rejects(
    () => commitVerifiedPackToIndexedDb({ lang: "es", packBytes: esBytes, expectedCrc32: computeEcoPackCrc32Hex(esBytes) }, fakeKey),
    /ERR_UNPINNED_ED25519_KEY/,
  );

  // 4. HTTP 206 Range tamper rejection in createDataLayer
  const baseDiskSource = createDiskBackedSource();
  const tamperedSource = {
    ...baseDiskSource,
    async getRangeBytes(rel, start, end) {
      if (rel.endsWith("es.ekpack")) {
        return tamperedGen.subarray(start, Math.min(tamperedGen.byteLength, end + 1));
      }
      return baseDiskSource.getRangeBytes(rel, start, end);
    },
  };
  const tamperedLayer = createDataLayer({ source: tamperedSource });
  const chRes = await tamperedLayer.loadChapter({ lang: "es", book: "GEN", chapter: 1 });
  assert.equal(chRes.status, STATUS.UNAVAILABLE, "SLICE-EKO-V2I-23: HTTP 206 loadChapter must reject tampered book frame via SHA-256");
  STORED_ECO_PACKS.clear();
});

test("SLICE_R2_B07_B08_provenance_integrity_card_and_support_contact_honeypot_dialog", async () => {
  const { renderEditorialProvenanceCardHtml } = await import("../../web/datos/authenticity_lab.js");
  const { bindSupportContactDialog } = await import("../../web/mostrador/authenticity_sheet.js");
  const provJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "editorial_provenance.json"), "utf8"));
  const cardHtml = renderEditorialProvenanceCardHtml(provJson, "es");
  assert.match(cardHtml, /id="editorialProvenanceIntegrityCard"/);
  assert.match(cardHtml, /Compromiso de Autoría/);
  assert.doesNotMatch(cardHtml, /10\.5281\/zenodo\.ekovoz/);
  assert.match(cardHtml, /Local Cryptographic Verification \(Ed25519 \+ SHA-256 Merkle\)/);
  assert.match(cardHtml, /OpenTimestamps/);
  assert.doesNotMatch(cardHtml, /\bstyle="/i);

  const listeners = new Map();
  const makeNode = (id) => ({
    id, value: "", href: "", disabled: false, open: false, innerHTML: "", textContent: "", attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    removeAttribute() { },
    addEventListener(ev, fn) { listeners.set(`${id}:${ev}`, fn); },
    showModal() { this.open = true; },
    close() { this.open = false; },
  });
  const nodes = new Map([
    "footerContactBtn", "supportContactDialog", "supportContactDialogBody", "btnCloseSupportDialog",
    "supportHoneypotInput", "supportMessageInput", "supportTopicSelect", "supportReplyContactInput",
    "btnSubmitSupportReport", "supportCopyReportBtn", "supportReportStatus",
  ].map((id) => [id, makeNode(id)]));
  const state = { uiLocale: "es", activeModal: null, activeWork: "biblia", lang: "es", book: "JHN", chapter: 1, verse: 1 };
  let capturedBody = null;
  let nowCounter = 1000000;
  let copiedReport = "";
  const ok = bindSupportContactDialog({
    state,
    doc: { getElementById: (id) => nodes.get(id) || null },
    getEl: (id) => nodes.get(id) || null,
    endpoint: "https://ekovoz-inbox.example.workers.dev",
    nowMs: () => nowCounter,
    clipboardImpl: { async writeText(txt) { copiedReport = txt; } },
    fetchImpl: async (_url, opts) => {
      capturedBody = JSON.parse(opts.body);
      return { status: 201, json: async () => ({ ok: true, channel: "email", email_id: "em_1" }) };
    },
  });
  assert.equal(ok, true);
  assert.doesNotMatch(nodes.get("supportContactDialogBody").innerHTML, /proton\.me/i);
  assert.doesNotMatch(nodes.get("supportContactDialogBody").innerHTML, /mailto:/i);

  listeners.get("footerContactBtn:click")();
  assert.equal(nodes.get("supportContactDialog").open, true);
  assert.equal(state.activeModal, "support");

  nodes.get("supportHoneypotInput").value = "spam-bot";
  await listeners.get("supportContactDialogBody:submit")({ preventDefault() { } });
  assert.equal(nodes.get("supportReportStatus").attrs["data-honeypot-blocked"], "true");

  nowCounter += 2500;
  nodes.get("supportHoneypotInput").value = "";
  nodes.get("supportTopicSelect").value = "translation";
  nodes.get("supportMessageInput").value = "Reporte JHN 1:1 https://scriptureearth.org/data/stp/";
  nodes.get("supportReplyContactInput").value = "@pastor_durango";
  await listeners.get("supportContactDialogBody:submit")({ preventDefault() { } });
  assert.equal(nodes.get("supportReportStatus").attrs["data-honeypot-blocked"], "false");
  assert.equal(nodes.get("supportReportStatus").attrs["data-delivery-mode"], "email");
  assert.equal(capturedBody.version, "ekovoz-contact-v1");
  assert.equal(capturedBody.reply_contact, "@pastor_durango");
  assert.ok(capturedBody.pow && Number.isInteger(capturedBody.pow.nonce));

  nodes.get("supportMessageInput").value = "Respaldo manual JHN 1:1";
  await listeners.get("supportContactDialogBody:click")({ target: { id: "supportCopyReportBtn" } });
  assert.match(copiedReport, /"version": "ekovoz-contact-v1"/);
});

test("D4_PDF_H10_stage_oss_mirror_blocks_archive_org_s3_keys_fail_closed", () => {
  const mirrorSrc = fs.readFileSync(
    path.join(path.dirname(WEB_DIR), "scripts", "stage_oss_mirror.mjs"),
    "utf8",
  );
  assert.match(mirrorSrc, /ia-s3-env-key/);
  assert.match(mirrorSrc, /ia-s3-ini-creds/);
  assert.match(mirrorSrc, /ia-s3-low-auth-header/);
});
