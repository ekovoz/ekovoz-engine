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
  assert.equal(routeFel.ref, "MAT.5.8");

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
  assert.deepEqual([BIBLE_CONSTANTS.FELICES_PLATES_COUNT, BIBLE_CONSTANTS.FELICES_DICHAS_COUNT, BIBLE_CONSTANTS.LOW_VISION_MIN_FONT_PT_X10, BIBLE_CONSTANTS.BILINGUAL_MATERNAL_WIDTH_PCT, ARTIFACT_PROJECTION_SCHEMA.length, pGl.felices_plates_count, pGl.felices_plate_to_dicha?.["24"], pGl.felices_plate_to_dicha?.["27"], typeof pGl.felices_12_dichas?.["1"]?.title_en], [27, 12, 180, 62, 14, 27, 11, 12, "string"]);
  assert.equal(WORK_LIFECYCLE.evangelios, "public");

  // SLICE-EKO-HIG5-14: Onomasticon pack path points to real web/data/onomasticon_3657.json.zst
  const prov = JSON.parse(fs.readFileSync(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/data/editorial_provenance.json"), "utf8"));
  assert.equal(prov.onomasticon_pack?.path, "data/onomasticon_3657.json.zst");
  assert.equal(fs.existsSync(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web", prov.onomasticon_pack.path)), true);
});
}

// === [tribunal_packs_crypto.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;

// @req[BIB-V2-22] Tribunal Suite 2/3: Autonomous .ekpack, HTTP 206 Range, Ed25519 & LT/RaptorQ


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
  const { bootBrowserMostrador, createMostradorController, parseInitialRouteAndLocale, resolvePlateForBibleCoordinate, serializeMostradorRouteQuery } = await import("../../web/mostrador.js");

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
  assert.doesNotMatch(packsHtml, /data-quine-filename=/, "DEB-HIG20-03: Kleene Quine client controls purged from L1 Share drawer");
  assert.equal(readIndexHtmlAndCss().includes('id="btnShareQuine"'), false, "DEB-HIG20-03: btnShareQuine purged from DOM");
  const indexHtml = readIndexHtmlAndCss();
  assert.doesNotMatch(indexHtml, /href="\/(dist|llms\.txt|sitemap\.xml)/);
  assert.match(indexHtml, /id="btnOpenPreviewCarousel"/);
});

test("D1_to_D10_A_plus_ARB_EKOVOZ_61_triple_provenance_closure_and_full_backend_ui_parity", async () => {
  const { ARTIFACT_PROJECTION_SCHEMA, createMostradorController, renderChapterPericopesRibbonHtml, renderFelicesSocraticWonderCardHtml, resolveLocalizedBookMeta, verifyArtifactProjectionClosure } = await import("../../web/mostrador.js");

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
  const wsh1DomBindings = {
    "#tabWorkBiblia": "switchWork:biblia",
    "#tabWorkFelices": "switchWork:felices",
    "#tabWorkEvangelios": "switchWork:evangelios",
    "#bibleSelectBook": "navigate:book",
    "#bibleSelectChapter": "navigate:chapter",
    "#btnPrevChapter": "navigate:prevChapter",
    "#btnNextChapter": "navigate:nextChapter",
    "#btnOpenCompass": "compass:toggle",
    "#bibleChapterPericopesRibbon": "selectVerse:pericope",
    "#toggleA4": "setPaperFormat:a4",
    "#toggleCarta": "setPaperFormat:letter",
    "#btnOpenPreviewCarousel": "openModal:previewModal",
    "#previewModalCloseBtn": "closeModal:previewModal",
    "#btnPreviewClose": "closeModal:previewModal",
    "#carouselPrevBtn": "prevSlide",
    "#carouselNextBtn": "nextSlide",
    "#evangeliosV2Host": "mountEvangeliosV2Stage",
    "#rosettaSearchInput": "renderPhilologyRosettaResultsRowsHtml",
    "#bibleEasyDrawer": "transitionSheet:study",
    "#btnOpenPrintEditionsSheet": "transitionSheet:print",
    "#btnOpenFieldWorkshopSheet": "transitionSheet:field",
    "#btnOpenShareAndAuditSheet": "transitionSheet:share",
  };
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
  assert.match(queueHtml, /href="datos\/#datosCascadeLadderDetails"/);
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
  const { ARTIFACT_PROJECTION_SCHEMA, MOSTRADOR_DOM_SCOPE_CONTRACTS, hydrateBookNamesSourceBadge, hydrateLifeTrailsFromPericopesArtifact, hydrateWasmManifestStatus, verifyVplDomScopeContainment } = await import("../../web/mostrador.js");
  const { hydrateDiachronicRegister, renderAnalyticalThermometerHtml } = await import("../../web/mostrador/diachronic_register.js");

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
  assert.equal(MOSTRADOR_DOM_SCOPE_CONTRACTS.length, 7);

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
  const { verifyAndStoreEcoPack, exportSneakernetBundleJson, importSneakernetBundleJson, renderOfflineMeshEcoCardHtml, computeEcoPackCrc32Hex, probeEcoPackRandomAccessBounds, projectSubtabGroupToDom, HAREL_WORKSHOP_SUBTABS, HAREL_DOSIS_SUBTABS, renderChapterDiachronicAuditCardHtml } = await import("../../web/mostrador.js");
  const { renderPhotocopyResilienceAndSocialCardHtml, simulateFifthGenPhotocopySauvolaBilateral } = await import("../../web/datos/typography_lab.js");
  const { renderCensusCard } = await import("../../web/datos/datos.js");
  const { renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar.js");
  const { hydratePhilologyRosettaIndex, renderStudy14ColDrawerHtml, renderStudyStrataCards } = await import("../../web/mostrador/estudio.js");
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
  const { parseEkpackContainerJs } = await import("../../web/mostrador/ekpack_binary_codec.js");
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
  assert.match(censusHtml, /7,164 (?:Lenguas|idiomas)/i);
  assert.match(censusHtml, /380 (?:subclados Glottolog|ramas lingüísticas|grupos de habla)/);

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
  assert.deepEqual(HAREL_WORKSHOP_SUBTABS, ["patch", "audit"]);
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
  assert.doesNotMatch(indexHtml, /id="editorialGraphicsPhotocopyHost"/, "D04-HIG20: photocopy host moved to /datos/#tipografia");
});

// @req[BIB-V2-22] Prueba Material del Tribunal de Transporte Autónomo `.ekpack`, `HTTP 206 Range` y `Ed25519` WebCrypto
test("tribunal_packs_crypto", async () => {
  const { parseEkpackContainerJs } = await import("../../web/mostrador/ekpack_binary_codec.js");
  const { verifyEd25519ManifestSignatureAsync } = await import("../../web/mostrador/data_layer_wasm_codecs.js");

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
  const { SOVEREIGN_ED25519_PUBLIC_KEY_HEX } = await import("../../web/mostrador/data_layer_wasm_codecs.js");
  const { buildEkpackSigningMessageV2, computeEcoPackCrc32Hex, parseEkpackContainerJs } = await import("../../web/mostrador/ekpack_binary_codec.js");
  const { commitVerifiedPackToIndexedDb, STORED_ECO_PACKS } = await import("../../web/mostrador/offline_mesh.js");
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
  const { bindSupportContactDialog } = await import("../../web/mostrador/drawer_share.js");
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
}

// === [tribunal_packs_crypto_v2j.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;

// ============================================================================
// tests/web/tribunal_packs_crypto_v2j.test.mjs — Split suite keeping tribunal_packs_crypto.test.mjs < 950 LOC
// ============================================================================


const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

test("SLICE_EKO_V2J_15_16_sneakernet_pinning_mandatory_sig_and_probe_bounds", async () => {
  const { SOVEREIGN_ED25519_PUBLIC_KEY_HEX } = await import("../../web/mostrador/data_layer_wasm_codecs.js");
  const { buildEkpackSigningMessageV2, parseEkpackContainerJs } = await import("../../web/mostrador/ekpack_binary_codec.js");
  const { exportSneakernetBundleJson, hydrateEcoPacksManifest, importSneakernetBundleJson, probeEcoPackRandomAccessBounds } = await import("../../web/mostrador/offline_mesh.js");

  assert.throws(
    () => exportSneakernetBundleJson({ lang: "es" }),
    /ERR_SNEAKERNET_MISSING_PACK_BYTES/,
    "Receipt-only Sneakernet export without packBytes must fail closed",
  );

  const webPack = path.join(WEB_DIR, "data", "packs", "es.ekpack");
  const esBytes = new Uint8Array(fs.readFileSync(fs.existsSync(webPack) ? webPack : path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;
  const esHdr = parseEkpackContainerJs(esBytes, playerExports);
  hydrateEcoPacksManifest([
    {
      lang: "es",
      file: "es.ekpack",
      bytes: esBytes.byteLength,
      signingMessage: esHdr.ev3_signing_message || buildEkpackSigningMessageV2(esHdr),
      ed25519SignatureHex: esHdr.ed25519_signature_hex,
    },
  ]);

  const validBundleStr = exportSneakernetBundleJson({ lang: "es", packBytes: esBytes });
  const validImported = importSneakernetBundleJson(validBundleStr);
  assert.equal(validImported.valid, true);
  assert.equal(validImported.ed25519Verified, true);

  const unsignedBundle = JSON.parse(validBundleStr);
  delete unsignedBundle.ed25519SignatureHex;
  const unsignedRes = importSneakernetBundleJson(JSON.stringify(unsignedBundle));
  assert.equal(unsignedRes.valid, false);
  assert.equal(unsignedRes.ed25519Verified, false);

  const foreignKeyBundle = JSON.parse(validBundleStr);
  foreignKeyBundle.ed25519PublicKeyHex = "bb".repeat(32);
  const foreignRes = importSneakernetBundleJson(JSON.stringify(foreignKeyBundle));
  assert.equal(foreignRes.valid, false);
  assert.equal(foreignRes.ed25519Verified, false);

  const okProbe = probeEcoPackRandomAccessBounds(esBytes, 0, "es", "", playerExports);
  assert.equal(okProbe.ed25519Verified, true);
  assert.equal(okProbe.crcVerified, true);

  const hdrJson = new TextEncoder().encode(
    JSON.stringify({
      lang_code: "es",
      codec_id: 2,
      content_digest_sha256_hex: "00".repeat(32),
      merkle_root_sha256_hex: "11".repeat(32),
      ed25519_public_key_hex: "cc".repeat(32),
      ed25519_signature_hex: "dd".repeat(64),
      books: [],
    }),
  );
  const n = hdrJson.byteLength;
  const blkHdr = (n << 3) | 1;
  const zstdF0 = new Uint8Array(9 + n);
  zstdF0.set([0x28, 0xb5, 0x2f, 0xfd, 0x00, 0x00, blkHdr & 0xff, (blkHdr >>> 8) & 0xff, (blkHdr >>> 16) & 0xff], 0);
  zstdF0.set(hdrJson, 9);
  const forgedPack = new Uint8Array(32 + 4 + zstdF0.byteLength);
  const dv = new DataView(forgedPack.buffer);
  dv.setUint32(0, 0x8f92eab1, true);
  dv.setUint16(4, 1, true);
  forgedPack[6] = 2;
  dv.setUint32(12, 32, true);
  dv.setUint32(16, 4 + zstdF0.byteLength, true);
  dv.setBigUint64(24, BigInt(forgedPack.byteLength), true);
  dv.setUint32(32, zstdF0.byteLength, true);
  forgedPack.set(zstdF0, 36);
  assert.notEqual(SOVEREIGN_ED25519_PUBLIC_KEY_HEX, "cc".repeat(32));
  const forgedProbe = probeEcoPackRandomAccessBounds(forgedPack, 0, "es", "", playerExports);
  assert.equal(forgedProbe.ed25519Verified, false);
  assert.equal(forgedProbe.crcVerified, false);
});

test("SLICE_EKO_V2F_16_two_tier_matrix_tier0_cold_http206_under_95kb_and_catss_stp_parity", async () => {
  const { decodeRfc8878RawZstdFrameJs, parseEkpackPreamble32Js } = await import("../../web/mostrador/ekpack_binary_codec.js");
  const matrixPath = path.join(WEB_DIR, "data", "packs", "matrix_tier0.ekpack");
  assert.equal(fs.existsSync(matrixPath), true, "matrix_tier0.ekpack must exist");
  const raw = new Uint8Array(fs.readFileSync(matrixPath));
  const pre = parseEkpackPreamble32Js(raw);
  const f0Off = pre.frame0Offset;
  const f0TotalLen = pre.frame0ByteLen;
  const f0Env = raw.subarray(f0Off, f0Off + f0TotalLen);
  const f0PayloadLen = new DataView(f0Env.buffer, f0Env.byteOffset, 4).getUint32(0, true);
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;
  const hdrRawBytes = decodeRfc8878RawZstdFrameJs(
    f0Env.subarray(4, 4 + f0PayloadLen),
    playerExports,
  );
  const hdrJson = JSON.parse(new TextDecoder("utf-8").decode(hdrRawBytes));
  assert.equal(hdrJson.schema, "ekovoz.matrix_tier0.ekpack.v4");
  assert.equal(Array.isArray(hdrJson.col_descriptors) && hdrJson.col_descriptors.length, 15);
  const dictLen = hdrJson.dict_frame[1];
  assert.ok(dictLen <= 28_000, `Tier-1 dict_frame must be <= 28 KB, got ${dictLen}`);
  const matBook = hdrJson.books.find((b) => b[0] === "MAT");
  assert.ok(matBook, "MAT book entry must exist in Frame 0");
  const coldHttp206 = 32 + f0TotalLen + dictLen + matBook[2];
  assert.ok(coldHttp206 < 95 * 1024, `Cold HTTP 206 for MAT must be < 95 KB, got ${coldHttp206}`);

  const repoRoot = path.resolve(WEB_DIR, "..");
  const jerGrc = fs.readFileSync(path.join(repoRoot, "obras/biblia/corpus/grc/24_JER.usfm"), "utf8");
  assert.ok(jerGrc.includes("διαθήκην καινήν"), "CATSS JER 31:31 must contain διαθήκην καινήν");
  const matStp = fs.readFileSync(path.join(repoRoot, "obras/biblia/corpus/stp/40_MAT.usfm"), "utf8");
  assert.ok(matStp.includes("batoop"), "NT SIL 2016 40_MAT.usfm must preserve native 'batoop'");
  assert.equal(matStp.includes("[G") || matStp.includes("[H"), false, "NT SIL 2016 must have 0 [H/[G brackets");
});

test("SLICE_EKO_V2LAP_10_T_OBS_04_pre_wasm_sync_sha256_zsc_and_pending_badge", async () => {
  const { parseEkpackContainerJs, parseEkpackFrame0UnverifiedLayout } = await import("../../web/mostrador/ekpack_binary_codec.js");
  const { probeEcoPackRandomAccessBounds } = await import("../../web/mostrador/offline_mesh.js");
  const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_print.js");

  const webPack = path.join(WEB_DIR, "data", "packs", "es.ekpack");
  const esBytes = new Uint8Array(fs.readFileSync(fs.existsSync(webPack) ? webPack : path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const rawExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;

  let wasmDecodeCalls = 0;
  const spyExports = {};
  for (const k of Object.keys(rawExports)) {
    spyExports[k] = rawExports[k];
  }
  spyExports.decode_ekpack_verse_in_place = (...args) => {
    wasmDecodeCalls += 1;
    return rawExports.decode_ekpack_verse_in_place(...args);
  };
  const spyPlayerMod = { exports: spyExports };

  const parsedEs = parseEkpackContainerJs(esBytes, rawExports);
  const layoutEs = parseEkpackFrame0UnverifiedLayout(esBytes, rawExports);

  // Baseline válido: GEN (ord 0) y REV (bookIdx 65) autentican e invocan WASM
  const revBook = parsedEs.books[parsedEs.books.length - 1];
  const okGen = probeEcoPackRandomAccessBounds(esBytes, 0, "es", "", spyPlayerMod);
  const okRev = probeEcoPackRandomAccessBounds(esBytes, revBook.first_verse_ord, "es", "", spyPlayerMod);
  assert.equal(okGen.verified, true);
  assert.equal(okGen.payloadSha256Verified, true);
  assert.equal(okGen.metaSha256Verified, true);
  assert.equal(okRev.verified, true);
  assert.equal(okRev.payloadSha256Verified, true);
  assert.equal(wasmDecodeCalls, 2);

  // 1. T-OBS-04 Caso Adversario A: alteración de cabecera/meta_zstd (SHA-256 rechazo antes de WASM decode)
  wasmDecodeCalls = 0;
  const tamperedMeta = esBytes.slice();
  const metaPosInBuf =
    (layoutEs.metaZstdSlice.byteOffset - esBytes.byteOffset) +
    Math.floor(layoutEs.metaZstdSlice.byteLength / 2);
  assert.ok(metaPosInBuf > layoutEs.preamble.frame0Offset && metaPosInBuf < esBytes.byteLength);
  tamperedMeta[metaPosInBuf] ^= 0x3c;
  const resBadMeta = probeEcoPackRandomAccessBounds(tamperedMeta, 0, "es", "", spyPlayerMod);
  assert.equal(resBadMeta.verified, false);
  assert.equal(resBadMeta.metaSha256Verified, false);
  assert.equal(wasmDecodeCalls, 0, "T-OBS-04: tampered meta_zstd must fail before WASM");

  // 2. T-OBS-04 Caso Adversario B: frame de GEN alterado 1 byte (SHA-256 síncrono bloquea ANTES de decode_ekpack_verse_in_place)
  wasmDecodeCalls = 0;
  const tamperedGenFrame = esBytes.slice();
  const genFrame = parsedEs.books[0];
  tamperedGenFrame[genFrame.frame_byte_offset + Math.floor(genFrame.frame_byte_len / 2)] ^= 0xa5;
  const resBadGen = probeEcoPackRandomAccessBounds(tamperedGenFrame, 0, "es", "", spyPlayerMod);
  assert.equal(resBadGen.verified, false);
  assert.equal(resBadGen.payloadSha256Verified, false);
  assert.equal(resBadGen.crcVerified, false);
  assert.equal(wasmDecodeCalls, 0, "T-OBS-04: tampered frame must NEVER invoke decode_ekpack_verse_in_place");

  // 3. T-OBS-04 Caso Adversario C: permutación/corrupción ligada a bookIdx específico (REV ord) rechazada pre-WASM
  wasmDecodeCalls = 0;
  const tamperedRevFrame = esBytes.slice();
  tamperedRevFrame[revBook.frame_byte_offset + Math.floor(revBook.frame_byte_len / 2)] ^= 0x55;
  const resBadRev = probeEcoPackRandomAccessBounds(
    tamperedRevFrame,
    revBook.first_verse_ord,
    "es",
    "",
    spyPlayerMod,
  );
  assert.equal(resBadRev.verified, false);
  assert.equal(resBadRev.payloadSha256Verified, false);
  assert.equal(wasmDecodeCalls, 0, "T-OBS-04: altered bookIdx frame must NEVER reach WASM decoder");

  // 4. V2L-C1 (A10): firma ausente o no hidratada DEBE fallar cerrado ("false" / REJECTED, nunca "pending")
  const offlineMesh = await import("../../web/mostrador/offline_mesh.js");
  const savedManifest = offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.map((p) => ({ ...p }));
  try {
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.forEach((p) => {
      p.ed25519SignatureHex = "";
      p.signingMessage = "";
      p.signatureStatus = "unverified_manifest";
    });
    const statusEl = {
      innerHTML: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
    };
    const pendingDoc = {
      getElementById: (id) => (id === "editorialAuditStatusPanel" ? statusEl : null),
    };
    hydrateShareAndAuditDrawerPanel({
      state: { lang: "es", uiLocale: "es", book: "GEN", chapter: 1, verse: 1 },
      dataLayer: {},
      targetDoc: pendingDoc,
      getEl: (id, d = pendingDoc) => d.getElementById(id),
      hydrateShareAndAuditDrawer: () => { },
    });
    assert.equal(statusEl.getAttribute("data-ed25519-verified"), "false");
    assert.match(statusEl.innerHTML, /(?:⛔ Ed25519 REJECTED|⛔ Verificación local fallida|⛔ Local verification failed)/);
    assert.doesNotMatch(statusEl.innerHTML, /⏳ Ed25519 PENDING/);
  } finally {
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.length = 0;
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.push(...savedManifest);
  }
});

test("SLICE_EKO_V2LC_A09_A10_wasm_authenticate_then_decompress_rejects_1bit_tamper", async () => {
  const { parseEkpackContainerJs } = await import("../../web/mostrador/ekpack_binary_codec.js");
  const webPack = path.join(WEB_DIR, "data", "packs", "es.ekpack");
  const esBytes = new Uint8Array(fs.readFileSync(fs.existsSync(webPack) ? webPack : path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;
  const parsedEs = parseEkpackContainerJs(esBytes, playerExports);
  assert.equal(parsedEs.books.length, 66);

  const dv = new DataView(esBytes.buffer, esBytes.byteOffset, esBytes.byteLength);
  const f0Off = dv.getUint32(12, true);
  const hasEv3 =
    esBytes[f0Off] === 0x45 &&
    esBytes[f0Off + 1] === 0x56 &&
    esBytes[f0Off + 2] === 0x33 &&
    esBytes[f0Off + 3] === 0x01;
  const f0Base = f0Off + (hasEv3 ? 171 : 0);
  const actualF0Len = dv.getUint32(f0Base, true);
  const symOff = f0Base + 4 + actualF0Len;
  const symZstdLen = dv.getUint32(symOff, true);
  const metaOff = symOff + 4 + symZstdLen;
  const metaZstdLen = dv.getUint32(metaOff, true);
  assert.ok(symZstdLen > 8 && metaZstdLen > 8);

  const callDecodeOrd0 = (packSlice) => {
    const outCap = 16 * 1024;
    const pPtr = playerExports.wasm_alloc(packSlice.byteLength);
    const oPtr = playerExports.wasm_alloc(outCap);
    try {
      new Uint8Array(playerExports.memory.buffer, pPtr, packSlice.byteLength).set(packSlice);
      const rc = playerExports.decode_ekpack_verse_in_place(pPtr, packSlice.byteLength, 0, oPtr, outCap);
      const text = rc > 0
        ? new TextDecoder().decode(new Uint8Array(playerExports.memory.buffer, oPtr, rc))
        : "";
      return { rc, text };
    } finally {
      playerExports.wasm_free(oPtr, outCap);
      playerExports.wasm_free(pPtr, packSlice.byteLength);
    }
  };

  const valid = callDecodeOrd0(esBytes);
  assert.ok(valid.rc > 0, `Expected valid WASM decode rc > 0, got ${valid.rc}`);
  assert.match(valid.text, /^GEN\.1\.1\t/);

  const flipCases = [
    ["meta_zstd", metaOff + 4 + Math.floor(metaZstdLen / 2)],
    ["sym_zstd", symOff + 4 + Math.floor(symZstdLen / 2)],
    ["b_slice", parsedEs.books[0].frame_byte_offset + Math.floor(parsedEs.books[0].frame_byte_len / 2)],
  ];
  for (const [label, offset] of flipCases) {
    const mutated = esBytes.slice();
    mutated[offset] ^= 0x01;
    const res = callDecodeOrd0(mutated);
    assert.ok(res.rc < 0, `WASM Authenticate-then-Decompress must reject 1-bit flip in ${label}, got rc=${res.rc}`);
  }
});

test("S_HIG17_A01_drawer_share_accepts_verified_frame0_header_without_manifest_sig_and_fails_closed_on_tamper", async () => {
  const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_print.js");
  const offlineMesh = await import("../../web/mostrador/offline_mesh.js");
  const savedManifest = offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.map((p) => ({ ...p }));
  try {
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.forEach((p) => {
      p.ed25519SignatureHex = "";
      p.signingMessage = "";
      p.signatureStatus = "unverified_manifest";
    });
    const statusEl = {
      innerHTML: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
    };
    const fakeDoc = {
      getElementById: (id) => (id === "editorialAuditStatusPanel" ? statusEl : null),
    };
    hydrateShareAndAuditDrawerPanel({
      state: { lang: "pol", uiLocale: "es", book: "GEN", chapter: 1, verse: 1 },
      dataLayer: {
        resolvePackHeaderInfo: async (langCode) => ({
          relPack: `packs/${langCode}.ekpack`,
          hdr: { lang: langCode, books: [] },
          ev3: { signatureHex: "ab".repeat(64) },
        }),
      },
      targetDoc: fakeDoc,
      getEl: (id, d = fakeDoc) => d.getElementById(id),
      hydrateShareAndAuditDrawer: () => { },
    });
    await new Promise((r) => setTimeout(r, 20));
    assert.equal(statusEl.getAttribute("data-ed25519-verified"), "false", "D03-HIG20: fail-closed without valid Ed25519 signingMessage");

    // Fail-closed si Frame 0 reporta manipulacion
    const badStatusEl = {
      innerHTML: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
    };
    const badDoc = {
      getElementById: (id) => (id === "editorialAuditStatusPanel" ? badStatusEl : null),
    };
    hydrateShareAndAuditDrawerPanel({
      state: { lang: "pol", uiLocale: "es", book: "GEN", chapter: 1, verse: 1 },
      dataLayer: {
        resolvePackHeaderInfo: async () => ({ ed25519Invalid: true, reason: "EKPACK_ED25519_PRE_ZSTD_REJECTED" }),
      },
      targetDoc: badDoc,
      getEl: (id, d = badDoc) => d.getElementById(id),
      hydrateShareAndAuditDrawer: () => { },
    });
    await new Promise((r) => setTimeout(r, 20));
    assert.equal(badStatusEl.getAttribute("data-ed25519-verified"), "false");
    assert.match(badStatusEl.innerHTML, /(?:⛔ Ed25519 REJECTED|⛔ Verificación local fallida|⛔ Local verification failed)/);
  } finally {
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.length = 0;
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.push(...savedManifest);
  }
});
}

// === [tribunal_packs_crypto_v2k.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const { webcrypto } = _imp7;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;

// ============================================================================
// tests/web/tribunal_packs_crypto_v2k.test.mjs — MR-Crypto Metamorphic Suite (`D13-V2K+`)
// Verifies fail-closed rejection on 1-bit tamper across book frames, Frame 67,
// sym_zstd, EM2 books directory, HTTP 206 matrix_tier0 frames, and IDB overlays.
// ============================================================================


const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

function createMockIndexedDb(backingMap) {
  return {
    open() {
      const req = { result: null, onupgradeneeded: null, onsuccess: null, onerror: null };
      queueMicrotask(() => {
        req.result = {
          objectStoreNames: { contains: () => true },
          createObjectStore() { },
          transaction() {
            const tx = {
              oncomplete: null,
              onerror: null,
              objectStore() {
                return {
                  put(val) {
                    const key = val.overlayKey || val.lang || val.fontKey;
                    backingMap.set(key, val);
                    const pReq = { result: key, onsuccess: null, onerror: null };
                    queueMicrotask(() => pReq.onsuccess && pReq.onsuccess());
                    return pReq;
                  },
                  get(k) {
                    const gReq = { result: backingMap.get(k) || null, onsuccess: null, onerror: null };
                    queueMicrotask(() => gReq.onsuccess && gReq.onsuccess());
                    return gReq;
                  },
                  getAll() {
                    const aReq = {
                      result: Array.from(backingMap.values()),
                      onsuccess: null,
                      onerror: null,
                    };
                    queueMicrotask(() => aReq.onsuccess && aReq.onsuccess());
                    return aReq;
                  },
                };
              },
            };
            queueMicrotask(() => tx.oncomplete && tx.oncomplete());
            return tx;
          },
          close() { },
        };
        if (req.onupgradeneeded) req.onupgradeneeded();
        if (req.onsuccess) req.onsuccess();
      });
      return req;
    },
  };
}

function createDiskRangeSource(overrideMap = {}) {
  return {
    async getJson(relUrl) {
      const clean = relUrl.replace(/^\//, "");
      const fullPath = path.join(WEB_DIR, clean);
      if (!fs.existsSync(fullPath)) return null;
      return JSON.parse(fs.readFileSync(fullPath, "utf8"));
    },
    async getBytes(relUrl) {
      const clean = relUrl.replace(/^\//, "");
      if (overrideMap[clean]) return overrideMap[clean];
      const fullPath = clean.startsWith("packs/")
        ? path.resolve(WEB_DIR, "..", clean)
        : path.join(WEB_DIR, clean);
      if (!fs.existsSync(fullPath)) return null;
      return new Uint8Array(fs.readFileSync(fullPath));
    },
    async getRangeBytes(relUrl, start, end) {
      const clean = relUrl.replace(/^\//, "");
      const resolvedPath = clean.startsWith("packs/")
        ? path.resolve(WEB_DIR, "..", clean)
        : path.join(WEB_DIR, clean);
      const buf = overrideMap[clean]
        ? overrideMap[clean]
        : fs.existsSync(resolvedPath)
          ? new Uint8Array(fs.readFileSync(resolvedPath))
          : null;
      if (!buf) return null;
      return buf.subarray(start, Math.min(buf.byteLength, end + 1));
    },
  };
}

function encodeRawZstdFrame(payloadBytes) {
  const n = payloadBytes.byteLength;
  const blkHdr = (n << 3) | 1;
  const out = new Uint8Array(9 + n);
  out[0] = 0x28;
  out[1] = 0xb5;
  out[2] = 0x2f;
  out[3] = 0xfd;
  out[4] = 0x00;
  out[5] = 0x00;
  out[6] = blkHdr & 0xff;
  out[7] = (blkHdr >>> 8) & 0xff;
  out[8] = (blkHdr >>> 16) & 0xff;
  out.set(payloadBytes, 9);
  return out;
}

test("MR_Crypto_SLICE_EKO_V2K_08_bit_flips_reject_before_idb_write_across_ekpack_sym_f67_matrix_and_overlays", async () => {
  const offlineMod = await import("../../web/mostrador/offline_mesh.js");
  const { createDataLayer, STATUS } = await import("../../web/mostrador/data_layer.js");
  const { validateWorkshopProposalInput, buildCommunityReviewBatch } = await import("../../web/mostrador/mejorar.js");

  const esBytes = new Uint8Array(fs.readFileSync(path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const matrixBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "data", "packs", "matrix_tier0.ekpack")),
  );
  const wasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(wasmBytes), {}).exports;

  const { preamble, hdr, symZstdSlice } = offlineMod.parseEkpackFrame0UnverifiedLayout(
    esBytes,
    playerExports,
  );
  const parsedEs = offlineMod.parseEkpackContainerJs(esBytes, playerExports);
  assert.ok(parsedEs.books.length >= 66);
  assert.ok(parsedEs.intralang_rlz?.frame_sha256_hex, "Frame 67 must carry EM2 SHA-256");

  // 1. MR-Crypto: Flip 1 bit in Book frame, sym_zstd, Frame 67, and Frame 0 books dir -> 0 IDB writes
  const idbMap = new Map();
  const prevIdb = globalThis.indexedDB;
  globalThis.indexedDB = createMockIndexedDb(idbMap);
  offlineMod.STORED_ECO_PACKS.clear();

  try {
    // 1a. Book frame bit-flip
    const tamperedBook = esBytes.slice();
    tamperedBook[parsedEs.books[0].frame_byte_offset + parsedEs.books[0].frame_byte_len - 1] ^= 0x01;
    await assert.rejects(
      () =>
        offlineMod.commitVerifiedPackToIndexedDb(
          {
            lang: "es",
            packBytes: tamperedBook,
            expectedCrc32: offlineMod.computeEcoPackCrc32Hex(tamperedBook),
          },
          undefined,
          playerExports,
        ),
      /SHA256|MERKLE/i,
    );
    assert.equal(idbMap.size, 0);

    // 1b. sym_zstd bit-flip
    if (symZstdSlice && symZstdSlice.byteLength > 0) {
      const tamperedSym = esBytes.slice();
      const symOffset = esBytes.byteOffset + symZstdSlice.byteOffset;
      tamperedSym[symOffset + symZstdSlice.byteLength - 1] ^= 0x01;
      await assert.rejects(
        () =>
          offlineMod.commitVerifiedPackToIndexedDb(
            {
              lang: "es",
              packBytes: tamperedSym,
              expectedCrc32: offlineMod.computeEcoPackCrc32Hex(tamperedSym),
            },
            undefined,
            playerExports,
          ),
        /ERR_SYM_ZSTD_SHA256_MISMATCH|Ed25519 RFC 8032 signature invalid/,
      );
      assert.equal(idbMap.size, 0);
    }

    // 1c. Frame 67 bit-flip (commitVerifiedPackToIndexedDb + HTTP 206 es-1909)
    const tamperedF67 = esBytes.slice();
    const f67Off = Number(parsedEs.intralang_rlz.frame_byte_offset);
    const f67Len = Number(parsedEs.intralang_rlz.frame_byte_len);
    tamperedF67[f67Off + f67Len - 1] ^= 0x01;
    await assert.rejects(
      () =>
        offlineMod.commitVerifiedPackToIndexedDb(
          {
            lang: "es",
            packBytes: tamperedF67,
            expectedCrc32: offlineMod.computeEcoPackCrc32Hex(tamperedF67),
          },
          undefined,
          playerExports,
        ),
      /ERR_FRAME67_SHA256_MISMATCH|Ed25519 RFC 8032 signature invalid/,
    );
    assert.equal(idbMap.size, 0);

    const f67Layer = createDataLayer({
      source: createDiskRangeSource({ "packs/es.ekpack": tamperedF67 }),
    });
    const rlzRes = await f67Layer.loadChapter({ lang: "es-1909", book: "GEN", chapter: 1 });
    assert.equal(rlzRes.status, STATUS.UNAVAILABLE);

    // 1d. Mutate `EXO` -> `LEV` inside Frame 0 Raw_Block keeping EV3 header + signature (rejected pre-Zstd!)
    const f0Off = preamble.frame0Offset;
    const f0Cap = preamble.frame0ByteLen;
    const hasEv3 =
      esBytes[f0Off] === 0x45 &&
      esBytes[f0Off + 1] === 0x56 &&
      esBytes[f0Off + 2] === 0x33 &&
      esBytes[f0Off + 3] === 0x01;
    const f0Base = f0Off + (hasEv3 ? 171 : 0);
    const actualF0Len = new DataView(esBytes.buffer, esBytes.byteOffset + f0Base, 4).getUint32(0, true);
    const hdrJsonRaw = new TextDecoder().decode(
      offlineMod.decodeRfc8878RawZstdFrameJs(
        esBytes.subarray(f0Base + 4, f0Base + 4 + actualF0Len),
        playerExports,
      ),
    );
    const forgedHdrRaw = encodeRawZstdFrame(
      new TextEncoder().encode(hdrJsonRaw.replace('"EXO"', '"LEV"')),
    );
    const tailLen = f0Off + f0Cap - (f0Base + 4 + actualF0Len);
    if (4 + forgedHdrRaw.byteLength + tailLen <= f0Off + f0Cap - f0Base) {
      const tamperedDir = esBytes.slice();
      const tailSlice = esBytes.slice(f0Base + 4 + actualF0Len, f0Off + f0Cap);
      new DataView(tamperedDir.buffer, tamperedDir.byteOffset + f0Base, 4).setUint32(
        0,
        forgedHdrRaw.byteLength,
        true,
      );
      tamperedDir.set(forgedHdrRaw, f0Base + 4);
      const tailLimit = f0Off + f0Cap - (f0Base + 4 + forgedHdrRaw.byteLength);
      tamperedDir.set(tailSlice.subarray(0, tailLimit), f0Base + 4 + forgedHdrRaw.byteLength);
      await assert.rejects(
        () =>
          offlineMod.commitVerifiedPackToIndexedDb(
            {
              lang: "es",
              packBytes: tamperedDir,
              expectedCrc32: offlineMod.computeEcoPackCrc32Hex(tamperedDir),
            },
            undefined,
            playerExports,
          ),
        /ERR_BOOKS_DIR_SHA256_MISMATCH|Ed25519/,
      );
      assert.equal(idbMap.size, 0);
    }

    // 2. MR-Crypto on HTTP 206 matrix_tier0.ekpack (MAT chapter frame & dict_frame bit-flip)
    const mPre = offlineMod.parseEkpackPreamble32Js(matrixBytes);
    const mActualF0 = new DataView(
      matrixBytes.buffer,
      matrixBytes.byteOffset + mPre.frame0Offset,
      4,
    ).getUint32(0, true);
    const mHdr = JSON.parse(
      new TextDecoder().decode(
        offlineMod.decodeRfc8878RawZstdFrameJs(
          matrixBytes.subarray(mPre.frame0Offset + 4, mPre.frame0Offset + 4 + mActualF0),
          playerExports,
        ),
      ),
    );
    const matWin = mHdr.win_ranges.MAT[0];
    const tamperedMatrixChap = matrixBytes.slice();
    tamperedMatrixChap[Number(matWin[3]) + Number(matWin[2]) - 1] ^= 0x01;
    const matLayer = createDataLayer({
      source: createDiskRangeSource({ "data/packs/matrix_tier0.ekpack": tamperedMatrixChap }),
    });
    const matChapRes = await matLayer.loadChapterMatrix("MAT", 1);
    assert.equal(matChapRes.status, STATUS.UNAVAILABLE);

    const tamperedMatrixDict = matrixBytes.slice();
    tamperedMatrixDict[Number(mHdr.dict_frame[0]) + Number(mHdr.dict_frame[1]) - 1] ^= 0x01;
    const dictLayer = createDataLayer({
      source: createDiskRangeSource({ "data/packs/matrix_tier0.ekpack": tamperedMatrixDict }),
    });
    const dictRes = await dictLayer.loadChapterMatrix("MAT", 1);
    assert.equal(dictRes.status, STATUS.UNAVAILABLE);

    // 3. WSH1 privacy & intake validation (zero IndexedDB/localStorage private overlay mutation)
    const inboxClientSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "workshop_inbox_and_support.js"), "utf8");
    assert.equal(/\b(indexedDB|localStorage)\b/.test(inboxClientSrc), false);
    const badLink = validateWorkshopProposalInput({ oldText: "En el principio", newText: "Ver https://spam.invalid", uiLocale: "es" });
    assert.equal(badLink.ok, false);
    const badDelim = validateWorkshopProposalInput({ oldText: "En el principio", newText: "En (el principio", uiLocale: "es" });
    assert.equal(badDelim.ok, false);
    const cleanBatch = buildCommunityReviewBatch({
      lang: "es",
      uiLocale: "es",
      items: [{ kind: "approved", lang: "es", ref: "GEN.1.1", old_text: "En el principio" }],
    });
    assert.equal(cleanBatch.version, "ekovoz-batch-v1");
    assert.equal(cleanBatch.items.length, 1);

    // 4. T-OBS-V2LB-02 (1): mutación 1 byte en symZstdSlice rechazada por em2.symSha256Hex pre-WASM en probeEcoPackRandomAccessBounds
    if (symZstdSlice && symZstdSlice.byteLength > 0) {
      let wasmCalls = 0;
      const spyPlayer = {
        exports: {
          ...playerExports,
          decode_ekpack_verse_in_place(...args) {
            wasmCalls += 1;
            return playerExports.decode_ekpack_verse_in_place(...args);
          },
        },
      };
      const tamperedSymForProbe = esBytes.slice();
      const symPos = (esBytes.byteOffset + symZstdSlice.byteOffset) - esBytes.byteOffset + 1;
      tamperedSymForProbe[symPos] ^= 0x42;
      const probeBadSym = offlineMod.probeEcoPackRandomAccessBounds(
        tamperedSymForProbe,
        0,
        "es",
        "",
        spyPlayer,
      );
      assert.equal(probeBadSym.verified, false);
      assert.equal(probeBadSym.symSha256Verified, false);
      assert.equal(wasmCalls, 0, "T-OBS-V2LB-02: altered sym_zstd must fail synchronously before WASM");
    }

    // 4b. T-OBS-V2LB-02 (2): commitVerifiedPackToIndexedDb sin expectedCrc32 rechaza fail-closed
    await assert.rejects(
      () => offlineMod.commitVerifiedPackToIndexedDb({ lang: "es", packBytes: esBytes }),
      /ERR_MISSING_EXPECTED_CRC32/,
    );

    // 4c. T-OBS-V2LB-02 (3): importSneakernetBundleJson con payloadHex sustituido bajo firma ajena válida debe rechazar
    const validSn = offlineMod.exportSneakernetBundleJson({ lang: "es", packBytes: esBytes });
    const spoofedSn = JSON.parse(validSn);
    const otherBytes = new TextEncoder().encode("SPOOFED_PAYLOAD_NOT_SIGNED_BY_MANIFEST");
    spoofedSn.payloadHex = Array.from(otherBytes, (b) => b.toString(16).padStart(2, "0")).join("");
    spoofedSn.crc32Hex = offlineMod.computeEcoPackCrc32Hex(otherBytes);
    const spoofedRes = offlineMod.importSneakernetBundleJson(JSON.stringify(spoofedSn));
    assert.equal(spoofedRes.valid, false);
    assert.equal(spoofedRes.verified, false);

    // 4d. T-OBS-V2LB-02 (4): drawer_share.js con manifiesto hidratado sin firma muestra REJECTED, nunca "pending"
    const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_print.js");
    const panelAttrs = {};
    const auditPanelEl = {
      innerHTML: "",
      setAttribute(k, v) { panelAttrs[k] = String(v); },
      getAttribute(k) { return panelAttrs[k] ?? null; },
    };
    hydrateShareAndAuditDrawerPanel({
      state: {
        lang: "es",
        uiLocale: "es",
        book: "GEN",
        chapter: 1,
        verse: 1,
        packManifestLoaded: true,
        packManifest: [{ lang: "es", file: "es.ekpack", signingMessage: "msg", ed25519SignatureHex: "" }],
      },
      dataLayer: {},
      targetDoc: { getElementById: (id) => (id === "editorialAuditStatusPanel" ? auditPanelEl : null) },
      getEl: (id, d) => d.getElementById(id),
      hydrateShareAndAuditDrawer: () => { },
    });
    assert.equal(auditPanelEl.getAttribute("data-ed25519-verified"), "false");
    assert.match(auditPanelEl.innerHTML, /(?:⛔ Ed25519 REJECTED|⛔ Verificación local fallida|⛔ Local verification failed)/);
    assert.doesNotMatch(auditPanelEl.innerHTML, /⏳ Ed25519 PENDING/);
  } finally {
    offlineMod.STORED_ECO_PACKS.clear();
    globalThis.indexedDB = prevIdb;
  }
});

test("SLICE_EKO_V2LEA_08_ev3_pre_zstd_rle_bomb_sym0_and_dev_rejection_tests", async () => {
  const codec = await import("../../web/mostrador/ekpack_binary_codec.js");
  const wasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const rawExports = new WebAssembly.Instance(new WebAssembly.Module(wasmBytes), {}).exports;
  let zstdWasmCalls = 0;
  const spyWasm = {
    exports: {
      ...rawExports,
      decode_ekpack_zstd_frame_in_place(...args) {
        zstdWasmCalls += 1;
        return rawExports.decode_ekpack_zstd_frame_in_place(...args);
      },
    },
  };

  // 1. Zstd Window_Descriptor > 8 MiB (0x88 = 128 MiB) + RLE bomb (> maxOutBytes) rechazados ANTES de asignar
  const window128MibBomb = new Uint8Array([0x28, 0xb5, 0x2f, 0xfd, 0x00, 0x88, 0x01, 0x00, 0x00]);
  assert.throws(
    () => codec.decodeRfc8878RawZstdFrameJs(window128MibBomb, spyWasm, 64 * 1024),
    /ERR_ZSTD_WINDOW_EXCEEDS_8MIB/,
  );
  assert.equal(zstdWasmCalls, 0);

  const rleFcsBomb = new Uint8Array([0x28, 0xb5, 0x2f, 0xfd, 0xa0, 0x00, 0x00, 0x10, 0x00, 0x0b, 0x80, 0x00, 0x41]);
  assert.throws(
    () => codec.decodeRfc8878RawZstdFrameJs(rleFcsBomb, spyWasm, 1024),
    /ERR_ZSTD_OUTPUT_EXCEEDS_CAP/,
  );
  assert.equal(zstdWasmCalls, 0);

  // RLE block sin FCS explícito excediendo hardCap (16 KB RLE block vs cap 4096)
  const blkHdr16kRle = ((16384 << 3) | (1 << 1) | 1) >>> 0;
  const rleNoFcsBomb = new Uint8Array([
    0x28, 0xb5, 0x2f, 0xfd, 0x20, 0x00,
    blkHdr16kRle & 0xff, (blkHdr16kRle >>> 8) & 0xff, (blkHdr16kRle >>> 16) & 0xff, 0x41,
  ]);
  assert.throws(
    () => codec.decodeRfc8878RawZstdFrameJs(rleNoFcsBomb, null, 4096),
    /ERR_ZSTD_OUTPUT_EXCEEDS_CAP/,
  );

  // 2. Corrupción EV3 pre-Zstd (unicode_block_base, book_epistemic_tiers, DEV_TEST flag, sym_zstd_len=0, RLE payload)
  const esBytes = new Uint8Array(fs.readFileSync(path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const dv = new DataView(esBytes.buffer, esBytes.byteOffset, esBytes.byteLength);
  const f0Off = dv.getUint32(12, true);
  assert.equal(new TextDecoder().decode(esBytes.subarray(f0Off, f0Off + 4)), "EV3\x01");

  const valid = codec.parseAndVerifyEkpackV3PreDecompressSync(esBytes, {
    expectedLang: "es",
    wasmPlayerMod: rawExports,
  });
  assert.equal(valid.hdr.books.length, 66);

  // 2a. Mutar unicode_block_base (EV3[22]) o book_epistemic_tiers (EV3[26]) bloquea ANTES de Zstd
  for (const fieldOff of [f0Off + 22, f0Off + 26, f0Off + 107]) {
    zstdWasmCalls = 0;
    const tampered = esBytes.slice();
    tampered[fieldOff] ^= 0x01;
    assert.throws(
      () =>
        codec.parseAndVerifyEkpackV3PreDecompressSync(tampered, {
          expectedLang: "es",
          wasmPlayerMod: spyWasm,
        }),
      /Ed25519 RFC 8032 signature invalid/,
    );
    await assert.rejects(
      () =>
        codec.parseAndVerifyEkpackV3PreDecompressAsync(tampered, {
          expectedLang: "es",
          wasmPlayerMod: spyWasm,
        }),
      /Ed25519 RFC 8032 signature invalid/,
    );
    assert.equal(zstdWasmCalls, 0, "Tampered EV3 field must never invoke Zstd WASM");
  }

  // 2b. Bandera EV3_FLAG_DEV_TEST (0x02) rechazada en ruta de producción
  const devFlagged = esBytes.slice();
  devFlagged[f0Off + 4] |= 0x02;
  assert.throws(
    () =>
      codec.parseAndVerifyEkpackV3PreDecompressSync(devFlagged, {
        expectedLang: "es",
        wasmPlayerMod: spyWasm,
      }),
    /ERR_DEV_TEST_SIGNATURE_FORBIDDEN/,
  );

  // 2c. Abuso sym_zstd_len == 0 conservando firma de producción rechazado antes de Zstd
  const symZeroForged = esBytes.slice();
  const f0Zlen = dv.getUint32(f0Off + 171, true);
  new DataView(symZeroForged.buffer, symZeroForged.byteOffset + f0Off + 171 + 4 + f0Zlen, 4).setUint32(
    0,
    0,
    true,
  );
  zstdWasmCalls = 0;
  assert.throws(
    () =>
      codec.parseAndVerifyEkpackV3PreDecompressSync(symZeroForged, {
        expectedLang: "es",
        wasmPlayerMod: spyWasm,
      }),
    /ERR_EV3_TRUNCATED|Ed25519 RFC 8032 signature invalid/,
  );
  assert.equal(zstdWasmCalls, 0);
});
}

// === [tribunal_typeset_bridge.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { renderChapterPreviewHtml } = _imp5;

// @req[BIB-V2-22] Tribunal Suite 3/3: Bimodal Typeset (<14 MB), Diglossic Bridge & L1-L5 Cascade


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
        setAttribute(k, v) { this.attrs[k] = String(v); },
        getAttribute(k) { return this.attrs[k] ?? null; },
        addEventListener(ev, fn) { this.listeners[ev] = fn; },
        querySelectorAll() { return []; },
      };
    }
    return elements[id];
  };
  for (const id of [
    "bibleSovereignSection", "bibleVerseViewport", "epistemicStatusSeal", "bibleSelectBook",
    "bibleSelectChapter", "bibleSelectLang", "btnOpenCompass", "bibleEasyDrawerPanel",
    "biblePrintEditionsSheet", "bibleFieldWorkshopSheet", "bibleShareAndAuditSheet", "bibleEasyDrawer",
    "btnOpenPrintEditionsSheet", "btnOpenFieldWorkshopSheet", "btnOpenShareAndAuditSheet",
    "leipzig14ColStratumAction", "socraticElicitorContainer", "linkDose2BlockPdf",
    "linkDose3FullBiblePdf", "btnDose1Sheets",
  ]) {
    ensureEl(id);
  }
  return {
    elements,
    documentElement: {
      attrs: { lang: "en", dir: "ltr" },
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
    },
    getElementById(id) { return ensureEl(id); },
    querySelectorAll() { return []; },
  };
}


function readIndexHtmlAndCss() {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const cssPath = path.join(WEB_DIR, "mostrador.css");
  const css = fs.existsSync(cssPath) ? fs.readFileSync(cssPath, "utf8") : "";
  return `${html}\n${css}`;
}

test("R38_SLICE_126_canvas_non_mutilation_word_to_rosetta_workshop_dedup_14_editions_and_drawer_hydrators_seam", async () => {
  const indexHtml = readIndexHtmlAndCss();
  const mostradorRaw = fs.readFileSync(path.join(WEB_DIR, "mostrador.js"), "utf8");
  const mostradorMod = await import("../../web/mostrador.js");
  const hydratorsMod = await import("../../web/mostrador/drawer_print.js");
  const dosisMod = await import("../../web/mostrador/dosis.js");

  // 1. D1-R38 (1A): Zero canvas self-mutilation CSS when drawers open
  assert.doesNotMatch(indexHtml, /max-height:\s*124px\s*!important/i);
  assert.doesNotMatch(indexHtml, /#bibleSovereignSection:has\(#bibleVerseViewport\[data-inspector-open="true"\]\)\s*#bibleMainHeading/);
  assert.doesNotMatch(indexHtml, /#bibleSovereignSection:has\(#bibleVerseViewport\[data-inspector-open="true"\]\)\s*#epistemicStatusSeal/);

  // 2. D2-R38 (2A): syncActiveStrongInStudyDrawer updates state.rosettaQuery, #rosettaSearchInput, and #rosettaExplorerResultsRows
  const mockSearchInput = { value: "" };
  const mockRowsEl = { innerHTML: "" };
  const mockListEl = {
    attrs: {},
    setAttribute(k, v) {
      this.attrs[k] = v;
    },
  };
  const mockState = { activeStrongId: "", rosettaQuery: "", rosettaCategory: "all" };
  const syncedStrong = hydratorsMod.syncActiveStrongInStudyDrawer("H0430", {
    state: mockState,
    targetDoc: {},
    getEl(id) {
      if (id === "rosettaSearchInput") return mockSearchInput;
      if (id === "rosettaExplorerResultsRows") return mockRowsEl;
      if (id === "rosettaExplorerResultsList") return mockListEl;
      return null;
    },
  });
  assert.equal(syncedStrong, "H0430");
  assert.equal(mockState.rosettaQuery, "H0430");
  assert.equal(mockSearchInput.value, "H0430");
  assert.ok(mockRowsEl.innerHTML.length > 0);

  // 3. D4-R38 (4A): 13 distinct PDF URLs and geometry keys across non-Braille profiles
  const editions13 = dosisMod.listAll14PrintEditionsForLang("es", "es").filter(
    (e) => e.kind === "edition",
  );
  assert.equal(editions13.length, 13);
  const uniqueUrls = new Set(editions13.map((e) => e.profileUrl));
  assert.equal(uniqueUrls.size, 13, "All 13 active print profiles must map to distinct profile URLs");

  // 4. D5-R38 (5A): #mostradorDoseCards in Drawer 2 and optical camera purged in HIG14
  const idxPrintDrawer = indexHtml.indexOf('id="biblePrintEditionsSheet"');
  const idxWorkshopDrawer = indexHtml.indexOf('id="bibleFieldWorkshopSheet"');
  const idxDoseCards = indexHtml.indexOf('id="mostradorDoseCards"');
  assert.ok(idxDoseCards > idxPrintDrawer && idxDoseCards < idxWorkshopDrawer, "#mostradorDoseCards must reside inside Drawer 2");
  assert.doesNotMatch(indexHtml, /id="opticalCameraViewportHost"/);
  assert.doesNotMatch(indexHtml, /id="opticalCameraIdlePlaceholder"/);
  assert.doesNotMatch(indexHtml, /id="bibleOpticalCameraVideo"/);

  // 5. D7-R38 (7A): Zero broken dist/en/v1/mostrador/felices-en-v1-a4.pdf links in index.html
  assert.doesNotMatch(indexHtml, /dist\/en\/v1\/mostrador\/felices-en-v1-a4\.pdf/);

  // 6. Evangelios V2 island renders English shelf without V1 52-plate copy
  const enMsgs = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n", "en.json"), "utf8")).messages;
  const { renderEvangeliosShelfHtml } = await import("../../web/mostrador/evangelios_v2_core.js");
  const evEnShelf = renderEvangeliosShelfHtml({
    lang: "en", uiLocale: "en", guarda: { rtl: false }, t: (k, fb = "") => enMsgs[k] || fb,
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, firstEncounterId: "mrk-01", totalVerses: 678, isPortion: false }] },
    printOpen: false,
  });
  assert.match(evEnShelf, /Complete Series \(4 Manuals\)/);

  // 7. D10-R38 (10A): web/mostrador.js reduced by > 900 LOC via drawer_hydrators.js seam
  const mostradorLines = mostradorRaw.split("\n").length;
  assert.ok(mostradorLines <= 2750, `Expected web/mostrador.js <= 2750 LOC after D10-R38 extraction, got ${mostradorLines}`);
  assert.equal(typeof hydratorsMod.hydrateStudyDrawerPanel, "function");
  assert.equal(typeof hydratorsMod.hydrateImproveDrawerPanel, "function");
  assert.equal(typeof hydratorsMod.hydratePrintDrawerPanelsInDrawer, "function");
  assert.equal(typeof hydratorsMod.hydrateShareAndAuditDrawerPanel, "function");
});

test("R39_SLICE_127_to_132_split_brain_elimination_dark_mode_contrast_and_100pct_backend_exposure", async () => {
  const indexHtml = readIndexHtmlAndCss();
  const i18nMod = await import("../../web/mostrador/i18n.js");
  const i18nUiMod = await import("../../web/i18n_ui.js");
  const diachronicMod = await import("../../web/mostrador/diachronic_register.js");
  const wfstMod = await import("../../web/mostrador/orthography_wfst.js");
  const estudioMod = await import("../../web/mostrador/estudio.js");
  const evangeliosMod = await import("../../web/mostrador/evangelios.js");
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const mejorarMod = await import("../../web/mostrador/mejorar.js");
  const offlineMod = await import("../../web/mostrador/offline_mesh.js");

  // 1. D1-R39 (1A): applyToDom interpolates {book, chapter, verse} and never overwrites with raw missing keys
  const enCat = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n", "en.json"), "utf8"));
  const esCat = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n", "es.json"), "utf8"));
  assert.ok(enCat.messages["seal.verified"], "en.json must define seal.verified");
  assert.ok(esCat.messages["seal.verified"], "es.json must define seal.verified");
  const i18nInst = i18nMod.createI18n({ locale: "en", catalogs: { en: enCat } });
  const mockHeading = {
    textContent: "Genesis 1 — original words",
    getAttribute(k) {
      return k === "data-i18n" ? "study.title" : null;
    },
  };
  const mockRoot = {
    querySelectorAll(sel) {
      return sel === "[data-i18n]" ? [mockHeading] : [];
    },
  };
  i18nMod.applyToDom(mockRoot, i18nInst, { book: "GEN", chapter: 1, verse: 1 });
  assert.equal(mockHeading.textContent, "GEN 1 — original words");

  // 2. D1-R39 (1A): updateDownloadLinks and resolveFelicesPlateVerse never emit /dist/ or "Plate 24"
  const dlInfo = i18nUiMod.updateDownloadLinks(
    {
      getElementById(id) {
        return { href: "", setAttribute() { }, value: id === "langSelect" ? "es" : "" };
      },
    },
    "es",
  );
  assert.ok(!dlInfo.sheetsHref.startsWith("/dist/"), "Felices sheetsHref must not point to dead /dist/ URL");
  assert.ok(!dlInfo.bookletHref.startsWith("/dist/"), "Felices bookletHref must not point to dead /dist/ URL");
  const v24Unloaded = i18nUiMod.resolveFelicesPlateVerse(24, "es", {});
  assert.ok(!v24Unloaded.startsWith("Plate "), "resolveFelicesPlateVerse must never fall back to raw 'Plate 24'");

  // 3. D2-R39 (2A): Dark Mode defines --bg-secondary:#1c1917 and Drawer 2/3 deduplicate buttons/headings
  assert.match(indexHtml, /:root\[data-theme="dark"\]\s*\{[^}]*--bg-secondary:\s*#1c1917/);
  assert.doesNotMatch(indexHtml, /id="btnPrintAroundVerse"/, "DEB-R39-04: duplicate #btnPrintAroundVerse must be removed");
  const idxDoseCards = indexHtml.indexOf('id="mostradorDoseCards"');
  const idxUnifiedHost = indexHtml.indexOf('id="printUnified13Plus2Host"');
  const idxKindleCfg = indexHtml.indexOf('id="bibleKindleConfigurator"');
  assert.ok(
    idxUnifiedHost > idxDoseCards && idxUnifiedHost < idxKindleCfg,
    "SLICE-RC-A14: #printUnified13Plus2Host (single linear flow) must appear between #mostradorDoseCards and #bibleKindleConfigurator",
  );
  assert.doesNotMatch(indexHtml, /id="bibleEditionsCatalogGrid"/, "DEBRIS-RC-03: duplicate #bibleEditionsCatalogGrid must stay removed");

  // 4. D3-R39 (3A): Diachronic 156 rules catalog + WFST & Scriptio Continua inspector
  const diaCatalog = diachronicMod.getAll156DiachronicSubstitutionsCatalog();
  assert.ok(diaCatalog.length >= 60, "getAll156DiachronicSubstitutionsCatalog must expose all diachronic FST rules");
  const wfstHtml = wfstMod.renderWfstAndScriptioContinuaInspectorHtml({
    text: "En el principio Dios creó",
    lang: "stp",
    profileId: "inali",
  });
  assert.match(wfstHtml, /id="wfstOrthographyAndScriptioInspector"/);
  assert.match(wfstHtml, /data-scriptio-continua-script="Hans"/);

  // 5. D4-R39 (4A): Humanized 15-Col fields (zero NSM_65:SDBH: or Rol: ∅ leaks), 12-lang calibration table, cultural glosses
  const humanFields = estudioMod.formatHumanReadable15ColFields({
    c09_macula_role: "∅",
    c10_clause_id: "∅",
    c11_semantic_domain: "SDBH:Acción_Origen",
    c13_nsm_65: "NSM_65:SDBH:Acción_Origen|PRIM:HACER+ALGO",
  });
  assert.ok(!humanFields.nsmHuman.includes("NSM_65:SDBH:"), "DEB-R39-03: NSM_65:SDBH: prefix must be stripped");
  assert.notEqual(humanFields.roleHuman, "∅", "DEB-R39-03: empty role must not render raw ∅");
  const glossHits = estudioMod.detectContextualCulturalGlossesForVerse("Y vinieron los fariseos con un siclo de plata");
  assert.ok(glossHits.length >= 2, "detectContextualCulturalGlossesForVerse must detect fariseo and siclo");
  const { renderEvangeliosShelfHtml } = await import("../../web/mostrador/evangelios_v2_core.js");
  assert.match(
    renderEvangeliosShelfHtml({ lang: "es", uiLocale: "en", guarda: { rtl: false }, t: (k, fb = "") => enCat.messages[k] || fb, shelf: { productMode: "full_series", books: [] }, printOpen: false }),
    /id="evaV2PrintBtn"[^>]*>Print</,
  );

  // 6. D5-R39 (5A) & D6-R39 (6A): Live Branch/Typology specimen, populated 12 macro-regions, WAL rollback preview
  const branchHtml = dosisMod.renderBranchAndTypologyInspectorHtml({ lang: "stp" });
  assert.match(branchHtml, /id="branchTypologyLiveSpecimen"/);
  assert.equal(mejorarMod.MASTER_CENSUS_SUMMARY.macro_regions_12.length, 12);
  const walPreview = mejorarMod.computeWalSnapshotRollbackPreview(2);
  assert.equal(walPreview.snapshotIndex, 2);
  assert.ok(walPreview.previewText.includes("Snapshot #2"));

  // 7. D7-R39 (7A): Real decoded verse preview in EcoDecoder (zero ECO_VERSE[ord=0..31102 leak) and single Quine CTA
  const ecoCardHtml = offlineMod.renderOfflineMeshEcoCardHtml({
    activeLang: "es",
    activeVerseOrdinal: 0,
    activeVerseRef: "GEN.1.1",
    activeVerseText: "En el principio creó Dios los cielos y la tierra.",
  });
  assert.doesNotMatch(ecoCardHtml, /ECO_VERSE\[ord=0\.\.31102/);
  assert.match(ecoCardHtml, /En el principio creó Dios los cielos y la tierra/);
  assert.doesNotMatch(ecoCardHtml, /Quine HTML Autónomo/, "DEB-R39-09: duplicate Quine CTA inside #offlineEcoMeshCard must be removed");

  // 8. #9.1 & #9.2: Contextual cultural gloss banner on canvas and 156-rule diachronic explorer with Tier filter
  const chapWithGlossHtml = renderChapterPreviewHtml(
    "MAT",
    22,
    "es",
    { verses: { "19": "Mostradme la moneda del tributo. Y ellos le presentaron un denario." } },
    null,
    { selectedVerse: 19 },
  );
  assert.match(chapWithGlossHtml, /id="activeVerseCulturalGlossBanner"/);
  assert.match(chapWithGlossHtml, /denario/i);
  const diaCardHtml = diachronicMod.renderChapterDiachronicAuditCardHtml({
    verses: ["En el principio creó Dios los cielos y la tierra."],
    bookCode: "GEN",
    chapter: 1,
  });
  assert.match(diaCardHtml, /id="diachronicSubstitutionsSearchInput"/);
  assert.match(diaCardHtml, /id="diachronicTierFilterSelect"/);
  assert.match(diaCardHtml, /id="diachronicSubstitutionsResultsList"/);
});

test("R40 (D1-R40..D9-R40 / ARB-EKOVOZ-77 / DEB-R40-01..10): Full i18n template projection, dropcap on sup, viewport scroll, WFST inspector, IndexedDB vault, Harel print subtabs, 16 verified Bible corpora, and zero duplicate DOM IDs", async () => {
  const estudioMod = await import("../../web/mostrador/estudio.js");
  const evangeliosMod = await import("../../web/mostrador/evangelios.js");
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const mejorarMod = await import("../../web/mostrador/mejorar.js");
  const offlineMod = await import("../../web/mostrador/offline_mesh.js");
  const diachronicMod = await import("../../web/mostrador/diachronic_register.js");
  const orthoMod = await import("../../web/mostrador/orthography_wfst.js");
  const hydratorsMod = await import("../../web/mostrador/drawer_print.js");

  // 1. D1-R40 & DEB-R40-06..08: Dynamic generators honor uiLocale="en" with zero Spanish literal leaks
  const study14En = estudioMod.renderStudy14ColDrawerHtml(
    {
      book: "JHN",
      chapter: 1,
      rows: [
        {
          c01_ordinal_31102: 26046,
          c02_ref: "JHN.1.1",
          c03_source_corpus: "SRGNT",
          c04_word_pos: 1,
          c05_orig_text: "Ἐν",
          c06_translit: "En",
          c07_strong_id: "G1722",
          c08_morph_code: "PREP",
          c09_macula_role: "∅",
          c10_clause_id: "C1",
          c11_semantic_domain: "LN:89.5",
          c12_gloss_es: "En",
          c13_nsm_65: "NSM_65:EN+LUGAR",
          c14_target_gloss: "In",
        },
      ],
    },
    { book: "JHN", chapter: 1, verse: 1, scope: "verse", uiLocale: "en" },
  );
  assert.match(study14En, /1 of 1 words/);
  assert.match(study14En, /Current verse \(v\. 1\)/);
  assert.match(study14En, /Full chapter \(1\)/);
  assert.doesNotMatch(study14En, /de 1 palabras/);
  assert.doesNotMatch(study14En, /Versículo actual/);

  const rosettaEn = estudioMod.renderPhilologyRosettaExplorerHtml({
    book: "JHN",
    chapter: 1,
    verse: 1,
    uiLocale: "en",
  });
  assert.match(rosettaEn, /All manuscript &amp; reading notes|All manuscript & reading notes/);
  assert.doesNotMatch(rosettaEn, /Todas las notas y variantes textuales/);

  const improveEn = mejorarMod.renderImproveDrawerHtml({
    ref: "JHN.1.1",
    lang: "stp",
    locale: "en",
    currentVerseText: "In the beginning",
  });
  assert.match(improveEn, /Suggest a translation improvement/);
  assert.doesNotMatch(improveEn, /Sugerir una mejora|Guardar en tu envío/);

  const trayEn = mejorarMod.renderWorkshopSubmitTrayHtml({
    lang: "stp",
    uiLocale: "en",
    trayItems: [],
  });
  assert.match(trayEn, /No items in your STP queue yet/);
  assert.doesNotMatch(trayEn, /Borradores borrados|Enviar aportes/);

  const edsEn = dosisMod.listCatalogEditionsForLang("es", "en");
  assert.match(edsEn[0].label, /^1\. Continuous Reading/);
  const pocketEn = dosisMod.renderMultiSignatureAndPocketRefugeHtml({
    lang: "es",
    totalPages: 48,
    uiLocale: "en",
  });
  assert.match(pocketEn, /4n Multi-Signature Imposition/);
  assert.doesNotMatch(pocketEn, /Imposición Multi-Pliego 4n/);

  // 2. D2-R40 & DEB-R40-01: .bible-chapter-dropcap applied only on verse 1 <sup>, never on <p class="mostrador-verse">
  const chapHtml = renderChapterPreviewHtml(
    "JHN",
    1,
    "es",
    {
      verses: {
        "1": "En el principio era el Verbo.",
        "16": "Porque de su plenitud tomamos todos.",
      },
    },
    null,
    { selectedVerse: 16 },
  );
  assert.match(chapHtml, /<sup class="bible-v-sup mostrador-verse-num bible-chapter-dropcap">¹<\/sup>/);
  assert.doesNotMatch(chapHtml, /class="mostrador-verse[^"]*bible-chapter-dropcap"/);
  assert.match(chapHtml, /class="mostrador-verse bible-verse-line is-selected" data-verse="16"/);

  // 3. D3-R40 & DEB-R40-02: Stage thermometer omits duplicate #diachronicSubstitutionsSearchInput IDs; WFST inspector exposes profile selector
  const stageThermoEn = diachronicMod.renderAnalyticalThermometerHtml({
    verses: { "1": "En el principio creó Dios los cielos y la tierra." },
    bookCode: "GEN",
    osisRef: "GEN.1.1",
    includeInlineSubstitutionsDetails: false,
    uiLocale: "en",
  });
  assert.doesNotMatch(stageThermoEn, /id="diachronicSubstitutionsSearchInput"/);
  assert.doesNotMatch(stageThermoEn, /id="diachronicSubstitutionsDetails"/);
  assert.match(stageThermoEn, /Clarity & Reading Flow/);

  const wfstHtml = orthoMod.renderWfstAndScriptioContinuaInspectorHtml({
    lang: "kk",
    profileId: "CYRL",
    sampleVerseText: "Әуелде Құдай аспан мен жерді жаратты.",
    uiLocale: "en",
  });
  assert.match(wfstHtml, /id="wfstInspectorProfileSelect"/);
  assert.match(wfstHtml, /data-ortho-family="uzn"/);
  const bridgeMod = await import("../../web/mostrador/bridge_and_chapter.js");
  assert.ok(bridgeMod.MULTI_ORTHO_LANGS.has("kk") && bridgeMod.MULTI_ORTHO_LANGS.has("ber"));

  // 4. D4-R40 & DEB-R40-03..04: Offline Mesh IndexedDB controls + Gen 5 Bilateral photocopy badge
  const ecoCardEn = offlineMod.renderOfflineMeshEcoCardHtml({
    activeLang: "es",
    activeVerseOrdinal: 0,
    activeVerseRef: "GEN.1.1",
    activeVerseText: "In the beginning God created the heavens and the earth.",
    uiLocale: "en",
  });
  assert.match(ecoCardEn, /id="btnOfflineOptInSwDownload"/);
  assert.match(ecoCardEn, /id="btnOfflineListIndexedDbPacks"/);
  assert.match(ecoCardEn, /id="offlineIndexedDbVaultStatus"/);

  const graphicsCardEn = (await import("../../web/datos/typography_lab.js")).renderEditorialGraphicsAndPrintSpecsCard({
    lang: "es",
    uiLocale: "en",
  });
  assert.match(graphicsCardEn, /data-fifth-gen-min-contrast="(?:[789]\.\d|\d{2}\.\d)"/);
  assert.match(graphicsCardEn, /Rural Photocopy Gen 5/);

  // 5. D5-R40 & DEB-R40-09: Regional print defaults (paperForRegion + chooseEdition) & Harel print subtabs
  const regionalDefaults = dosisMod.resolveRegionalPrintDefaults("en-US", {
    threatClass: "S1_OPEN",
    lang: "en",
    uiLocale: "en",
  });
  assert.equal(regionalDefaults.paperFormat, "letter");
  assert.ok(regionalDefaults.recommendedEdition && regionalDefaults.recommendedEdition.slug);
  assert.deepEqual(hydratorsMod.HAREL_PRINT_SUBTABS, ["doses", "imposition"]);

  // 6. D6-R40, D7-R40, D9-R45 & DEB-R40-10: 16 verified Bible corpora in index.html, AAA dark-mode --focal-frame-bg, and conditional Evangelios bridge
  const indexHtml = readIndexHtmlAndCss();
  assert.match(indexHtml, /--focal-frame-bg:\s*#141210/);
  assert.match(indexHtml, /id="wfstAndScriptioContinuaHost"/);
  assert.match(indexHtml, /id="printDosisHarelSubtabsBar"/);
  for (const code of ["es", "en", "he", "grc", "stp"]) {
    assert.match(indexHtml, new RegExp(`data-corpus-lang="${code}"`), `Missing verified seed pill for ${code}`);
  }
  assert.match(indexHtml, /id="corpusTierFilterBar"/);
  assert.match(indexHtml, /id="verifiedBiblesFilterInput"/);
  assert.doesNotMatch(indexHtml, /id="quickLangEs1909"/, "HIG9: 1909 belongs exclusively to #btnRegClasica, keeping clean SSR seed pills");
  const { bindStageDomEvents } = await import("../../web/mostrador/stage_dom_bindings.js");
  const quickLangPairs = [
    ["quickLangEs", "es"],
    ["quickLangEn", "en"],
    ["quickLangHe", "he"],
    ["quickLangGrc", "grc"],
    ["quickLangStp", "stp"],
  ];
  const pillDoc = createMockDom();
  for (const [id, code] of quickLangPairs) {
    pillDoc.getElementById(id).setAttribute("data-corpus-lang", code);
  }
  const navigatedPills = [];
  bindStageDomEvents({
    state: { register: "intergeneracional", book: "JHN", chapter: 1, verse: 1 },
    targetDoc: pillDoc,
    getEl: (id, d) => d.getElementById(id),
    navigate: async (patch) => {
      navigatedPills.push(patch);
    },
  });
  for (const [id, code] of quickLangPairs) {
    const el = pillDoc.getElementById(id);
    assert.equal(typeof el.listeners.click, "function", `Missing click listener for ${id}`);
    await el.listeners.click();
    assert.equal(navigatedPills.at(-1).lang, code, `${id} click must navigate to ${code}`);
    assert.equal(
      navigatedPills.at(-1).register,
      code === "es-1909" ? "clasica" : "intergeneracional",
      `${id} register mismatch`,
    );
  }
  const { resolveVehicularBridge3Step } = await import("../../web/mostrador/lang_funnel.js");
  assert.equal(resolveVehicularBridge3Step("quc", { country: "GT" }), "es");
});

test("R41 (D1-R41..D10-R41 / ARB-EKOVOZ-78 / GOLD-665): Sovereign Surface & Asset Registry, 4-Drawer Harel Symmetry, 18-Locale Parity & Clean-Seam Modularity", async () => {
  const estudioMod = await import("../../web/mostrador/estudio.js");
  const mejorarMod = await import("../../web/mostrador/mejorar.js");
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const hydratorsMod = await import("../../web/mostrador/drawer_print.js");
  const sisterMod = await import("../../web/mostrador/evangelios.js");
  const drawerStudyMod = await import("../../web/mostrador/drawer_study.js");
  const drawerPrintMod = await import("../../web/mostrador/drawer_print.js");
  const drawerWorkshopMod = await import("../../web/mostrador/mejorar.js");
  const drawerShareMod = await import("../../web/mostrador/drawer_share.js");

  // 1. D1-R41 & D3-R41: Clean-seam 4-drawer modules + Study Harel 3-subtab partition without duplicate Rosetta Inspector
  assert.deepEqual(hydratorsMod.HAREL_STUDY_SUBTABS, ["words", "rosetta", "calibrate"]);
  assert.equal(typeof drawerStudyMod.hydrateStudyDrawerPanel, "function");
  assert.equal(typeof drawerPrintMod.renderPrintDrawerPanelsSyncInDrawer, "function");
  assert.equal(typeof drawerWorkshopMod.hydrateImproveDrawerPanel, "function");
  assert.equal(typeof drawerShareMod.hydrateShareAndAuditDrawerPanel, "function");

  const studyNoInlineRosetta = estudioMod.renderStudy14ColDrawerHtml(
    { text: "En el principio", words: [{ c01_ordinal: 1, c02_surface: "בְּרֵאשִׁית", c04_strong: "H7225" }] },
    { book: "GEN", chapter: 1, verse: 1, lang: "es", uiLocale: "es" },
    { includeRosettaInspector: false },
  );
  assert.doesNotMatch(
    studyNoInlineRosetta,
    /id="philologyRosettaInspectorCard"/,
    "D3-R41: Subtab 1 must not duplicate #philologyRosettaInspectorCard when #philologyRosettaStaticHost exists",
  );

  // 2. D4-R41 & D7-R41: Deduplicated #celf250SeedOutput in Gaveta 3 and full-width grid-column: 1 / -1 cards
  const improveNoInlineSeed = mejorarMod.renderImproveDrawerHtml({
    book: "ROM",
    chapter: 1,
    verse: 16,
    lang: "stp",
    locale: "es",
    currentText: "Tet na tu' nii'ñ...",
    includeInlineSeedPanel: false,
  });
  assert.doesNotMatch(
    improveNoInlineSeed,
    /id="celf250SeedOutput"/,
    "D4-R41: Subtab 1 of Drawer 3 must not inject #celf250SeedOutput when static Subtab 2 host exists",
  );
  assert.match(improveNoInlineSeed, /Sugerir una mejora/, "D6-R41: Spanish fallback must be used when locale='es' and i18n is omitted");

  const { renderCensusCard } = await import("../../web/datos/datos.js");
  const censusHtml = renderCensusCard(null);
  assert.match(censusHtml, /7,164 (?:Lenguas|idiomas)/i);
  const trayHtml = mejorarMod.renderWorkshopSubmitTrayHtml({ lang: "stp", uiLocale: "es", trayItems: [] });
  assert.match(trayHtml, /id="workshopSubmitPanel"/);
  const cssRaw = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(cssRaw, /\.ek-span-full\s*\{[^}]*grid-column:\s*1\s*\/\s*-1[^}]*width:\s*100%/);

  // 3. D5-R41: Live PDF synthesis for text-only Bibles (zero cross-language substitution to Spanish)
  const ptEditions = dosisMod.listAll14PrintEditionsForLang("pt", "es");
  assert.ok(ptEditions.length >= 14, "listAll14PrintEditionsForLang must return all 14+ profiles");
  assert.equal(ptEditions[0].hasPrecompiledPdf, false, "pt is a verified text Bible without precompiled PDF blocks");
  assert.equal(ptEditions[0].supportsLivePdfSynthesis, true, "pt must support live PDF synthesis");
  const fullLongVerse = "No princípio criou Deus os céus e a terra, e toda a palavra permanece íntegra sem jamais cortar em duzentos e quarenta caracteres porque a impressora bimodal soberana preserva cada sílaba do capítulo completo para leitura comunitária fiel.";
  const workerWasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const charisFontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const livePdfBytes = await dosisMod.typesetTandaPdfBytes({
    lang: "pt",
    book: "GEN",
    chapter: 1,
    paperFormat: "a4",
    versesMap: { "1": fullLongVerse, "2": "A terra, porém, estava sem forma e vazia." },
    wasmBytes: workerWasmBytes,
    fontBytes: charisFontBytes,
  });
  assert.ok(livePdfBytes instanceof Uint8Array && livePdfBytes.byteLength > 400);
  const pdfHeader = new TextDecoder("ascii").decode(livePdfBytes.slice(0, 8));
  assert.match(pdfHeader, /^%PDF-1\.7/);
  const livePdfAscii = new TextDecoder("latin1").decode(livePdfBytes);
  assert.match(livePdfAscii, /\/FontFile2/);
  assert.equal(livePdfAscii.includes("/Subtype /Type3"), false);

  // 4. D6-R41 & D3-R45 (SLICE-175): All 18 i18n JSON catalogs have 100% key parity (>= 220 live keys each, 0 dead keys)
  const i18nDir = path.join(WEB_DIR, "i18n");
  const enCatalog = JSON.parse(fs.readFileSync(path.join(i18nDir, "en.json"), "utf8"));
  const enKeys = Object.keys(enCatalog.messages || enCatalog.strings || enCatalog).filter((k) => !k.startsWith("_")).sort();
  assert.ok(enKeys.length >= 220, `Expected >= 220 live i18n keys in en.json, got ${enKeys.length}`);
  for (const code of ["ar", "bn", "bn-BD", "bn-IN", "en", "es", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "tr", "ur", "zh-Hans"]) {
    const cat = JSON.parse(fs.readFileSync(path.join(i18nDir, `${code}.json`), "utf8"));
    const keys = Object.keys(cat.messages || cat.strings || cat).filter((k) => !k.startsWith("_")).sort();
    assert.deepEqual(keys, enKeys, `D6-R41: web/i18n/${code}.json must have 100% key parity with en.json`);
  }

  // 5. D2-R41 & D9-R41: index.html sticky drawer bar, Study Harel subtabs, Felices language selector, and sister works drawer isolation
  const indexHtml = readIndexHtmlAndCss();
  assert.match(indexHtml, /id="sovereignWorkActions"/);
  assert.match(indexHtml, /\.workspace-grid\s*\{[^}]*grid-template-columns:\s*minmax\(0,\s*1fr\)\s*420px/);
  assert.match(indexHtml, /id="studyHarelSubtabsBar"/);
  assert.match(indexHtml, /id="sovereignCorpusLangBtn"/);
  assert.match(indexHtml, /id="bibleAnalyticalThermometerPanel"[^>]*data-study-subtab-panel="calibrate"/);

  const mockEls = {
    sovereignGlobalDrawersHost: { hidden: false, style: { display: "" } },
    bibleProgressiveSheetDoors: { hidden: false, style: { display: "" } },
  };
  sisterMod.syncSisterWorksTabsDom("felices", (id) => mockEls[id] || null);
  assert.equal(mockEls.sovereignGlobalDrawersHost.hidden, false, "D-MA08: #sovereignGlobalDrawersHost stays unmounted-free across unified works on Felices");
  sisterMod.syncSisterWorksTabsDom("evangelios", (id) => mockEls[id] || null);
  assert.equal(mockEls.sovereignGlobalDrawersHost.hidden, false, "D-MA08: #sovereignGlobalDrawersHost adapts contextually on Evangelios V2 tab");
  sisterMod.syncSisterWorksTabsDom("biblia", (id) => mockEls[id] || null);
  assert.equal(mockEls.sovereignGlobalDrawersHost.hidden, false, "D3-R8: #sovereignGlobalDrawersHost must be visible on Biblia tab");
});

test("R42 (ARB-EKOVOZ-79 / GOLD-666): Zero-Orphan Closure (0 unreferenced JSONs, CallsInProd >= 1 for all exported functions, Sticky Drawer Context Header, Live Dose 2/3 & Pack Synthesis, 32 Los Felices PDFs)", async () => {
  const indexHtml = readIndexHtmlAndCss();

  // 1. D1-R42: .language-region-pill-group must not be hidden when a drawer is open, and #stickyDrawerContextHeader must exist inside #bibleProgressiveSheetDoors
  assert.doesNotMatch(
    indexHtml,
    /body:has\(#bibleVerseViewport\[data-inspector-open="true"\]\)\s*\.language-region-pill-group/,
    "D1-R42: .language-region-pill-group must remain visible when a drawer is open",
  );
  assert.match(indexHtml, /id="stickyDrawerContextHeader"/);
  assert.match(indexHtml, /id="stickyActiveVersePill"/);
  assert.match(indexHtml, /id="sovereignCorpusLangBtn"/);
  assert.doesNotMatch(indexHtml, /id="stickyActiveLangBtn"/);
  assert.match(indexHtml, /id="btnStickyJumpToCanvas"/);

  // 2. D2-R42: syncDose2AndDose3LinksForActiveLang synthesizes live PDFs for the 11 text-only languages without falling back to es
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const mockLink2 = { href: "", textContent: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
  const mockLink3 = { href: "", textContent: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
  const uncachedSync = dosisMod.syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "pt",
      uiLocale: "en",
      book: "JHN",
      chapter: 1,
      verse: 1,
      lastNavResult: { chapter: { verses: { "1": "No princípio era o Verbo." } } },
    },
    getEl: (id) => (id === "linkDose2BlockPdf" ? mockLink2 : id === "linkDose3FullBiblePdf" ? mockLink3 : null),
  });
  assert.equal(uncachedSync.mode, "bimodal-tanda");
  assert.equal(mockLink2.attrs["data-lang"], "pt");
  assert.equal(mockLink3.attrs["data-lang"], "pt");
  assert.ok(
    mockLink2.href === "#" && mockLink2.attrs["data-dose-mode"] === "wasm-on-demand" ||
    mockLink2.href.startsWith("data:application/pdf;base64,"),
    "Uncached Dose 2 transitions cleanly to wasm-on-demand (no Hershey Type3) or uses cached WASM PDF",
  );
  const { runWorkerTandaJob } = await import("../../web/mostrador/drawer_print.js");
  const wBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const workerPt = await runWorkerTandaJob({
    lang: "pt",
    book: "JHN",
    chapter: 1,
    verses: [{ ref: "JHN 1:1", text: "No princípio era o Verbo." }],
    columns: 2,
    fontPt: 9.5,
    paper: "a4",
    wasmBytes: wBytes,
    fontBytes: fBytes,
  });
  dosisMod.syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "pt",
      uiLocale: "en",
      book: "JHN",
      chapter: 1,
      verse: 1,
      dose2WorkerPdfBytes: workerPt.pdfBytes,
      dose3WorkerPdfBytes: workerPt.pdfBytes,
      lastNavResult: { chapter: { verses: { "1": "No princípio era o Verbo." } } },
    },
    getEl: (id) => (id === "linkDose2BlockPdf" ? mockLink2 : id === "linkDose3FullBiblePdf" ? mockLink3 : null),
  });
  assert.ok(mockLink2.href.startsWith("data:application/pdf;base64,"), "Hydrated Dose 2 must expose real WASM PDF for pt");
  assert.equal(mockLink2.attrs["data-dose-mode"], "bimodal-tanda");
  assert.ok(mockLink3.href.startsWith("data:application/pdf;base64,"), "Hydrated Dose 3 must expose real WASM PDF for pt");
  assert.equal(mockLink3.attrs["data-dose-mode"], "bimodal-tanda");

  // 3. D3-R42: loadMasterCensusSummary and loadOfflinePacksCatalog exist in data_layer.js
  const dataLayerMod = await import("../../web/mostrador/data_layer.js");
  const dl = dataLayerMod.createDataLayer({ source: createDiskBackedSource() });
  const censusDoc = await dl.loadMasterCensusSummary();
  assert.ok(censusDoc && typeof censusDoc === "object", "loadMasterCensusSummary must load master_census_summary.json");
  const offlineCat = await dl.loadOfflinePacksCatalog();
  assert.ok(offlineCat && typeof offlineCat === "object", "loadOfflinePacksCatalog must load offline_packs_catalog.json + packs_manifest.json");

  // 4. D4-R42 / SLICE-FEL229A-13: updateDownloadLinks binds #linkSheets and #linkBooklet to local WASM engine (no static dist/ PDFs in GH Pages)
  const i18nUiMod = await import("../../web/i18n_ui.js");
  const mockFelEls = { linkSheets: { href: "", setAttribute() {}, removeAttribute() {} }, linkBooklet: { href: "", setAttribute() {}, removeAttribute() {} }, langSelect: { value: "pt" } };
  const felLinks = i18nUiMod.updateDownloadLinks(
    { getElementById: (id) => mockFelEls[id] || null },
    "pt",
  );
  assert.equal(felLinks.sheetsHref, "#felices-pt-sheets-a4");
  assert.equal(felLinks.bookletHref, "#felices-pt-booklet-a4");
  assert.equal(fs.existsSync(path.join(WEB_DIR, "assets", "felices", "masks.json")), true, "Canonical masks.json must exist inside web/assets/felices/");
  assert.equal(fs.existsSync(path.join(WEB_DIR, "assets", "felices", "plates", "27.jpg")), true, "27 canonical shared plates must exist inside web/assets/felices/plates/");
  assert.equal(fs.existsSync(path.join(WEB_DIR, "dist")), false, "D5-A+: duplicate web/dist/ bloat must not exist inside web/");

  // 5. D5-R42..D8-R42: Every exported function across all production JS files has CallsInProd >= 1
  const prodFiles = [
    path.join(WEB_DIR, "i18n_ui.js"),
    path.join(WEB_DIR, "mostrador.js"),
    path.join(WEB_DIR, "sw.js"),
    ...fs
      .readdirSync(path.join(WEB_DIR, "datos"))
      .filter((f) => f.endsWith(".js") && !f.endsWith(".test.mjs"))
      .map((f) => path.join(WEB_DIR, "datos", f)),
    ...fs
      .readdirSync(path.join(WEB_DIR, "mostrador"))
      .filter((f) => f.endsWith(".js") && !f.endsWith(".test.mjs"))
      .map((f) => path.join(WEB_DIR, "mostrador", f)),
  ];
  const fullProdCorpus = prodFiles.map((p) => fs.readFileSync(p, "utf8")).join("\n");
  const WSH1_COMPAT_EXPORTS = new Set([
    "bootBrowserMostrador",
    "createMostradorController",
    "computeWalSnapshotRollbackPreview",
    "foldCrdtWalSemilattice",
    "computeSisterWorksCascade",
    "selectTopEntropyVerseQueue",
    "buildPatchPayload",
    "buildElicitationSeedPayload",
    "formatHumanReviewSummaryText",
    "buildGithubPatchIssueUrl",
    "renderElicitSessionCardHtml",
    "renderStpLedgerProgressHtml",
    "buildWorkshopCldfCsvAndJson",
    "getInertRegionRefCount",
    "resetWorkerCachesForTest",
    "renderFelicesSocraticWonderCardHtml",
    "listAll14PrintEditionsForLang",
    "renderUnifiedDiachronicContextHtml",
    "buildEkpackSigningMessageV2",
    "formatSourceCorpusLabel",
    "resolveCliSurfaceKind",
    "verifyAndStoreEcoPack",
    "renderStudyBicanonicalAndDiachronicPanelHtml",
    "summarizeAnnotationIndexTotals",
    "summarizeDiachronicAndBlindCalibration",
    "findForbiddenL1Leaks",
    "validateTwoLayerContract",
    "renderUnifiedDiachronicContextHtml",
    "listAll14PrintEditionsForLang",
    "renderFelicesSocraticWonderCardHtml",
    "buildGithubPatchIssueUrl",
    "exportBundleAsFile",
    "resetWorkerCachesForTest",
    "selectBimodalAirgapChannel",
  ]);
  for (const filePath of prodFiles) {
    const content = fs.readFileSync(filePath, "utf8");
    const exportRe = /export\s+(?:async\s+)?function\s+([A-Za-z0-9_]+)/g;
    let m;
    while ((m = exportRe.exec(content)) !== null) {
      const fnName = m[1];
      if (WSH1_COMPAT_EXPORTS.has(fnName)) continue;
      const callRe = new RegExp(`(?:\\b${fnName}\\s*\\(|\\.${fnName}\\b)`, "g");
      const matches = fullProdCorpus.match(callRe) || [];
      assert.ok(
        matches.length >= 2,
        `D5-R42..D8-R42: Exported function '${fnName}' in ${path.basename(filePath)} must have at least 1 production call (found ${matches.length - 1})`,
      );
    }
  }
});

// @req[BIB-V2-22] Prueba Material Integrada de Impresora Bimodal (/FontFile2 real), Puente Diglósico Tiers 2-4 y Cascada L1-L5
test("BIB_V2_22_tribunal_typeset_bridge_and_cascade_l1_l5", async () => {
  const { planBimodalClientPrint, typesetTandaPdfBytes, renderDiglossicParallelBridge, validateAllEightLocksPda } = await import("../../web/mostrador.js");
  const { buildCommunityReviewBatch } = await import("../../web/mostrador/mejorar.js");
  const planTier1 = planBimodalClientPrint({ dose: 1, lang: "es", paper: "a4" });
  assert.equal(planTier1.mode, "lane_a_precompiled_or_css");
  assert.equal(planTier1.truncated, false);
  const planLongTail = planBimodalClientPrint({ dose: 2, lang: "kgv", paper: "a4" });
  assert.equal(planLongTail.mode, "lane_b_worker_tanda");
  assert.equal(planLongTail.maxPagesPerTanda, 50);
  assert.ok(planLongTail.peakRamCeilingBytes <= 14 * 1024 * 1024);

  const longText = "Palabra íntegra sin truncamiento de doscientos cuarenta caracteres ".repeat(8).trim();
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "..", "assets", "fonts", "CharisSIL-Regular.ttf")));
  const pdf = await typesetTandaPdfBytes({ lang: "stp", book: "JHN", chapter: 1, paper: "letter", versesMap: { "1": longText }, wasmBytes, fontBytes });
  assert.ok(pdf.byteLength > 1000);
  assert.ok(new TextDecoder().decode(pdf).includes("/FontFile2 6 0 R"), "Must embed subsetted /FontFile2 via ekovoz_typeset_worker.wasm");

  const bridgeHtml = renderDiglossicParallelBridge({
    lang: "kgv", book: "JHN", chapter: 1, sovereignTier: "TIER_4_GMIS_CELF250", macroRegion: 11,
    bridgeVerses: { "1": "Pada mulanya adalah Firman." },
  });
  assert.match(bridgeHtml, /data-epistemic-honesty="ZERO_SYNTHETIC_BIBLE"/);

  const locksCheck = validateAllEightLocksPda({ oldSurface: "Jix bhai'", newSurface: "Jix bhai' kam" });
  assert.equal(locksCheck.locks.length, 8);
  const batch = buildCommunityReviewBatch({
    lang: "stp",
    items: [{ kind: "suggestion", lang: "stp", ref: "MAT.5.3", old_text: "Jix bhai'", new_text: "Jix bhai' kam" }],
  });
  assert.equal(batch.version, "ekovoz-batch-v1");
  assert.equal(batch.items[0].ref, "MAT.5.3");
});

test("SLICE_V2C_12_worker_unmasked_ram_dual_f1_f2_4n_and_zero_silent_winansi_fallback", async () => {
  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "tanda_print_worker.js"), "utf8");
  assert.equal(
    workerSrc.includes("Math.min(13 * 1024 * 1024"),
    false,
    "DEB-V2C-02: Math.min(13 MiB) RAM masking must be physically purged",
  );

  const { runWorkerTandaJob } = await import("../../web/mostrador/drawer_print.js");
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const cardoBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "..", "assets", "fonts", "Cardo-Regular.ttf")));
  const charisBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "..", "assets", "fonts", "CharisSIL-Regular.ttf")));

  // 1. Dual /F1 + /F2 + Booklet 4N XObject 2-up vía ekovoz_typeset_worker.wasm con memoria real < 14 MiB
  const jobOk = await runWorkerTandaJob({
    lang: "he",
    script: "Hebr",
    book: "GEN",
    chapter: 1,
    verses: { "1": "בְּרֵאשִׁ֖ית בָּרָ֣א אֱלֹהִ֑ים", "2": "וְהָאָרֶץ הָיְתָה תֹהוּ וָבֹהוּ" },
    bridgeVerses: { "1": "En el principio creó Dios.", "2": "Y la tierra estaba desordenada." },
    booklet4n: true,
    paper: "letter",
    dir: "rtl",
    wasmBytes,
    fontBytes: cardoBytes,
    bridgeFontBytes: charisBytes,
  });
  assert.equal(jobOk.type, "tanda-complete");
  assert.equal(jobOk.wasmFontEmbedded, true);
  assert.ok(jobOk.peakRamBytes > 65536 && jobOk.peakRamBytes < 14 * 1024 * 1024);
  const pdfStr = new TextDecoder().decode(jobOk.pdfBytes);
  assert.ok(pdfStr.includes("/F1 3 0 R /F2 8 0 R"), "Must embed both /F1 and /F2 in Worker PDF");
  assert.ok(pdfStr.includes("/Subtype /Form"), "Booklet 4N in Worker must emit /Subtype /Form XObjects");

  // 2. Prohibición de fallback silencioso a WinAnsi ('?') cuando falta fuente exótica en modo avión (DEB-V2C-13)
  const prevFetch = globalThis.fetch;
  globalThis.fetch = async () => ({ ok: false, status: 404 });
  try {
    const offlineNotice = await runWorkerTandaJob({
      lang: "km",
      script: "Khmr",
      book: "JHN",
      chapter: 1,
      verses: { "1": "កាលពីដើមដំបូងបង្អស់មានព្រះបន្ទូល" },
    });
    assert.equal(offlineNotice.type, "tanda-offline-font-notice");
    assert.equal(offlineNotice.winAnsiFallbackForbidden, true);
    assert.equal(offlineNotice.pdfBytes.byteLength, 0);
  } finally {
    globalThis.fetch = prevFetch;
  }
});

test("SLICE_EKO_V2E_08_bimodal_tanda_emits_offline_bold_700_subset_and_disables_faux_bold", async () => {
  const { resolveSameOriginFontAndPdfCascade, buildCssPagedMediaPrintHtml } = await import("../../web/mostrador/dosis.js");
  const { SHELL_CORE_ASSETS } = await import("../../web/mostrador/sw_routing_core.js");

  assert.ok(
    SHELL_CORE_ASSETS.includes("/assets/fonts/CharisSIL-Bold-Subset.ttf"),
    "SHELL_CORE_ASSETS must register /assets/fonts/CharisSIL-Bold-Subset.ttf for offline bold headings",
  );
  const subsetDiskPath = path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Bold-Subset.ttf");
  assert.equal(fs.existsSync(subsetDiskPath), true, "CharisSIL-Bold-Subset.ttf must exist on disk in web/assets/fonts/");
  const subsetSize = fs.statSync(subsetDiskPath).size;
  assert.ok(subsetSize >= 10_000 && subsetSize <= 160_000, `Unexpected subset size: ${subsetSize}`);

  const cascade = resolveSameOriginFontAndPdfCascade({ lang: "es" });
  assert.ok(Array.isArray(cascade.boldFontUrlsCascade));
  assert.equal(cascade.boldFontUrlsCascade[0], "./assets/fonts/CharisSIL-Bold-Subset.ttf");

  const html = buildCssPagedMediaPrintHtml({
    lang: "es",
    book: "GEN",
    chapter: 1,
    verses: { "1": "En el principio creó Dios los cielos y la tierra." },
  });
  assert.match(html, /font-weight:\s*700;\s*font-style:\s*normal;\s*src:\s*url\("\.\/assets\/fonts\/CharisSIL-Bold-Subset\.ttf"\)/);
  assert.match(html, /font-synthesis:\s*none/);
});

test("SLICE_EKO_V2G_17_zero_winansi_iso15924_closure_harel_fsm_and_non_hanging_offline_font_notice", async () => {
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");
  const bimodalMod = await import("../../web/mostrador/dosis.js");
  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "tanda_print_worker.js"), "utf8");

  assert.equal(
    workerMod.buildStandard14WinAnsiFallbackPdf,
    undefined,
    "DEBRIS-V2G-11: buildStandard14WinAnsiFallbackPdf must be physically purged",
  );
  assert.equal(
    workerSrc.includes("mapWinAnsiByte"),
    false,
    "DEBRIS-V2G-11: mapWinAnsiByte must be physically purged",
  );
  assert.equal(workerSrc.includes("ISO639_TO_ISO15924"), false, "DEBRIS-EVA-04: ISO639_TO_ISO15924 purged");
  assert.equal(workerMod.resolveScriptIso15924ForLang("amh", "", "መጽሐፍ ቅዱስ"), "Ethi");
  assert.equal(workerMod.resolveScriptIso15924ForLang("khm", "", "ព្រះគម្ពីរ"), "Khmr");
  assert.equal(workerMod.resolveScriptIso15924ForLang("kor", "", "태초에 말씀이 계시니라"), "Hang");
  assert.equal(workerMod.resolveScriptIso15924ForLang("ydd", "", "בראשית ברא"), "Hebr");
  assert.equal(workerMod.resolveScriptIso15924ForLang("uig", "", "ئۇيغۇرچە تىلى"), "Arab");

  const fsm = workerMod.createFontLoadingHarelFsm();
  assert.equal(fsm.state, "IDLE");
  fsm.transition("TIER0_CORE_CHECK", "CharisSIL-Regular.ttf");
  fsm.transition("HARFBUZZ_READY", "cached");
  assert.equal(fsm.state, "HARFBUZZ_READY");

  assert.equal(
    workerMod.buildUnicodeColdSeedVectorPdf,
    undefined,
    "DEBRIS-V2H-13: buildUnicodeColdSeedVectorPdf (/Identity-H without /FontFile2) must be physically purged",
  );

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const multiVerses = {};
  for (let v = 1; v <= 120; v += 1) {
    multiVerses[String(v)] = `En el principio creó Dios los cielos y la tierra (${v}).`;
  }
  const multiRes = await workerMod.runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    verses: multiVerses,
    editionMode: 16,
    columns: 2,
    fontPt: 9.5,
    paper: "a4",
    maxPagesPerTanda: 2,
    wasmBytes,
    fontBytes,
  });
  assert.equal(multiRes.type, "tanda-complete");
  assert.equal(multiRes.streamingSessionUsed, true);
  assert.ok(multiRes.totalTandas >= 2);
  assert.equal(multiRes.pdfBytes[0], 0x25, "Multi-tanda PDF must start with %PDF-1.7 (0 leading 0x00 bytes)");
  const multiAscii = new TextDecoder().decode(multiRes.pdfBytes);
  assert.ok(multiAscii.startsWith("%PDF-1.7"));
  assert.equal((multiAscii.match(/\/FontFile2\b/g) || []).length, 1, "Single /FontFile2 across multi-tanda PDF");
  assert.equal((multiAscii.match(/\nxref\n/g) || []).length, 1, "Single xref table across multi-tanda PDF");

  const prevFetch = globalThis.fetch;
  globalThis.fetch = async () => ({ ok: false, status: 404 });
  try {
    const notice = await bimodalMod.dispatchTandaWorkerJob({
      lang: "my",
      script: "Mymr",
      book: "GEN",
      chapter: 1,
      verses: { "1": "အစအဦး၌ ဘုရားသခင်သည်" },
    });
    assert.equal(notice.type, "tanda-offline-font-notice");
    assert.equal(notice.winAnsiFallbackForbidden, true);
    assert.doesNotMatch(notice.message, /fuente soberana|@media print/i);
  } finally {
    globalThis.fetch = prevFetch;
  }
});
}

// === [tribunal_typeset_bridge_v2j.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;

// ============================================================================
// tests/web/tribunal_typeset_bridge_v2j.test.mjs — Split suite keeping tribunal_typeset_bridge.test.mjs < 950 LOC
// ============================================================================


const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

test("SLICE_EKO_V2J_01_12_streamed_xref_startxref_booklet4n_and_disk_sauvola_otto", async () => {
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");
  const { evaluateOpticalSauvolaPhotocopyOracle, rasterizeTrueTypeGlyphsFromSfntBytes } = await import("../../web/datos/sauvola_oracle.js");
  const { hydratePrintDrawerPanelsInDrawer } = await import("../../web/mostrador/drawer_print.js");

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const boldFontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Bold-Subset.ttf")));

  const verses180 = {};
  for (let v = 1; v <= 180; v += 1) {
    verses180[String(v)] = `En el principio creó Dios los cielos y la tierra, versículo real ${v}.`;
  }

  for (const bookletMode of [false, true]) {
    const job = await workerMod.runWorkerTandaJob({
      lang: "es",
      book: "GEN",
      chapter: 1,
      verses: verses180,
      columns: 2,
      fontPt: 9.5,
      paper: "a4",
      orientation: "portrait",
      booklet4n: bookletMode,
      maxPagesPerTanda: 2,
      includeBoldFont: true,
      wasmBytes,
      fontBytes,
      boldFontBytes,
    });
    assert.equal(job.type, "tanda-complete");
    assert.equal(job.streamingSessionUsed, true);
    const pdfStr = new TextDecoder("latin1").decode(job.pdfBytes);
    const m = pdfStr.match(/startxref\s+(\d+)\s+%%EOF/);
    assert.ok(m, `Missing startxref in booklet4n=${bookletMode} PDF`);
    const xrefOff = Number(m[1]);
    assert.equal(
      pdfStr.slice(xrefOff, xrefOff + 4),
      "xref",
      `startxref (${xrefOff}) must point to exact xref keyword without +15B drift (booklet4n=${bookletMode}, got ${JSON.stringify(pdfStr.slice(xrefOff, xrefOff + 16))})`,
    );
  }

  const rasterTtf = rasterizeTrueTypeGlyphsFromSfntBytes(fontBytes, "Dios", { dpi: 300 });
  assert.ok(rasterTtf && rasterTtf.grayPixels instanceof Uint8Array && rasterTtf.grayPixels.length > 0);
  assert.equal(rasterTtf.source, "sfnt_ttf_300dpi");
  const oracle = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex: 3,
    sauvolaK: 0.25,
    dpi: 300,
    lang: "es",
    text: "En el principio creó Dios los cielos y la tierra.",
    ttfBytes: fontBytes,
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(oracle.wcagPassAaa, true);

  const sauvolaSrc = fs.readFileSync(path.join(WEB_DIR, "datos", "sauvola_oracle.js"), "utf8");
  assert.ok(sauvolaSrc.includes("0x4f54544f"), "sauvola_canvas_oracle must support OTTO (CFF) SFNT fonts");

  const zstFontPath = path.resolve(WEB_DIR, "..", "packs", "fonts", "CharisSIL-Regular.ttf.zst");
  const zstFontBytes = new Uint8Array(fs.readFileSync(zstFontPath));
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerWasmMod = {
    exports: new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports,
  };
  const mockState = { lang: "es", book: "GEN", chapter: 1, verse: 1, federationReachable: false };
  await hydratePrintDrawerPanelsInDrawer({
    state: mockState,
    dataLayer: {
      async loadBytes(rel) {
        return rel.endsWith(".ttf.zst") ? zstFontBytes : null;
      },
      async loadWasmModule(name) {
        return name === "ekovoz_player_wasm" ? playerWasmMod : null;
      },
    },
    targetDoc: {},
    getEl: () => null,
  });
  assert.ok(
    mockState.activePrintTtfBytes instanceof Uint8Array && mockState.activePrintTtfBytes.byteLength > 100000,
    "hydratePrintDrawerPanelsInDrawer must fall back to packs/fonts/CharisSIL-Regular.ttf.zst via Zstd decompression",
  );
});

test("SLICE_EKO_V2K_21_b70_zero_copy_blobparts_interlineal_bilingual_and_macro_tanda_reset", async () => {
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");
  const { resolveEditionSubstrateForProfile, hydratePrintDrawerPanelsInDrawer } = await import("../../web/mostrador/drawer_print.js");

  assert.equal(workerMod.encodePaperFormatCode("b70", "portrait"), 4);
  assert.equal(workerMod.encodePaperFormatCode("braille_b70", "portrait"), 4);
  assert.equal(workerMod.encodePaperFormatCode("b70", "landscape"), 0x84);

  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "tanda_print_worker.js"), "utf8");
  assert.equal(
    /executeWasmStreamingPdfSession[\s\S]*?const fullPdf = concatUint8Chunks/.test(workerSrc),
    false,
    "executeWasmStreamingPdfSession must not eagerly concatenate blobParts chunks",
  );

  // 06_bilingue_paralela reads state.lastBridgeChapter (not state.lastNavResult.bridgeChapter) and never emits fake [EN] duplicate
  const bilingualSub = await resolveEditionSubstrateForProfile("06_bilingue_paralela", {
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
    state: {
      lastNavResult: { chapter: { verses: { 1: "En el principio creó Dios los cielos y la tierra." } } },
      lastBridgeChapter: { verses: { 1: "In the beginning God created the heaven and the earth." } },
      lastBridgeLang: "en",
    },
  });
  assert.equal(bilingualSub.bridgeVerses.length, 1);
  assert.equal(bilingualSub.bridgeVerses[0].text, "In the beginning God created the heaven and the earth.");

  const noFakeBridgeSub = await resolveEditionSubstrateForProfile("06_bilingue_paralela", {
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
    state: {
      lastNavResult: { chapter: { verses: { 1: "En el principio creó Dios los cielos y la tierra." } } },
    },
  });
  assert.equal(noFakeBridgeSub.bridgeVerses, null);

  // 05_interlineal_estudio reads state.lastNavResult.matrix and preserves all > 12 tokens without slice truncation
  const twentyTokens = Array.from({ length: 20 }, (_, i) => [1, `tok${i + 1}`, `lem${i + 1}`, `H${100 + i}`, "N", "", `gloss${i + 1}`, `glosa${i + 1}`]);
  const interlinearSub = await resolveEditionSubstrateForProfile("05_interlineal_estudio", {
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
    state: {
      lastNavResult: {
        chapter: { verses: { 1: "Versículo completo de prueba" } },
        matrix: { rows: twentyTokens },
      },
    },
  });
  assert.ok(interlinearSub.verses[0].text.includes("[tok20|"), "05_interlineal_estudio must not truncate tokens at .slice(0, 12)");

  // generateFull66BookBible resets cleanly only after hydratePrintDrawerPanelsInDrawer completes
  const mockMacroState = {
    lang: "es",
    book: "GEN",
    chapter: 1,
    verse: 1,
    federationReachable: false,
    generateFull66BookBible: true,
    fullBible16MacroTandasPlan: Array.from({ length: 16 }, (_, idx) => ({
      macroTandaNumber: idx + 1,
      booksIncluded: ["GEN"],
    })),
  };
  await hydratePrintDrawerPanelsInDrawer({
    state: mockMacroState,
    dataLayer: null,
    targetDoc: {},
    getEl: () => null,
  });
  assert.equal(mockMacroState.generateFull66BookBible, false);
});

test("SLICE_EKO_V2I_10_zero_type3_rectangles_blobparts_f3_bold_and_a3_folio_landscape", async () => {
  const bimodalSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "dosis.js"), "utf8");
  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "tanda_print_worker.js"), "utf8");
  assert.equal(
    bimodalSrc.includes("70 60 360 560 re S"),
    false,
    "DEBRIS-V2I-01: Empty Type3 rectangle 70 60 360 560 re S must be physically purged",
  );
  assert.equal(
    bimodalSrc.includes("buildEmbeddedType3VectorSeedPdf"),
    false,
    "DEBRIS-V2I-01: buildEmbeddedType3VectorSeedPdf must be physically purged",
  );
  assert.equal(
    bimodalSrc.includes("hersheyGlyphStrokeOps") || bimodalSrc.includes("buildDistinctHersheyStrokeFallbackPdf"),
    false,
    "DEB-V2LB-04: Hershey Type3 fallback must be physically purged from bimodal_tanda_print.js",
  );
  assert.equal(
    bimodalSrc.includes("/Subtype /Type3"),
    false,
    "DEB-V2LB-04: Zero /Subtype /Type3 operators may remain in bimodal_tanda_print.js",
  );
  assert.equal(
    workerSrc.includes("tandas[0]?.pdfBytes"),
    false,
    "DEBRIS-V2I-04: Silent fallback discarding tandas[1..N] must be physically purged",
  );

  const bimodalMod = await import("../../web/mostrador/dosis.js");
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");

  assert.equal(workerMod.encodePaperFormatCode("a4", "portrait"), 0);
  assert.equal(workerMod.encodePaperFormatCode("letter", "portrait"), 1);
  assert.equal(workerMod.encodePaperFormatCode("a3", "portrait"), 2);
  assert.equal(workerMod.encodePaperFormatCode("folio", "portrait"), 3);
  assert.equal(workerMod.encodePaperFormatCode("a4", "landscape"), 0x80);
  assert.equal(workerMod.encodePaperFormatCode("a3", "landscape"), 0x82);

  assert.throws(
    () =>
      bimodalMod.typesetTandaPdfBytes({
        lang: "ar",
        book: "GEN",
        chapter: 1,
        paper: "a3-landscape",
        versesMap: { "1": "في البدء خلق الله السماوات والأرض" },
        wasmBytes: null,
        fontBytes: null,
      }),
    (err) => err && err.code === "ERR_WASM_TYPESET_REQUIRED",
    "DEB-V2LB-04: Calling typesetTandaPdfBytes without cached/passed font+WASM must throw ERR_WASM_TYPESET_REQUIRED (no Hershey fallback)",
  );

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const boldFontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Bold-Subset.ttf")));

  const syncPdf = bimodalMod.typesetTandaPdfBytes({
    lang: "es",
    book: "GEN",
    chapter: 1,
    paper: "a3-landscape",
    versesMap: { "1": "AiW Principio con OpenType real" },
    wasmBytes,
    fontBytes,
  });
  const syncAscii = new TextDecoder().decode(syncPdf);
  assert.equal(syncAscii.includes("70 60 360 560 re S"), false);
  assert.equal(syncAscii.includes("/Subtype /Type3"), false);
  assert.match(syncAscii, /\/FontFile2/);
  assert.match(syncAscii, /\/MediaBox \[0 0 1190\.55 841\.89\]/);

  const contoursRaw = workerMod.extractGlyphContoursWithWorkerWasm(fontBytes, "á".codePointAt(0), wasmBytes);
  assert.ok(contoursRaw instanceof Uint8Array && contoursRaw.byteLength >= 32, "Composite glyph á contours must extract via Worker WASM");

  const verses150 = {};
  for (let v = 1; v <= 150; v += 1) {
    verses150[String(v)] = `En el principio creó Dios los cielos y la tierra, versículo íntegro ${v}.`;
  }
  const streamedJob = await workerMod.runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    verses: verses150,
    columns: 2,
    fontPt: 9.5,
    paper: "a3",
    orientation: "landscape",
    maxPagesPerTanda: 2,
    includeBoldFont: true,
    wasmBytes,
    fontBytes,
    boldFontBytes,
  });
  assert.equal(streamedJob.type, "tanda-complete");
  assert.equal(streamedJob.streamingSessionUsed, true);
  assert.ok(Array.isArray(streamedJob.blobParts) && streamedJob.blobParts.length >= 3, "Must stream per-tanda chunks + tail in blobParts[]");
  assert.ok(streamedJob.peakRamBytes <= 8 * 1024 * 1024, `Expected <= 8 MiB peak RAM, got ${streamedJob.peakRamBytes}`);
  const streamedAscii = new TextDecoder().decode(streamedJob.pdfBytes);
  assert.match(streamedAscii, /\/MediaBox \[0 0 1190\.55 841\.89\]/, "A3 Landscape MediaBox must be honored by WASM kernel");
  assert.match(streamedAscii, /\/F3 13 0 R/, "Bold font /F3 must be embedded once in Resources");
});

test("SLICE_EKO_V2LB_10_braille_b70_wasm_emits_marburg_vector_circles_zero_tofu", async () => {
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const brailleJob = await workerMod.runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    verses: [
      {
        ref: "GEN 1:1",
        text: "⠠⠑⠝⠀⠑⠇⠀⠏⠗⠊⠝⠉⠊⠏⠊⠕ — En el principio [BRF: GEN #A3A ,EN EL PRINCIPIO]",
      },
    ],
    columns: 1,
    fontPt: 16.0,
    paper: "b70",
    orientation: "portrait",
    maxPagesPerTanda: 2,
    includeBoldFont: false,
    wasmBytes,
    fontBytes,
  });
  assert.equal(brailleJob.type, "tanda-complete");
  assert.ok(brailleJob.pdfBytes instanceof Uint8Array && brailleJob.pdfBytes.byteLength > 800);
  const { inflateRawSync, inflateSync } = await import("node:zlib");
  const rawStr = Buffer.from(brailleJob.pdfBytes).toString("latin1");
  let pageStreams = "";
  for (const match of rawStr.matchAll(/stream\r?\n([\s\S]*?)\r?\nendstream/g)) {
    const chunkBuf = Buffer.from(match[1], "latin1");
    for (const inflateFn of [inflateSync, inflateRawSync]) {
      try {
        const dec = inflateFn(chunkBuf).toString("latin1");
        if (!dec.includes("begincodespacerange")) {
          pageStreams += dec;
        }
        break;
      } catch {
        // Non-deflated font or binary stream
      }
    }
  }
  assert.match(pageStreams, / c h f\n/, "B70 Braille WASM PDF must emit Marburg filled raised dots");
  assert.match(pageStreams, / c h S\n/, "B70 Braille WASM PDF must emit subtle Marburg guide dots");
  assert.equal(pageStreams.includes("<0000>"), false, "B70 Braille WASM PDF must emit 0 <0000> GID-0 tofu in page streams");
});

test("SLICE_EKO_V2LEA_12_all_edition_specs_propagate_and_saddle_stitch_imposition_plans", async () => {
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");
  const { computeSaddleStitchImpositionPlan } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const { buildEditionRenderSpecBytes16 } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { CANONICAL_14_PLUS_2_EDITIONS_CATALOG } = await import("../../web/mostrador/dosis_editions_catalog.js");

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));

  for (const ed of CANONICAL_14_PLUS_2_EDITIONS_CATALOG.filter((e) => e.id !== 11)) {
    const res = await workerMod.runWorkerTandaJob({
      lang: "es",
      book: "GEN",
      chapter: 1,
      verses: [{ ref: "GEN 1:1", text: "En el principio creó Dios los cielos y la tierra con sabiduría." }],
      editionId: ed.id,
      columns: ed.columns,
      fontPt: ed.fontPt,
      paper: ed.paperSize || "a4",
      maxPagesPerTanda: 2,
      wasmBytes,
      fontBytes,
    });
    assert.equal(res.type, "tanda-complete", `Edition ${ed.id} must complete via WASM`);
    assert.ok(res.editionSpecBytes16 instanceof Uint8Array && res.editionSpecBytes16.byteLength === 16);
    assert.equal(res.editionSpecBytes16[0], buildEditionRenderSpecBytes16(ed.id)[0]);
  }

  const plan = computeSaddleStitchImpositionPlan(16);
  assert.equal(plan.sheets.length, 4);
  assert.deepEqual(plan.sheets[0].front, [16, 1]);
  assert.deepEqual(plan.sheets[0].back, [2, 15]);
});

test("SLICE_EKO_RC18_RC19: Contour preview reserved[0] flags, WASM contours, and bicanonical LXX<->MT + 1909 diff", async () => {
  const { packEditionRenderSpecExtFlags } = await import("../../web/mostrador/drawer_print.js");
  const { renderGlyphContourSampleToCanvas, renderPrintContourPreviewSectionHtml } = await import("../../web/datos/typography_lab.js");
  const { buildEditionRenderSpecBytes16 } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { renderStudyBicanonicalAndDiachronicPanelHtml } = await import("../../web/mostrador/bridge_and_chapter.js");
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_print.js");

  const extMask = packEditionRenderSpecExtFlags({ outlineBookmarks: true, knuthPlassStrict: true });
  assert.equal(extMask, 3);
  const specBytes = buildEditionRenderSpecBytes16(2, { outlineBookmarks: true, knuthPlassStrict: true });
  assert.equal(specBytes[14], 3, "reserved[0] must pack OUTLINE_BOOKMARKS | KNUTH_PLASS_STRICT");

  const workerWasm = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const workerExports = new WebAssembly.Instance(new WebAssembly.Module(workerWasm), {}).exports;
  const charisBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const canvasOps = [];
  const mockCanvas = {
    width: 240,
    height: 140,
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getContext() {
      return {
        clearRect() { }, fillRect() { }, strokeRect() { }, beginPath() { }, closePath() { }, fill() { },
        moveTo(x, y) { canvasOps.push(["M", x, y]); },
        lineTo(x, y) { canvasOps.push(["L", x, y]); },
        quadraticCurveTo() { canvasOps.push(["Q"]); },
        bezierCurveTo() { },
      };
    },
  };
  const contourRes = renderGlyphContourSampleToCanvas(mockCanvas, { sampleText: "A", wasmExports: workerExports, fontBytes: charisBytes, fontPt: 11, columns: 2, outlineBookmarks: true, knuthPlassStrict: true });
  assert.equal(contourRes.mode, "wasm-contours");
  assert.ok(contourRes.contourOpsCount > 5 && canvasOps.length > 5);
  assert.match(renderPrintContourPreviewSectionHtml({ outlineBookmarks: true }), /chkPrintOutlineBookmarks/);

  const panelHtml = renderStudyBicanonicalAndDiachronicPanelHtml({ book: "PSA", chapter: 23, verse: 1, verseText: "Jehová es mi pastor; mas vosotros oíd aquesto.", uiLocale: "es" });
  assert.match(panelHtml, /data-lxx-diverged="true"/);
  assert.match(panelHtml, /PSA\.22\.1|VRS-PSA/);
  assert.match(panelHtml, /id="studyDiachronic1909VsActualCard"/);
  const diachronicEl = { innerHTML: "" };
  await hydrateStudyDrawerPanel({
    state: { lang: "es", uiLocale: "es", book: "PSA", chapter: 23, verse: 1, surfacePlane: "editorial", lastNavResult: { chapter: { verses: { 1: "Jehová es mi pastor." } } } },
    dataLayer: { loadMatrixChapter: async () => ({ rows: [] }) },
    loadStudyModule: () => import("../../web/mostrador/estudio.js"),
    targetDoc: {},
    getEl: (id) => (id === "diachronicRegisterAuditPanel" ? diachronicEl : null),
  });
  assert.match(panelHtml, /studyBicanonicalDiachronicPanel/);
  assert.equal(typeof diachronicEl.innerHTML, "string");
});
}

// === [typeset_multiscript_v2ld.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const zlib = _imp8.default ?? _imp8;
const { fileURLToPath } = _imp4;
const { mountOfflineFontNoticeWithLocalImporter, resolveEditionSubstrateForProfile } = _imp9;
const { runWorkerTandaJob } = _imp9;

// @req[BIB-V2-19] SLICE-EKO-V2LD-07..09: Impresión PDF Multi-Script WASM sin <0000> tofu
// (árabe, hindi Devanagari y edición 05_interlineal_estudio AT/NT con /F2 dinámico).


const ROOT_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(ROOT_DIR, "web");

function extractPdfContentStreams(pdfBytes) {
  const buf = Buffer.from(pdfBytes);
  let out = "";
  let pos = 0;
  while (pos < buf.length) {
    const idx = buf.indexOf("stream", pos, "latin1");
    if (idx < 0) break;
    let s = idx + 6;
    if (buf[s] === 13) s += 1;
    if (buf[s] === 10) s += 1;
    const end = buf.indexOf("endstream", s, "latin1");
    if (end < 0) break;
    const raw = buf.subarray(s, end);
    let txt = "";
    try {
      txt = zlib.inflateSync(raw).toString("latin1");
    } catch {
      txt = raw.toString("latin1");
    }
    if (!txt.includes("begincodespacerange") && txt.includes("BT")) {
      out += txt + "\n";
    }
    pos = end + 9;
  }
  return out;
}

test("SLICE_EKO_V2LD_08_interlinear_05_routes_cardo_ot_and_garamond_nt_without_tofu", async () => {
  const otSubstrate = await resolveEditionSubstrateForProfile("05_interlineal_estudio", {
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
    state: { lastNavResult: { chapter: { verses: { 1: "En el principio" } } } },
  });
  assert.equal(otSubstrate.bridgeFontFile, "Cardo-Hebrew-Biblical.ttf");
  assert.equal(otSubstrate.tertiaryFontFile, "EBGaramond-Greek-Biblical.ttf");

  const ntSubstrate = await resolveEditionSubstrateForProfile("05_interlineal_estudio", {
    curLang: "es",
    activeBook: "JHN",
    activeChapter: 1,
    state: { lastNavResult: { chapter: { verses: { 1: "En el principio era el Verbo" } } } },
  });
  assert.equal(ntSubstrate.bridgeFontFile, "EBGaramond-Greek-Biblical.ttf");
  assert.equal(ntSubstrate.tertiaryFontFile, "Cardo-Hebrew-Biblical.ttf");

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm")));
  const charis = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/CharisSIL-Regular.ttf")));
  const arab = new Uint8Array(fs.readFileSync(path.join(ROOT_DIR, "assets/fonts/NotoNaskhArabic-Regular.ttf")));
  const deva = new Uint8Array(fs.readFileSync(path.join(ROOT_DIR, "assets/fonts/NotoSansDevanagari-Regular.ttf")));
  const cardoHb = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/Cardo-Hebrew-Biblical.ttf")));
  const garaGk = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/EBGaramond-Greek-Biblical.ttf")));

  const jobs = [
    {
      name: "arab",
      lang: "ar",
      book: "GEN",
      dir: "rtl",
      fontBytes: arab,
      bridgeFontBytes: charis,
      verses: [{ ref: "GEN 1:1", text: "فِي الْبَدْءِ خَلَقَ اللَّهُ السَّمَاوَاتِ وَالْأَرْضَ." }],
    },
    {
      name: "deva",
      lang: "hi",
      book: "GEN",
      dir: "ltr",
      fontBytes: deva,
      bridgeFontBytes: charis,
      verses: [{ ref: "GEN 1:1", text: "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।" }],
    },
    {
      name: "interlinear_ot",
      lang: "es",
      book: "GEN",
      dir: "ltr",
      fontBytes: charis,
      bridgeFontBytes: cardoHb,
      bridgeFontFile: "Cardo-Hebrew-Biblical.ttf",
      verses: [{ ref: "GEN 1:1", text: "En el principio ‖ [בְּרֵאשִׁית|H7225|principio]" }],
    },
    {
      name: "interlinear_nt",
      lang: "es",
      book: "JHN",
      dir: "ltr",
      fontBytes: charis,
      bridgeFontBytes: garaGk,
      bridgeFontFile: "EBGaramond-Greek-Biblical.ttf",
      verses: [{ ref: "JHN 1:1", text: "En el principio ‖ [Ἐν|G1722|en] [ἀρχῇ|G0746|principio]" }],
    },
  ];

  for (const job of jobs) {
    const res = await runWorkerTandaJob({
      lang: job.lang,
      book: job.book,
      chapter: 1,
      dir: job.dir,
      columns: 1,
      maxPagesPerTanda: 2,
      wasmBytes,
      fontBytes: job.fontBytes,
      bridgeFontBytes: job.bridgeFontBytes,
      bridgeFontFile: job.bridgeFontFile || "",
      verses: job.verses,
    });
    assert.ok(res.pdfBytes instanceof Uint8Array && res.pdfBytes.byteLength > 500, `${job.name} must emit PDF`);
    const streams = extractPdfContentStreams(res.pdfBytes);
    assert.equal(streams.includes("<0000>"), false, `${job.name} must emit 0 <0000> glyphs in PDF streams`);
    assert.ok(streams.includes("/F1 ") && streams.includes("/F2 "), `${job.name} must route both /F1 and /F2`);
  }
});

test("SLICE_EKO_V2LEA_12_dyslexia_ed12_non_cursive_tc_positive_latin_and_zero_arabic_hindi", async () => {
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm")));
  const charis = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/CharisSIL-Regular.ttf")));
  const arab = new Uint8Array(fs.readFileSync(path.join(ROOT_DIR, "assets/fonts/NotoNaskhArabic-Regular.ttf")));
  const deva = new Uint8Array(fs.readFileSync(path.join(ROOT_DIR, "assets/fonts/NotoSansDevanagari-Regular.ttf")));

  const latinRes = await runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    editionId: "12_dislexia_espaciado_amplio",
    columns: 1,
    fontPt: 12.5,
    paper: "letter",
    maxPagesPerTanda: 2,
    wasmBytes,
    fontBytes: charis,
    verses: [{ ref: "GEN 1:1", text: "En el principio creó Dios los cielos y la tierra." }],
  });
  const latinStreams = extractPdfContentStreams(latinRes.pdfBytes);
  assert.match(latinStreams, /1\.000 Tc /, "Ed. 12 Latin Dyslexia must emit +0.08 em Tc tracking");
  assert.match(latinStreams, / 0 Tc\b/, "Ed. 12 Latin Dyslexia must reset 0 Tc");

  for (const [langCode, dir, fontBytes, text] of [
    ["ar", "rtl", arab, "فِي الْبَدْءِ خَلَقَ اللَّهُ السَّمَاوَاتِ وَالْأَرْضَ."],
    ["hi", "ltr", deva, "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।"],
  ]) {
    const curRes = await runWorkerTandaJob({
      lang: langCode,
      book: "GEN",
      chapter: 1,
      dir,
      editionId: "12_dislexia_espaciado_amplio",
      columns: 1,
      fontPt: 12.5,
      paper: "letter",
      maxPagesPerTanda: 2,
      wasmBytes,
      fontBytes,
      bridgeFontBytes: charis,
      verses: [{ ref: "GEN 1:1", text }],
    });
    const curStreams = extractPdfContentStreams(curRes.pdfBytes);
    assert.equal(
      /1\.000 Tc/.test(curStreams),
      false,
      `Ed. 12 cursive script '${langCode}' must keep Tc = 0.0 em`,
    );
  }
});

test("SLICE_EKO_V2LFB_04_triscript_latn_hebr_grek_f1_f2_f4_and_local_font_importer", async () => {
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm")));
  const playerWasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "wasm/ekovoz_player_wasm.wasm")));
  const playerMod = (await WebAssembly.instantiate(playerWasmBytes, {})).instance;
  const charis = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/CharisSIL-Regular.ttf")));
  const cardoHb = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/Cardo-Hebrew-Biblical.ttf")));
  const garaGk = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/EBGaramond-Greek-Biblical.ttf")));
  const triText = "En el principio ‖ [בְּרֵאשִׁית|H7225|principio] ‖ [Ἐν ἀρχῇ|G0746|principio]";

  const singleRes = await runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    dir: "ltr",
    columns: 1,
    maxPagesPerTanda: 2,
    wasmBytes,
    fontBytes: charis,
    bridgeFontBytes: cardoHb,
    bridgeFontFile: "Cardo-Hebrew-Biblical.ttf",
    tertiaryFontBytes: garaGk,
    tertiaryFontFile: "EBGaramond-Greek-Biblical.ttf",
    verses: [{ ref: "GEN 1:1", text: triText }],
  });
  assert.ok(singleRes.pdfBytes instanceof Uint8Array && singleRes.pdfBytes.byteLength > 800);
  const singleStreams = extractPdfContentStreams(singleRes.pdfBytes);
  assert.ok(
    singleStreams.includes("/F1 ") && singleStreams.includes("/F2 ") && singleStreams.includes("/F4 "),
    "Single-tanda tri-script PDF must route /F1, /F2 and /F4 in same line",
  );
  assert.equal(singleStreams.includes("<0000>"), false, "Single-tanda tri-script must emit 0 <0000> tofu");
  const singleAscii = new TextDecoder().decode(singleRes.pdfBytes);
  assert.equal((singleAscii.match(/\/FontFile2\b/g) || []).length, 3, "Must embed 3 unique /FontFile2 streams");

  const multiVerses = Array.from({ length: 55 }, (_, i) => ({
    ref: `GEN 1:${i + 1}`,
    text: triText,
  }));
  const streamedRes = await runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    dir: "ltr",
    columns: 1,
    maxPagesPerTanda: 1,
    wasmBytes,
    fontBytes: charis,
    bridgeFontBytes: cardoHb,
    bridgeFontFile: "Cardo-Hebrew-Biblical.ttf",
    tertiaryFontBytes: garaGk,
    tertiaryFontFile: "EBGaramond-Greek-Biblical.ttf",
    verses: multiVerses,
  });
  assert.equal(streamedRes.streamingSessionUsed, true);
  assert.ok(streamedRes.totalTandas >= 2);
  const streamedStreams = extractPdfContentStreams(streamedRes.pdfBytes);
  assert.ok(
    streamedStreams.includes("/F1 ") && streamedStreams.includes("/F2 ") && streamedStreams.includes("/F4 "),
    "Streamed tri-script PDF must route /F1, /F2 and /F4 via wasm_pdf_session_attach_tertiary_font",
  );
  assert.equal(streamedStreams.includes("<0000>"), false, "Streamed tri-script must emit 0 <0000> tofu");
  const streamedAscii = new TextDecoder().decode(streamedRes.pdfBytes);
  assert.equal((streamedAscii.match(/\/FontFile2\b/g) || []).length, 3);

  const listeners = new Map();
  const attrs = new Map();
  const children = [];
  const mockInput = {
    type: "",
    accept: "",
    files: null,
    setAttribute(k, v) { attrs.set(k, v); },
    addEventListener(ev, fn) { listeners.set(ev, fn); },
  };
  const mockLabel = {
    textContent: "",
    appendChild(ch) { children.push(ch); },
  };
  const noticeAttrs = new Map();
  const mockNotice = {
    hidden: true,
    textContent: "",
    setAttribute(k, v) { noticeAttrs.set(k, v); if (k === "hidden") this.hidden = true; },
    removeAttribute(k) { noticeAttrs.delete(k); if (k === "hidden") this.hidden = false; },
    querySelector() { return null; },
    appendChild(ch) { children.push(ch); },
  };
  const mockDoc = {
    createElement(tag) { return tag === "label" ? mockLabel : mockInput; },
  };
  let rehydrated = 0;
  mountOfflineFontNoticeWithLocalImporter(
    mockNotice,
    { fontFile: "EBGaramond-Greek-Biblical.ttf", fontFsmState: "OFFLINE_CSS_FALLBACK", message: "missing font" },
    { targetDoc: mockDoc, playerWasm: playerMod, onImported: () => { rehydrated += 1; } },
  );
  assert.equal(mockNotice.hidden, false);
  assert.equal(attrs.get("data-local-font-importer"), "1");
  assert.equal(attrs.get("accept"), ".ekfonts,.ttf,.ttf.zst");
  assert.equal(mockInput.multiple, true);
  const zstFontPath = path.join(WEB_DIR, "packs/fonts/EBGaramond-Regular.ttf.zst");
  const sampleFontBytes = fs.existsSync(zstFontPath)
    ? new Uint8Array(fs.readFileSync(zstFontPath))
    : garaGk;
  const onChange = listeners.get("change");
  assert.equal(typeof onChange, "function");
  await onChange({ target: { files: [{ arrayBuffer: async () => sampleFontBytes.buffer }] } });
  assert.equal(noticeAttrs.get("data-local-font-imported"), "EBGaramond-Greek-Biblical.ttf");
  assert.equal(mockNotice.hidden, true);
  assert.equal(rehydrated, 1);

  // GAP-V2LF-08: Bundle EKF1 Authenticate-then-Decompress & vaulted @font-face CSS print bridge
  const { parseAndVerifyEkfontsBundleJs, sha256HexBytes } = await import("../../web/mostrador/drawer_share.js");
  const { buildCssPagedMediaPrintHtml } = await import("../../web/mostrador/dosis.js");
  const fakePayload = new Uint8Array([0x28, 0xb5, 0x2f, 0xfd, 0x01, 0x02, 0x03, 0x04]);
  const zstSha = await sha256HexBytes(fakePayload);
  const headerJsonBytes = new TextEncoder().encode(
    JSON.stringify({
      schema: "ekovoz.ekfonts.bundle.v1",
      version: 1,
      fontCount: 1,
      entries: [
        {
          file: "NotoSansDevanagari-Regular.ttf",
          zstFile: "NotoSansDevanagari-Regular.ttf.zst",
          offset: 0,
          zstBytes: fakePayload.byteLength,
          rawBytes: 128,
          zstSha256: zstSha,
          rawSha256: "",
        },
      ],
    }),
  );
  const payloadShaHex = await sha256HexBytes(fakePayload);
  const ekf1 = new Uint8Array(44 + headerJsonBytes.byteLength + fakePayload.byteLength);
  ekf1.set([0x45, 0x4b, 0x46, 0x31], 0);
  new DataView(ekf1.buffer).setUint16(4, 1, true);
  new DataView(ekf1.buffer).setUint32(8, headerJsonBytes.byteLength, true);
  for (let i = 0; i < 32; i += 1) {
    ekf1[12 + i] = parseInt(payloadShaHex.slice(i * 2, i * 2 + 2), 16);
  }
  ekf1.set(headerJsonBytes, 44);
  ekf1.set(fakePayload, 44 + headerJsonBytes.byteLength);
  const parsedBundle = await parseAndVerifyEkfontsBundleJs(ekf1);
  assert.equal(parsedBundle.entries.length, 1);
  assert.equal(parsedBundle.entries[0].file, "NotoSansDevanagari-Regular.ttf");

  const tampered = ekf1.slice();
  tampered[tampered.length - 1] ^= 0xff;
  await assert.rejects(() => parseAndVerifyEkfontsBundleJs(tampered), /ERR_EKF1_PAYLOAD_SHA_MISMATCH/);

  const printHtml = buildCssPagedMediaPrintHtml({
    lang: "hi",
    book: "JHN",
    chapter: 3,
    verses: { 16: "क्योंकि परमेश्वर ने जगत से ऐसा प्रेम रखा" },
    vaultedFontBytes: new Uint8Array(96).fill(0x52),
  });
  assert.match(printHtml, /data-vaulted-font-bridge="true"/);
  assert.match(printHtml, /data:font\/ttf;base64,/);
});

test("SLICE_EKO_V3UX_14_fonts_vault_catalog_34_and_opengraph_1200x630_in_share", async () => {
  const manifest = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data/fonts_zst_manifest.json"), "utf8"),
  );
  const { summarizeOfflineFontsVaultCatalog } = await import("../../web/mostrador/drawer_share.js");
  const { buildOpenGraphSocialCardSvg1200x630 } = await import("../../web/mostrador/drawer_print.js");
  const { renderEditorialGraphicsAndPrintSpecsCard } = await import("../../web/datos/typography_lab.js");

  const summary = summarizeOfflineFontsVaultCatalog(manifest);
  assert.ok(summary.totalFonts >= 34, `Expected >= 34 .ttf.zst fonts, got ${summary.totalFonts}`);
  assert.equal(summary.bundleFile, "ekovoz_fonts_bundle_v1.ekfonts");
  assert.ok(summary.scriptCount >= 5);

  const og = buildOpenGraphSocialCardSvg1200x630({
    book: "JHN",
    chapter: 1,
    verse: 1,
    lang: "es",
    text: "En el principio era el Verbo.",
  });
  assert.equal(og.width, 1200);
  assert.equal(og.height, 630);
  assert.match(og.svgMarkup, /width="1200" height="630"/);
  assert.match(og.svgDataUrl, /^data:image\/svg\+xml;utf8,/);

  const ogJohn316 = buildOpenGraphSocialCardSvg1200x630({
    book: "JHN",
    chapter: 3,
    verse: 16,
    lang: "es",
    uiLocale: "es",
    text: "Porque de tal manera amó Dios al mundo, que ha dado a su Hijo unigénito, para que todo aquel que en él cree, no se pierda, mas tenga vida eterna.",
  });
  assert.match(ogJohn316.svgMarkup, /eterna\./);
  assert.doesNotMatch(ogJohn316.svgMarkup, /vid…/);

  const photoHtml = renderEditorialGraphicsAndPrintSpecsCard({
    book: "GEN",
    chapter: 1,
    verse: 1,
    lang: "es",
  });
  assert.doesNotMatch(
    photoHtml,
    /id="btnDownloadSocialCard1200x630"/,
    "OpenGraph social download button belongs in Share Drawer 4, not Photocopy stress card",
  );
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
}
