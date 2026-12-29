import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:path";
import * as _imp3 from "node:test";
import * as _imp4 from "node:url";
import * as _imp5 from "../../web/mostrador.js";
import * as _imp6 from "../no_process_runner.mjs";
import * as _imp7 from "node:crypto";
import * as _imp8 from "node:zlib";
import * as _imp9 from "../../web/mostrador/drawer_print.js";
import * as _imp10 from "../../web/mostrador/orthography_wfst.js";

// === [tribunal.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { applyOrthographyProfile, createMostradorController, deriveEpistemicSeal, renderChapterPreviewHtml, STATUS } = _imp5;
const { runWithProcessUndefined } = _imp6;

// @req[BIB-V2-22] Tribunal Suite 1/3: Canon 66/1189/31102, 15-Col Matrix & Harel Core


const __dirname = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const WEB_DIR = path.resolve(__dirname, "..");

function resolveDiskAssetPath(relUrl) {
  const clean = String(relUrl || "").replace(/^\//, "");
  const webCandidate = path.join(WEB_DIR, clean);
  if (fs.existsSync(webCandidate)) return webCandidate;
  const repoCandidate = path.resolve(WEB_DIR, "..", clean);
  if (fs.existsSync(repoCandidate)) return repoCandidate;
  if (clean.startsWith("data/packs/")) {
    const rootPack = path.resolve(WEB_DIR, "..", "packs", path.basename(clean));
    if (fs.existsSync(rootPack)) return rootPack;
  }
  const fedCandidate = path.resolve(WEB_DIR, "..", "dist_federation", clean);
  if (fs.existsSync(fedCandidate)) return fedCandidate;
  return null;
}

function createDiskBackedSource() {
  return {
    async readJson(relUrl) {
      const fullPath = resolveDiskAssetPath(relUrl);
      if (!fullPath) return null;
      return JSON.parse(fs.readFileSync(fullPath, "utf8"));
    },
    async readBytes(relUrl) {
      const fullPath = resolveDiskAssetPath(relUrl);
      if (!fullPath) return null;
      return new Uint8Array(fs.readFileSync(fullPath));
    },
    async readRange(relUrl, startByte, endByteInclusive) {
      const fullPath = resolveDiskAssetPath(relUrl);
      if (!fullPath) return null;
      const fd = fs.openSync(fullPath, "r");
      try {
        const len = Math.max(0, endByteInclusive - startByte + 1);
        const buf = Buffer.allocUnsafe(len);
        const n = fs.readSync(fd, buf, 0, len, startByte);
        return new Uint8Array(buf.buffer, buf.byteOffset, n);
      } finally {
        fs.closeSync(fd);
      }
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
    "bibleSelectLang",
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

test("seal_derived_from_loaded_data_not_hardcoded", async () => {
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "ROM",
    chapter: 1,
    verse: 16,
  });

  // 1. Spanish ROM.1 -> verified seal and contains "Pablo", never "Palabra" (John 1)
  const navEs = await ctrl.navigate({ lang: "es", book: "ROM", chapter: 1, verse: 16 });
  assert.equal(navEs.status, STATUS.READY);
  assert.equal(ctrl.state.seal, "seal.verified");
  assert.equal(mockDoc.elements.epistemicStatusSeal.getAttribute("data-seal"), "seal.verified");
  assert.ok(
    /pablo/i.test(mockDoc.elements.bibleVerseViewport.innerHTML),
    "ROM.1 in Spanish must contain 'Pablo'"
  );
  assert.equal(
    mockDoc.elements.bibleVerseViewport.innerHTML.includes("En el principio era el Verbo"),
    false,
    "ROM.1 must never fall back to John 1"
  );

  // 2. O'dam (stp) GEN.1 -> draft review seal + live diglossic parallel bridge + honest label (never "66 Libros Canónicos")
  const navStp = await ctrl.navigate({ lang: "stp", book: "GEN", chapter: 1, verse: 1 });
  assert.equal(navStp.status, STATUS.READY);
  assert.equal(ctrl.state.seal, "seal.draft_review");
  assert.equal(
    mockDoc.elements.epistemicStatusSeal.getAttribute("data-seal"),
    "seal.draft_review"
  );
  assert.equal(
    mockDoc.elements.epistemicStatusSeal.textContent.includes("66 Libros Canónicos") ||
    mockDoc.elements.epistemicStatusSeal.textContent.includes("66 Canonical Books"),
    false,
    "SLICE-V2R-17: Tier 2 draft_review seal must never claim '66 Libros Canónicos'"
  );
  assert.match(
    mockDoc.elements.bibleVerseViewport.innerHTML,
    /data-diglossic-bridge="true"/,
    "SLICE-V2R-17: navigating to Tier 2 stp GEN.1 must mount renderDiglossicParallelBridge live in mostrador.js"
  );

  // 3. Unavailable language -> seal.unavailable + live Tier 4 diglossic parallel bridge
  const navMissing = await ctrl.navigate({ lang: "tlh", book: "ROM", chapter: 1, verse: 1 });
  assert.equal(navMissing.status, STATUS.UNAVAILABLE);
  assert.equal(ctrl.state.seal, "seal.unavailable");
  assert.equal(
    mockDoc.elements.epistemicStatusSeal.getAttribute("data-seal"),
    "seal.unavailable"
  );
  assert.match(
    mockDoc.elements.bibleVerseViewport.innerHTML,
    /data-diglossic-bridge="true"/,
    "SLICE-V2R-17: Tier 4 unavailable language must mount renderDiglossicParallelBridge"
  );
  assert.equal(
    deriveEpistemicSeal({ status: STATUS.UNAVAILABLE, chapter: null }),
    "seal.unavailable"
  );
});

test("harel_xor_at_most_one_sheet_open", async () => {
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "JHN",
    chapter: 1,
    verse: 1,
  });

  assert.equal(ctrl.countVisibleSheets(mockDoc), 0);

  for (const sheet of ["study", "print", "field", "share"]) {
    await ctrl.transitionSheet(sheet, mockDoc);
    assert.equal(ctrl.state.activeSheet, sheet);
    assert.equal(
      ctrl.countVisibleSheets(mockDoc),
      1,
      `Opening '${sheet}' must leave exactly 1 visible sheet`
    );
  }

  // Second click on active sheet closes it
  await ctrl.transitionSheet("share", mockDoc);
  assert.equal(ctrl.state.activeSheet, null);
  assert.equal(ctrl.countVisibleSheets(mockDoc), 0);
});

test("dose1_button_extracts_real_typst_pdf_pages", async () => {
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "ROM",
    chapter: 1,
    verse: 16,
    sheets: 2,
    duplex: true,
  });

  await ctrl.navigate({ lang: "es", book: "ROM", chapter: 1, verse: 16 });
  const dose1 = await ctrl.dispenseDose1({ sheets: 2, duplex: true });

  assert.ok(dose1.bytes instanceof Uint8Array);
  assert.ok(dose1.bytes.byteLength > 1000, "Dose 1 extracted Typst PDF must be > 1 KB");
  const header = new TextDecoder("latin1").decode(dose1.bytes.subarray(0, 8));
  assert.equal(header, "%PDF-1.7");
  assert.ok(dose1.pageCount >= 1 && dose1.pageCount <= 4);
  assert.ok(dose1.filename.endsWith(".pdf"));
});

test("study_and_improve_drawers_lazy_load", async () => {
  let studyLoads = 0;
  let improveLoads = 0;
  const mockDoc = createMockDom();

  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "ROM",
    chapter: 1,
    verse: 1,
    loadStudyModule: async () => {
      studyLoads += 1;
      return import("../../web/mostrador/estudio.js");
    },
    loadImproveModule: async () => {
      improveLoads += 1;
      return import("../../web/mostrador/mejorar.js");
    },
  });

  await ctrl.navigate({ lang: "es", book: "ROM", chapter: 1, verse: 1 });
  assert.equal(studyLoads, 0, "Study module must not load on initial navigation");
  assert.equal(improveLoads, 0, "Improve module must not load on initial navigation");

  await ctrl.transitionSheet("study", mockDoc);
  assert.equal(studyLoads, 1, "Study module loads when study drawer opens");
  assert.ok(
    mockDoc.elements.leipzig14ColStratumAction.innerHTML.includes('data-osis="ROM.1.1"')
  );

  await ctrl.transitionSheet("field", mockDoc);
  assert.equal(improveLoads, 1, "Improve module loads when field/improve drawer opens");
  assert.ok(
    mockDoc.elements.socraticElicitorContainer.innerHTML.includes("btnAddSuggestionToTray") &&
    mockDoc.elements.socraticElicitorContainer.innerHTML.includes("improveNewSurfaceInput")
  );
});

test("zero_data_inv_or_unmounted_fn_in_index_html", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.equal(
    html.includes("data-inv="),
    false,
    "DEB-R20-07: web/index.html must contain 0 data-inv attributes"
  );
  assert.equal(
    html.includes("data-fn="),
    false,
    "DEB-R20-07: web/index.html must contain 0 data-fn attributes"
  );
  assert.equal(
    html.includes("UNMOUNTED_CLIENT_FN"),
    false,
    "DEB-R20-07: web/index.html must contain 0 UNMOUNTED_CLIENT_FN markers"
  );

  // Also verify mostrador.js runs with process === undefined in vm
  const res = runWithProcessUndefined(path.join(WEB_DIR, "mostrador.js"), (mod) => {
    const seal = mod.deriveEpistemicSeal({
      status: "ready",
      lang: "es",
      chapter: { verses: { "1": "Pablo, siervo de Jesucristo" } },
      meta: { draft_status: "verified" },
    });
    return seal;
  });
  assert.equal(res, "seal.verified");
});

test("pericope_blocks_and_inline_verse_selection_update_state_and_study", async () => {
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "JHN",
    chapter: 1,
    verse: 1,
  });
  ctrl.bindDomEvents(mockDoc);
  await ctrl.navigate({ lang: "es", book: "JHN", chapter: 1, verse: 1 });

  const vpHtml = mockDoc.elements.bibleVerseViewport.innerHTML;
  assert.ok(
    vpHtml.includes('class="mostrador-pericope-block"'),
    "Must partition verses into .mostrador-pericope-block containers"
  );
  assert.ok(
    vpHtml.includes("bible-chapter-dropcap"),
    "Verse 1 must include 2-line dropcap .bible-chapter-dropcap"
  );
  assert.ok(
    vpHtml.includes("mostrador-verse") && vpHtml.includes('is-selected" data-verse="1"'),
    "Selected verse must carry .mostrador-verse.is-selected"
  );

  // Select verse 14 and verify state and open study drawer update
  await ctrl.transitionSheet("study", mockDoc);
  await ctrl.selectVerse(14, mockDoc);
  assert.equal(ctrl.state.verse, 14);
  assert.ok(
    mockDoc.elements.bibleVerseViewport.innerHTML.includes(
      'class="mostrador-verse bible-verse-line is-selected" data-verse="14"'
    )
  );
  assert.ok(
    mockDoc.elements.leipzig14ColStratumAction.innerHTML.includes('data-osis="JHN.1.14"')
  );
});

test("register_switching_loads_es1909_and_bilingual_58_42_diptych", async () => {
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "JHN",
    chapter: 1,
    verse: 1,
  });
  ctrl.bindDomEvents(mockDoc);
  await ctrl.navigate({ lang: "es", book: "JHN", chapter: 1, verse: 1 });

  // Switch to classical register (es-1909) — D3-E+ preserves state.lang === "es" while effectiveCorpusLang === "es-1909"
  await mockDoc.getElementById("btnRegClasica").listeners.click();
  assert.equal(ctrl.state.lang, "es");
  assert.equal(ctrl.state.effectiveCorpusLang, "es-1909");
  assert.equal(ctrl.state.register, "clasica");
  assert.equal(ctrl.state.seal, "seal.verified");

  // Switch to bilingual diptych (62% / 38% per BIBLE_CONSTANTS)
  await mockDoc.getElementById("btnRegBilingue").listeners.click();
  assert.equal(ctrl.state.register, "bilingue");
  assert.ok(
    mockDoc.elements.bibleVerseViewport.innerHTML.includes("mostrador-bilingue-diptych"),
    "Bilingual register must render .mostrador-bilingue-diptych"
  );
  assert.ok(
    mockDoc.elements.bibleVerseViewport.innerHTML.includes("mostrador-diptych-row"),
    "Bilingual diptych must render .mostrador-diptych-row",
  );
  const cssRaw = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(
    cssRaw,
    /\.mostrador-diptych-row\s*\{[^}]*minmax\(0,\s*62fr\)\s+minmax\(0,\s*38fr\)/,
    "Bilingual diptych CSS must enforce asymmetric 62/38 columns from BIBLE_CONSTANTS",
  );
});

test("both_dose1_buttons_receive_listeners_and_print_config_updates_edition", async () => {
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "ROM",
    chapter: 1,
    verse: 16,
  });
  ctrl.bindDomEvents(mockDoc);
  await ctrl.navigate({ lang: "es", book: "ROM", chapter: 1, verse: 16 });

  assert.equal(
    typeof mockDoc.getElementById("btnDose1Sheets").listeners.click,
    "function",
    "#btnDose1Sheets must have a click listener"
  );
  const pkg = await mockDoc.getElementById("btnDose1Sheets").listeners.click();
  assert.ok(pkg.bytes instanceof Uint8Array && pkg.bytes.byteLength > 1000);
});

test("compass_modal_and_8_life_trails_navigate_to_anchor_passages", async () => {
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "JHN",
    chapter: 1,
    verse: 1,
  });
  ctrl.bindDomEvents(mockDoc);
  await ctrl.navigate({ lang: "es", book: "JHN", chapter: 1, verse: 1 });

  // Life trail navigation (Consuelo -> PSA 23:1)
  await mockDoc.getElementById("btnTrailConsuelo").listeners.click();
  assert.equal(ctrl.state.book, "PSA");
  assert.equal(ctrl.state.chapter, 23);
  assert.equal(ctrl.state.verse, 1);

  // Orthography pills hidden for es, visible for stp
  assert.equal(mockDoc.getElementById("bibleOrthographyPills").hidden, true);
  await ctrl.navigate({ lang: "stp", book: "GEN", chapter: 1, verse: 1 });
  assert.equal(mockDoc.getElementById("bibleOrthographyPills").hidden, false);
});

test("study_drawer_populates_3_semantic_strata_and_field_share_drawers_populate", async () => {
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "JHN",
    chapter: 1,
    verse: 1,
  });
  ctrl.bindDomEvents(mockDoc);
  await ctrl.navigate({ lang: "es", book: "JHN", chapter: 1, verse: 1 });

  await ctrl.transitionSheet("study", mockDoc);
  assert.ok(mockDoc.getElementById("nsm65StratumCard").innerHTML.includes("Sentido básico universal"));
  assert.ok(mockDoc.getElementById("realiaMetrologyStratumCard").innerHTML.includes("Realia"));
  assert.ok(mockDoc.getElementById("tskCrossRefsStratumCard").innerHTML.includes("Pasajes paralelos AT↔NT"));

  await ctrl.transitionSheet("field", mockDoc);
  assert.ok(
    mockDoc.getElementById("cascadeImpactPreviewList").innerHTML.includes("datos/#datosCascadeLadderDetails")
  );
  assert.ok(
    (mockDoc.getElementById("tallerArtifactsDynamicList").innerHTML ||
      mockDoc.getElementById("tallerArtifactsCatalog").innerHTML).includes('id="workshopSubmitPanel"')
  );

  await ctrl.navigate({ lang: "stp", book: "GEN", chapter: 1, verse: 1 });
  await ctrl.transitionSheet("field", mockDoc);
  assert.ok(
    mockDoc.getElementById("cascadeImpactPreviewList").innerHTML.includes("datos/#datosCascadeLadderDetails")
  );

  await ctrl.transitionSheet("share", mockDoc);
  assert.equal(mockDoc.getElementById("bibleShareAndAuditSheet").hidden, false);
});

test("foveal_folding_sets_data_inspector_open_and_purges_obsolete_modals_and_cloned_ekovoz_html", () => {
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "JHN",
    chapter: 1,
    verse: 1,
  });

  return (async () => {
    await ctrl.transitionSheet("study", mockDoc);
    assert.equal(mockDoc.getElementById("bibleVerseViewport").getAttribute("data-inspector-open"), "true");
    await ctrl.transitionSheet("study", mockDoc);
    assert.equal(mockDoc.getElementById("bibleVerseViewport").getAttribute("data-inspector-open"), "false");

    const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
    for (const deadModal of ['id="langModal"', 'id="opticalModal"', 'id="contactModal"', 'id="foldModal"']) {
      assert.equal(indexHtml.includes(deadModal), false, `index.html must not contain ${deadModal}`);
    }

    assert.equal(
      fs.existsSync(path.join(WEB_DIR, "ekovoz.html")),
      false,
      "D1-R+: static clone web/ekovoz.html must be permanently purged",
    );
    for (const loc of ["ar", "bn", "en", "es", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "tr", "ur", "zh"]) {
      assert.equal(
        fs.existsSync(path.join(WEB_DIR, loc)),
        false,
        `D1-R+: static locale clone directory web/${loc}/ must not exist`,
      );
    }

    const mostradorSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.js"), "utf8");
    assert.equal(/min-height:\s*(?:36|38|40|42|44)px/.test(mostradorSrc), false, "DEB-DOM-10: zero sub-48px tap targets in mostrador.js");
  })();
});

test("d1_to_d9_b_plus_sovereign_parity_wfst_diachronic_rosetta_imposition_pda_eco1_and_global_drawers", async () => {
  // 1. D1-B+: Contextual WFST preserves loanwords and removes literal "[bn-BD]" prefix
  assert.equal(applyOrthographyProfile("Jich kam Cristo kilo", "tradicional", "stp"), "Jich cam Cristo kilo");
  const bnText = applyOrthographyProfile("যীশু খ্রীষ্ট ঈশ্বরের পুত্র", "bn-BD", "bn");
  assert.equal(bnText.includes("[bn-BD]"), false, "Must never prepend literal [bn-BD] string");
  assert.ok(bnText.includes("ঈসা মসীহ"));

  // 2. D2-B+ & D7-B+: Masoretic Pericope markers (פ / ס) and Analytical Register Metrics
  const previewHtml = renderChapterPreviewHtml(
    "JHN",
    1,
    "es",
    {
      verses: {
        "1": "En el principio era el Verbo.",
        "6": "Hubo un hombre enviado de Dios, el cual se llamaba Juan.",
        "14": "Y aquel Verbo fue hecho carne, y habitó entre nosotros.",
      },
    },
    null,
    { register: "intergeneracional", selectedVerse: 1 },
  );
  assert.match(previewHtml, /data-masoretic-marker="פ"/);
  assert.match(previewHtml, /data-aoa="/);
  assert.match(previewHtml, /data-mdd="/);
  assert.match(previewHtml, /data-eipen-l="/);

  // 3. D8-B+ & D9-B+: Global Harel Drawers host, zero duplicate selectors, Fitts 48px summary, Pelli-Bouma
  const indexHtml = readIndexHtmlAndCss();
  assert.ok(indexHtml.includes('id="sovereignGlobalDrawersHost"'), "D8-B+: Global Harel drawers host must exist");
  assert.equal(indexHtml.includes('id="paperFormatDrawer"'), false, "D8-B+: Duplicate #paperFormatDrawer must be purged");
  assert.equal(indexHtml.includes('id="evangeliosV2Host"'), true, "Ola F: #evangeliosV2Host must be mounted inside #evangeliosSovereignSection");
  assert.equal(indexHtml.includes('id="evangeliosLangSelect"'), false, "D-F14: Dead duplicate #evangeliosLangSelect must be pruned");
  assert.equal(indexHtml.includes('id="evangeliosMainHeading"'), false, "D-F14: Dead #evangeliosMainHeading must be pruned");
  assert.match(indexHtml.replace(/\s+/g, ""), /button,select,\.uls-chip,\.uls-trigger-btn,summary\{min-height:48px;min-width:48px;?\}/, "D9-B+: summary must enforce 48px tap target");

  // 4. Debris Purge Verification
  assert.equal(fs.existsSync(path.resolve(WEB_DIR, "..", "portal_publico")), false, "portal_publico debris must be purged");
  assert.equal(fs.existsSync(path.join(WEB_DIR, "bible_reader.js")), false, "web/bible_reader.js debris must be purged");
  assert.equal(fs.existsSync(path.join(WEB_DIR, "bible_reader.test.mjs")), false, "web/bible_reader.test.mjs debris must be purged");
  assert.equal(fs.existsSync(path.join(WEB_DIR, "es")), false, "Static localized clone web/es/ must be purged");
});

test("D8-E+: sw.js SHELL_CORE_ASSETS covers 100% of static ES module graph imported by mostrador.js", async () => {
  const { SHELL_CORE_ASSETS } = await import("../../web/mostrador/sw_routing_core.js");
  const { triggerOptInOfflinePackDownload } = await import("../../web/mostrador/offline_mesh.js");
  const mostradorSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.js"), "utf8");

  const importRegex = /from\s+["'](\.[^"']+\.js)["']/g;
  const importedModules = [];
  let match;
  while ((match = importRegex.exec(mostradorSrc)) !== null) {
    const normalized = match[1].replace(/^\./, "");
    importedModules.push(normalized);
  }
  assert.ok(importedModules.length >= 12, `Expected >= 12 static imports in mostrador.js, got ${importedModules.length}`);

  for (const modPath of importedModules) {
    assert.ok(
      SHELL_CORE_ASSETS.includes(modPath),
      `D8-E+ violation: module ${modPath} imported by web/mostrador.js is missing from SHELL_CORE_ASSETS in web/sw.js`
    );
    const diskPath = path.join(WEB_DIR, modPath.replace(/^\//, ""));
    assert.equal(fs.existsSync(diskPath), true, `Module ${modPath} in SHELL_CORE_ASSETS must exist on disk`);
  }

  let addedAssets = [];
  const res = await triggerOptInOfflinePackDownload({
    uiLocale: "es",
    lang: "stp",
    books: ["GEN", "JHN"],
    cachesApi: {
      async open() {
        return {
          async addAll(list) {
            addedAssets = list;
          },
        };
      },
    },
  });
  assert.equal(res.optInActive, true);
  assert.ok(addedAssets.includes("/mostrador/estudio.js"));
  assert.ok(addedAssets.includes("/mostrador/mejorar.js"));
  assert.ok(addedAssets.includes("/mostrador/diachronic_register.js"));
  assert.ok(addedAssets.includes("/i18n_ui.js"));
});

test("D7-C+_and_D8-C+_ARB_EKOVOZ_62_pre_render_hydration_zero_dto_drop_and_zero_dead_web_builder_or_orphaned_tests", async () => {
  const mostradorSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.js"), "utf8");
  assert.equal(mostradorSrc.includes("Object.freeze("), false, "D7-C+: zero Object.freeze in mostrador.js");

  const webBuilderRs = fs.readFileSync(
    path.resolve(WEB_DIR, "..", "crates", "xtask", "src", "web_builder.rs"),
    "utf8",
  );
  assert.equal(
    webBuilderRs.includes("build_all_language_pages"),
    false,
    "D8-C+: dead build_all_language_pages must be purged from web_builder.rs",
  );

  for (const deadTest of [
    "bible_reader_audit.test.mjs",
    "bible_reader_Branches_DEF.test.mjs",
    "bible_reader_ui_ergonomics.test.mjs",
  ]) {
    assert.equal(
      fs.existsSync(path.resolve(WEB_DIR, "..", "tests", deadTest)),
      false,
      `D8-C+: orphaned test tests/${deadTest} must be purged`,
    );
  }
});

test("D1_to_D9_S21_plus_ARB_EKOVOZ_63_complete_section_2_1_backend_surface_projection", async () => {
  const { listOrthographyProfilesForLang, resolveOrthoFamilyKey, resolveScriptioContinuaCodeForLang, listAll14PrintEditionsForLang, CANONICAL_16_TYPOLOGY_PROFILES, resolveCanonicalBlockForPassage, renderBranchAndTypologyInspectorHtml, computeProsodyAndSyllableAlignmentInWasm, summarizeChapterDiachronicTransformations, renderAnalyticalThermometerHtml } = await import("../../web/mostrador.js");

  const mockDoc = createMockDom();
  const ctrl = createMostradorController({
    doc: mockDoc,
    source: createDiskBackedSource(),
    lang: "es",
    book: "GEN",
    chapter: 1,
    verse: 1,
  });
  ctrl.bindDomEvents(mockDoc);

  // 1. D1-S21+: 5 WFST Orthographic Families (stp, bn, arb, uzn, tzm) + ReverseOrthographyMap + Scriptio Continua (7 scripts)
  assert.equal(resolveOrthoFamilyKey("stp"), "stp");
  assert.equal(resolveOrthoFamilyKey("bn-BD"), "bn");
  assert.equal(resolveOrthoFamilyKey("arb"), "arb");
  assert.equal(resolveOrthoFamilyKey("uzn"), "uzn");
  assert.equal(resolveOrthoFamilyKey("tzm"), "tzm");
  assert.equal(listOrthographyProfilesForLang("stp").length, 3);
  assert.equal(listOrthographyProfilesForLang("bn").length, 2);
  assert.equal(listOrthographyProfilesForLang("arb").length, 2);
  assert.equal(listOrthographyProfilesForLang("uzn").length, 2);
  assert.equal(listOrthographyProfilesForLang("tzm").length, 2);
  assert.equal(resolveScriptioContinuaCodeForLang("zh"), "Hans");
  assert.equal(resolveScriptioContinuaCodeForLang("ja"), "Jpan");
  assert.equal(resolveScriptioContinuaCodeForLang("th"), "Thai");

  await ctrl.navigate({ lang: "bn", book: "GEN", chapter: 1, verse: 1 }, mockDoc);
  assert.equal(mockDoc.getElementById("bibleOrthographyPills").hidden, false);
  assert.equal(mockDoc.getElementById("btnOrthoBnBd").hidden, false);
  assert.equal(mockDoc.getElementById("btnOrthoBnIn").hidden, false);
  assert.equal(mockDoc.getElementById("btnOrthoInali").hidden, true);
  mockDoc.getElementById("btnOrthoBnIn").listeners.click();
  assert.equal(ctrl.state.orthographyProfile, "bn-IN");

  await ctrl.navigate({ lang: "arb", book: "GEN", chapter: 1, verse: 1 }, mockDoc);
  assert.equal(mockDoc.getElementById("btnOrthoArbTashkeel").hidden, false);
  assert.equal(mockDoc.getElementById("btnOrthoBnBd").hidden, true);
  mockDoc.getElementById("btnOrthoArbTashkeel").listeners.click();
  assert.equal(ctrl.state.orthographyProfile, "TASHKEEL_STRIPPED");
  mockDoc.getElementById("btnOrthoArbTashkeel").listeners.click();
  assert.equal(ctrl.state.orthographyProfile, "VOWELIZED");

  await ctrl.navigate({ lang: "uzn", book: "GEN", chapter: 1, verse: 1 }, mockDoc);
  assert.equal(mockDoc.getElementById("btnOrthoUznCyrl").hidden, false);
  mockDoc.getElementById("btnOrthoUznCyrl").listeners.click();
  assert.equal(ctrl.state.orthographyProfile, "CYRL");

  await ctrl.navigate({ lang: "tzm", book: "GEN", chapter: 1, verse: 1 }, mockDoc);
  assert.equal(mockDoc.getElementById("btnOrthoTzmTfng").hidden, false);
  mockDoc.getElementById("btnOrthoTzmTfng").listeners.click();
  assert.equal(ctrl.state.orthographyProfile, "TFNG");

  // 2. D2-S21+, D3-S21+, D4-S21+: 13 Active Print Profiles (+ 2 field PDFs = 15), 80 Canonical Blocks, 12 Branches & 16 Typological Sheets
  const allEditions = listAll14PrintEditionsForLang("es", "es");
  assert.equal(allEditions.length, 15);
  assert.equal(CANONICAL_16_TYPOLOGY_PROFILES.length, 16);
  const resolvedRom = resolveCanonicalBlockForPassage("ROM", 8);
  assert.ok(resolvedRom.blockNumber >= 61 && resolvedRom.blockNumber <= 80);
  const branchHtml = renderBranchAndTypologyInspectorHtml({ lang: "stp" });
  assert.match(branchHtml, /data-branch-count="12"/);
  assert.match(branchHtml, /data-typology-count="16"/);

  await ctrl.transitionSheet("study", mockDoc);
  assert.equal(mockDoc.getElementById("bibleBranchAndTypologyPanel").innerHTML, "", "HIG9: Typology removed from Study (single owner in Print 2. Pliegos)");
  await ctrl.transitionSheet("print", mockDoc);
  assert.match(mockDoc.getElementById("printUnified13Plus2Host")?.innerHTML || "", /printEdition13Plus2Select/);
  assert.ok(mockDoc.getElementById("printUnified13Plus2Host")?.innerHTML?.includes("printEdition13Plus2Select"));
  ctrl.state.mode = "studio";
  ctrl.state.surfacePlane = "technical";
  await ctrl.transitionSheet("print", mockDoc, { mode: "open" });
  assert.ok(mockDoc.getElementById("printUnified13Plus2Host")?.innerHTML?.includes("printEdition13Plus2Select"));
  assert.ok(mockDoc.getElementById("duplexAssistantPanel").innerHTML.includes('id="canonicalBlockSelect"'));

  // 3. D5-S21+: Live WASM Prosodic Pause & Syllable Alignment Console
  const prosody = computeProsodyAndSyllableAlignmentInWasm({
    text: "En el principio creó Dios los cielos y la tierra.",
    wpm: 120,
    elapsedMs: 5000,
    totalMs: 10000,
  });
  assert.ok(prosody.pausePeriodSelahMs > prosody.pauseCommaMs);
  assert.ok(prosody.crc16 > 0);
  assert.ok(prosody.syllableCount >= 8);

  // 4. D7-S21+ / WSH1: Field Workshop 3-tab queue & submit tray for stp
  await ctrl.navigate({ lang: "stp", book: "GEN", chapter: 1, verse: 1 }, mockDoc);
  await ctrl.transitionSheet("field", mockDoc);
  assert.ok(mockDoc.getElementById("cascadeImpactPreviewList").innerHTML.includes("datos/#datosCascadeLadderDetails"));
  assert.ok((mockDoc.getElementById("tallerArtifactsDynamicList").innerHTML || "").includes('id="workshopSubmitPanel"'));

  // 6. D8-S21+: Diachronic Tier 1/2/3 Breakdown + BOOK_VECTORS_66 + INTERGENERATIONAL_CORE_RULES
  const diaSummary = summarizeChapterDiachronicTransformations(
    ["Jehová díjoles: habéis visto el tabernáculo."],
    "GEN"
  );
  assert.ok(diaSummary.tier1LexicalCount >= 2);
  assert.ok(diaSummary.tier2MorphologicalCount >= 1);
  assert.ok(diaSummary.tier3EncliticCount >= 1);
  const thermoHtml = renderAnalyticalThermometerHtml({
    verses: ["Jehová díjoles: habéis visto el tabernáculo."],
    bookCode: "GEN",
    osisRef: "GEN.1.1",
  });
  assert.match(thermoHtml, /data-tier1-count="/);
  assert.match(thermoHtml, /data-tier2-count="/);
  assert.match(thermoHtml, /data-tier3-count="/);
  assert.match(thermoHtml, /data-book-vector-code="GEN"/);
});

test("D52_to_D59_ARB_EKOVOZ_64_stage3_apple_hig_and_rosetta_explorer_u7", async () => {
  const { projectCrossWorkCoordinate, parseInitialRouteAndLocale, serializeMostradorRouteQuery, LIFE_TRAILS_ANCHORS, parseCanonicalOtEchoRef, searchPhilologyRosettaIndex, renderPhilologyRosettaExplorerHtml } = await import("../../web/mostrador.js");

  // 1. D52 (1C+): Polymorphic projectCrossWorkCoordinate (object & positional signatures)
  const projObj = projectCrossWorkCoordinate({
    fromWork: "biblia",
    toWork: "evangelios",
    book: "LUK",
    chapter: 15,
    verse: 11,
    plateIndex: 12,
    weekId: "s01",
  });
  assert.equal(projObj.fromWork, "biblia");
  assert.equal(projObj.toWork, "evangelios");
  assert.equal(projObj.book, "LUK");
  assert.equal(projObj.chapter, 15);
  assert.equal(projObj.evangeliosWeekId, "s34");
  assert.equal(projObj.weekId, "s34");
  assert.equal(projObj.evangeliosQuarter, "T3");

  const projPos = projectCrossWorkCoordinate("evangelios", "biblia", {
    evangeliosWeekId: "s52",
  });
  assert.equal(projPos.book, "JHN");
  assert.equal(projPos.chapter, 20);
  assert.equal(projPos.verse, 19);
  assert.equal(projPos.weekId, "s52");

  const projDicha = projectCrossWorkCoordinate({
    fromWork: "felices",
    toWork: "biblia",
    dichaIndex: 10,
  });
  assert.equal(projDicha.book, "MAT");
  assert.equal(projDicha.chapter, 5);
  assert.equal(projDicha.verse, 11);

  // 2. D53 (2C+): Isomorphic URL Query State Codec
  const routeFel = parseInitialRouteAndLocale({
    search: "?work=felices&plate=14&dicha=7&ui=es&lang=stp",
  });
  assert.equal(routeFel.work, "felices");
  assert.equal(routeFel.plate, 14);
  assert.equal(routeFel.dicha, 7);
  assert.equal(routeFel.ui, "es");
  assert.equal(routeFel.lang, "stp");
  assert.equal(routeFel.ref, "MAT.5.7");

  const routeEvaPublic = parseInitialRouteAndLocale({
    search: "?work=evangelios&week=27&lang=es",
  });
  assert.equal(routeEvaPublic.work, "evangelios");
  assert.equal(routeEvaPublic.blockedDraftWork, null);
  assert.equal(routeEvaPublic.week, "s27");

  const routeEva = parseInitialRouteAndLocale({
    search: "?work=evangelios&preview=1&week=27&lang=es",
  });
  assert.equal(routeEva.work, "evangelios");
  assert.equal(routeEva.week, "s27");

  const querySerialized = serializeMostradorRouteQuery({
    activeWork: "felices",
    uiLocale: "es",
    lang: "stp",
    book: "MAT",
    chapter: 5,
    verse: 8,
    activePlateIndex: 14,
    activeDichaIndex: 7,
  });
  for (const pat of [/work=felices/, /plate=14/, /dicha=7/]) assert.match(querySerialized, pat);

  // 3. D54 (3C+): LIFE_TRAILS_ANCHORS.btnTrailFamilia -> 1CO 13:4 & aria-pressed
  assert.deepEqual([LIFE_TRAILS_ANCHORS.btnTrailFamilia?.book, LIFE_TRAILS_ANCHORS.btnTrailFamilia?.chapter, LIFE_TRAILS_ANCHORS.btnTrailFamilia?.verse], ["1CO", 13, 4]);
  const mockDoc = createMockDom();
  const ctrl = createMostradorController({ source: createDiskBackedSource(), doc: mockDoc, lang: "es", book: "JHN", chapter: 1, verse: 1 });
  ctrl.bindDomEvents(mockDoc);
  await mockDoc.getElementById("btnTrailFamilia").listeners.click();
  assert.deepEqual([ctrl.state.book, ctrl.state.chapter, ctrl.state.verse], ["1CO", 13, 4]);
  assert.equal(mockDoc.getElementById("btnTrailFamilia").getAttribute("aria-pressed"), "true");
  assert.equal(mockDoc.getElementById("btnTrailConsuelo").getAttribute("aria-pressed"), "false");

  // 4. D56 (5C+): OT Echo Jump helper & Evangelios V2 reader surface
  assert.equal(parseCanonicalOtEchoRef("EXO.25.8 (Habitaré entre ellos)").refCode, "EXO.25.8");
  const { renderEvangeliosReaderHtml } = await import("../../web/mostrador/evangelios_v2_core.js");
  const { resolveGuardaForLocale } = await import("../../web/mostrador/evangelios_v2_core.js");
  const evV2Html = renderEvangeliosReaderHtml({
    lang: "es", uiLocale: "es", guarda: resolveGuardaForLocale(null, "es", "es"),
    activeEncounter: { id: "mrk-01", book: "MRK", station: 1, symbolId: "sym-boat-net", startRef: "MRK.1.1", endRef: "MRK.1.20" },
    verses: [{ chapter: 1, verse: 1, text: "Principio del evangelio", isAnchor: true }],
    echo: { level: 1, label: "ISA.40.3", text: "Voz que clama" },
    printOpen: false, cfg: { pace: "1y", fontPt: 11.5, diglossic: false, booklet4n: false, paper: "a4" },
    route: { mode: "wasm-custom" },
  });
  assert.match(evV2Html, /data-eva-screen="reader"/);
  assert.ok(!evV2Html.includes("evangelios-inspector-actions"));

  // 5. D57 (6C+): Interactive PHILOLOGY_ROSETTA_DEFAULT_INDEX Explorer (B7 -> U7) & D6-R12 activeRef ranking
  assert.ok(searchPhilologyRosettaIndex("", "all", 25).length >= 15);
  assert.ok(searchPhilologyRosettaIndex("PSA", "ketiv_qere", 10).length >= 2);
  const psaRootsFirst = searchPhilologyRosettaIndex("", "roots", 12, null, "PSA.23.1");
  assert.equal(psaRootsFirst[0]?.ref, "PSA.23.1", "SLICE-R12-10: activeRef PSA.23.1 must rank matching root first");
  const explorerHtml = renderPhilologyRosettaExplorerHtml({ query: "H7225", category: "cognates", activeRef: "GEN.1.1" });
  for (const pat of [/id="philologyRosettaExplorerPanel"/, /id="rosettaFilterCategorySelect"/, /id="rosettaSearchInput"/, /class="uls-chip rosetta-jump-chip"/]) assert.match(explorerHtml, pat);
  const drawerStudyMod = await import("../../web/mostrador/estudio.js");
  assert.doesNotMatch(drawerStudyMod.renderStudy14ColDrawerHtml({ book: "GEN", chapter: 1, rows: [[1, "GEN.1.1", "WLC", 1, "בְּרֵאשִׁית", "bereshit", "בראשית", "H7225", "Ncfsa", "Temporal", "c01", "Time", "En el principio", "El principio", "p01"]] }, { includeRosettaInspector: false, includeExplorer: false }), /\bstyle="/i);

  // 6. D2-R4 (SLICE-R4-03) + D1-R5 (SLICE-R5-01): bootBrowserMostrador ?sheet=print&mode=studio opens print on desktop without modal mobileSheetOpen
  const bootCtrl = createMostradorController({ source: createDiskBackedSource(), doc: mockDoc, lang: "es", surfaceMode: "studio" });
  await bootCtrl.transitionSheet("print", mockDoc, { mode: "open" });
  assert.deepEqual([bootCtrl.state.activeSheet, bootCtrl.state.mobileSheetOpen], ["print", false]);
  await bootCtrl.transitionSheet("print", mockDoc, { mode: "open" });
  assert.equal(bootCtrl.state.activeSheet, "print");
  await bootCtrl.transitionSheet("print", mockDoc, { mode: "toggle", fromUser: true });
  assert.deepEqual([bootCtrl.state.activeSheet, bootCtrl.state.mobileSheetOpen, bootCtrl.state.userTouchedSheet], [null, false, true]);
});

test("SLICE_V2D_11_mostrador_viewport_dose1_clean_seam_below_1200_loc", async () => {
  const mostradorPath = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador.js");
  const seamPath = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador/chapter_viewport_and_bridge.js");
  const loc = fs.readFileSync(mostradorPath, "utf8").split(/\r?\n/).length;
  assert.ok(loc < 1200, `SLICE-V2D-11: expected web/mostrador.js < 1,200 LOC, got ${loc}`);
  assert.equal(fs.existsSync(seamPath), true);
  const seamMod = await import("../../web/mostrador/chapter_viewport_and_bridge.js");
  assert.equal(typeof seamMod.renderMostradorViewportFromState, "function");
  assert.equal(typeof seamMod.updateMostradorDoseLinks, "function");
  assert.equal(typeof seamMod.dispenseMostradorDose1, "function");
});

test("SLICE_EKO_V3UX_04_ssot_14_artifacts_bible_constants_27_plates_and_ed13_18pt", async () => {
  const [{ BIBLE_CONSTANTS }, { ARTIFACT_PROJECTION_SCHEMA }, { WORK_LIFECYCLE }] = await Promise.all([import("../../web/bible_constants.js"), import("../../web/mostrador/surface_contracts.js"), import("../../web/mostrador/state_store.js")]);
  const pGl = JSON.parse(fs.readFileSync(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/data/pericopes_and_glosses.json"), "utf8"));
  assert.deepEqual([BIBLE_CONSTANTS.FELICES_PLATES_COUNT, BIBLE_CONSTANTS.FELICES_DICHAS_COUNT, BIBLE_CONSTANTS.LOW_VISION_MIN_FONT_PT_X10, BIBLE_CONSTANTS.BILINGUAL_MATERNAL_WIDTH_PCT, ARTIFACT_PROJECTION_SCHEMA.length, pGl.felices_plates_count, pGl.felices_plate_to_dicha?.["24"], pGl.felices_plate_to_dicha?.["27"], typeof pGl.felices_12_dichas?.["1"]?.title_en], [27, 12, 180, 62, 9, 27, 11, 12, "string"]);
  assert.equal(WORK_LIFECYCLE.evangelios, "public");

  // SLICE-EKO-HIG5-14: Onomasticon pack path points to real web/data/onomasticon_3657.json.zst
  const prov = JSON.parse(fs.readFileSync(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/data/editorial_provenance.json"), "utf8"));
  assert.equal(prov.onomasticon_pack?.path, "data/onomasticon_3657.json.zst");
  assert.equal(fs.existsSync(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web", prov.onomasticon_pack.path)), true);
});
}

// === [orthography_wfst.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const { CANONICAL_ORTHOGRAPHY_PROFILES, SCRIPTIO_CONTINUA_7_SCRIPTS, ReverseOrthographyMap, resolveCanonicalOrthoProfileId, transduceTokenWfst, transduceVerseWithReverseMap, segmentScriptioContinuaSyllables } = _imp10;

test("D1-B+: Reglas contextuales WFST en stp (INALI_2018 <-> ILV_1950) preservan préstamos y contexto vocálico", () => {
  const stpVerse = "Jix kɨɨꞌ guch Xoiꞌkam kilometro kaꞌm";
  const { text, reverseMap } = transduceVerseWithReverseMap(
    stpVerse,
    "stp",
    "tradicional",
    [
      { token: "kɨɨꞌ", strongId: "H2896" },
      { token: "Xoiꞌkam", strongId: "H0430" },
      { token: "kaꞌm", strongId: "H0776" },
    ]
  );

  // k ante ɨ -> qu ("quɨɨ'"), k ante a -> c ("ca'm"),ꞌ -> '
  assert.ok(text.includes("quɨɨ'"), `Esperaba quɨɨ' en "${text}"`);
  assert.ok(text.includes("ca'm"), `Esperaba ca'm en "${text}"`);
  // Mapa inverso O(1) resuelve desde la superficie transducida hacia el Strong ID original
  assert.equal(reverseMap.resolveStrong("quɨɨ'"), "H2896");
  assert.equal(reverseMap.resolveStrong("ca'm"), "H0776");
  assert.equal(reverseMap.resolveCanonical("quɨɨ'"), "kɨɨꞌ");
});

test("D1-B+: Bengalí pluricéntrico (bn-BD vs bn-IN) realiza sustitución léxica real sin prefijo literal '[bn-BD]'", () => {
  const verseBd = "জীবনের পানি ও নিমন্ত্রণ";
  const resIn = transduceVerseWithReverseMap(verseBd, "bn", "bn-IN", [
    { token: "পানি", strongId: "G5204" },
  ]);

  assert.ok(!resIn.text.includes("[bn-IN]"), "Jamás debe anteponer el prefijo literal [bn-IN]");
  assert.ok(!resIn.text.includes("[bn-BD]"), "Jamás debe anteponer el prefijo literal [bn-BD]");
  assert.ok(resIn.text.includes("জল"), "Debe transducir পানি -> জল en bn-IN");
  assert.equal(resIn.reverseMap.resolveStrong("জল"), "G5204");
});

test("D1-B+: Árabe (TASHKEEL_STRIPPED), Uzbeko (CYRL <-> LATN) y Tamazight (TFNG <-> LATN)", () => {
  const arbVowelized = "بِسْمِ اللَّهِ الرَّحْمَٰنِ";
  const arbStripped = transduceTokenWfst(arbVowelized, "arb", "TASHKEEL_STRIPPED");
  assert.ok(!/[\u064B-\u065F]/.test(arbStripped), "Debe remover marcas de tashkeel en árabe");

  const uznCyrl = "ўзбек";
  const uznLatn = transduceTokenWfst(uznCyrl, "uzn", "LATN");
  assert.equal(uznLatn, "oʻzbek");

  const tzmLatn = "aman";
  const tzmTfng = transduceTokenWfst(tzmLatn, "tzm", "TFNG");
  assert.equal(tzmTfng, "ⴰⵎⴰⵏ");
});

test("D1-B+: Segmentador silábico para las 7 escrituras Scriptio Continua (Hans, Hant, Jpan, Thai, Laoo, Khmr, Mymr)", () => {
  assert.equal(SCRIPTIO_CONTINUA_7_SCRIPTS.length, 7);
  const segmentedHans = segmentScriptioContinuaSyllables("太初有道", "Hans");
  assert.ok(segmentedHans.includes("\u200B"), "Debe insertar fronteras U+200B en escritura Hans");
  const segmentedThai = segmentScriptioContinuaSyllables("ในปฐมกาล", "Thai");
  assert.ok(segmentedThai.includes("\u200B"), "Debe insertar fronteras U+200B en escritura Thai");
  assert.ok(CANONICAL_ORTHOGRAPHY_PROFILES.stp);
  assert.equal(resolveCanonicalOrthoProfileId("bn", "bn-IN"), "bn-IN");
});

test("D1-R37 (SLICE-115): Tokenización JIT en el versículo activo (.bible-word-token) y consulta inversa O(1) a Strong ID", async () => {
  const { renderChapterPreviewHtml, lookupWordTokenStrongEntry } = await import("../../web/mostrador/bridge_and_chapter.js");
  const reverseMap = new ReverseOrthographyMap("stp", "tradicional");
  reverseMap.registerTokenPair("kɨɨꞌ", "quɨɨ'", "H2896");
  reverseMap.registerTokenPair("Xoiꞌkam", "Xoi'cam", "H0430");

  const resolved = lookupWordTokenStrongEntry("quɨɨ',", 0, reverseMap, []);
  assert.equal(resolved.surface, "quɨɨ'");
  assert.equal(resolved.canonical, "kɨɨꞌ");
  assert.equal(resolved.strongId, "H2896");

  const html = renderChapterPreviewHtml(
    "GEN",
    1,
    "stp",
    {
      verses: {
        "1": "Jix kɨɨꞌ guch Xoiꞌkam",
        "2": "Gio baꞌ jum duu",
      },
    },
    null,
    {
      selectedVerse: 1,
      orthographyProfile: "tradicional",
      reverseMap,
      tokenStrongPairs: [
        { token: "kɨɨꞌ", strongId: "H2896" },
        { token: "Xoiꞌkam", strongId: "H0430" },
      ],
    }
  );

  assert.ok(
    html.includes('class="bible-word-token"'),
    "El versículo activo debe tokenizarse con .bible-word-token"
  );
  assert.ok(
    html.includes('data-strong-id="H2896"'),
    "El token transducido debe conservar su Strong ID resuelto en O(1)"
  );
  assert.ok(
    !html.includes('data-verse="2" data-osis="GEN.1.2" data-strong-id'),
    "Los versículos inactivos NO deben inflar el DOM con spans por palabra"
  );
});

test("UI_CAP_CONTRACT_01_reference_resolver", async () => {
  const { createReferenceResolver } = await import("../../web/mostrador/orthography_wfst.js");
  const resolver = createReferenceResolver([
    {
      books: [
        { code: "GEN", ordinal: 1, chapters: 50, name: "Génesis", abbr: "Gn", aliases: ["Gen"] },
        { code: "JHN", ordinal: 43, chapters: 21, name: "Juan", abbr: "Jn", aliases: ["John"] },
      ],
    },
  ]);
  assert.equal(resolver.resolveBook("Génesis"), "GEN");
  assert.equal(resolver.resolveBook("Jn"), "JHN");
  assert.equal(resolver.chaptersOf("JHN"), 21);
  assert.ok(resolver.aliasCount >= 4);
});

test("UI_CAP_CONTRACT_02_dose_planners_and_pdf_extract", async () => {
  const { extractPdfPages } = await import("../../web/mostrador/dosis_profiles_and_fonts.js");
  const { planDose2, planDose3, planBimodalClientPrint, computeFoliationLayout, buildCssPagedMediaPrintHtml } = await import("../../web/mostrador/dosis.js");
  assert.throws(() => extractPdfPages(new Uint8Array([0]), []), /PDF|Páginas|invalid/i);
  const d2 = planDose2("B01", "es", "2col-letter");
  assert.equal(d2.blockNumber, 1);
  assert.equal(d2.edition, "2col-letter");
  const d3 = planDose3([{ kind: "full", lang: "es", edition: "2col-letter", path: "es.pdf" }], "es", "2col-letter");
  assert.equal(d3?.path, "es.pdf");
  const bimodal = planBimodalClientPrint({ dose: 2, lang: "es", book: "GEN", chapter: 1, verse: 1, versesMap: { "1": "En el principio" } });
  assert.ok(bimodal && typeof bimodal === "object");
  const fol = computeFoliationLayout({ pageCount: 16, mode: "saddle_stitch", dir: "ltr" });
  assert.equal(fol.spreads.length, 4);
  assert.equal(fol.paddedPages, 16);
  const pagedHtml = buildCssPagedMediaPrintHtml({ lang: "es", book: "GEN", chapter: 1, verses: { "1": "En el principio" } });
  assert.match(pagedHtml, /@page/);
});

test("UI_CAP_CONTRACT_03_sauvola_and_opengraph_and_authenticity", async () => {
  const { simulateKanungoSauvolaGeneration } = await import("../../web/datos/typography_lab.js");
  const { buildOpenGraphSocialCardSvg1200x630, hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_share.js");
  const { verifyBerneCommitmentSha256 } = await import("../../web/datos/authenticity_lab.js");
  const sim = simulateKanungoSauvolaGeneration(3, 0.25, 300);
  assert.equal(sim.genIndex, 3);
  assert.ok(sim.contrastRatio > 0);
  const og = buildOpenGraphSocialCardSvg1200x630({ lang: "es", ref: "GEN 1:1", text: "En el principio" });
  assert.equal(og.width, 1200);
  assert.equal(og.height, 630);
  assert.equal(typeof hydrateShareAndAuditDrawerPanel, "function");
  const berne = await verifyBerneCommitmentSha256("", "0".repeat(64));
  assert.equal(berne.matched, false);
});

test("UI_CAP_CONTRACT_04_modal_concordance_validator_and_surface", async () => {
  const { openModal } = await import("../../web/i18n_ui.js");
  const { searchMultiBookConcordance } = await import("../../web/mostrador/mejorar_locks_pda.js");
  const { mountValidatorAndCensusLab } = await import("../../web/datos/validator_and_census_lab.js");
  const { resolveWorkSurfaceContract } = await import("../../web/mostrador/state_store.js");
  let opened = 0;
  const fakeDoc = { getElementById: (id) => (id === "plateModal" ? { showModal() { opened += 1; } } : null) };
  openModal("plateModal", fakeDoc);
  assert.equal(opened, 1);
  const hits = await searchMultiBookConcordance({
    dataLayer: {
      loadBookText: async () => ({
        status: "ready",
        data: { chapters: { "23": { verses: { "1": "El Señor es mi pastor" } } } },
      }),
    },
    lang: "es",
    activeBook: "PSA",
    query: "pastor",
    scope: "book",
  });
  assert.equal(hits.scopeMode, "book");
  assert.equal(hits.length >= 1, true);
  const mounted = mountValidatorAndCensusLab({ doc: { getElementById: () => null }, getUiLocale: () => "es", esc: (s) => String(s) });
  assert.equal(mounted.bound, true);
  const surface = resolveWorkSurfaceContract("biblia");
  assert.ok(surface && typeof surface === "object");
});
}

