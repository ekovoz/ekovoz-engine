import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:path";
import * as _imp3 from "node:test";
import * as _imp4 from "node:url";
import * as _imp5 from "../../web/mostrador/data_layer.js";
import * as _imp6 from "../no_process_runner.mjs";
import * as _imp7 from "../../web/mostrador/data_layer_packs.js";
import * as _imp8 from "../../web/mostrador/bridge_and_chapter.js";
import * as _imp9 from "../../web/mostrador/data_layer_catalog.js";
import * as _imp10 from "../../web/mostrador/lang_funnel.js";
import * as _imp11 from "../../web/mostrador/dosis.js";
import * as _imp12 from "../../web/mostrador/i18n.js";
import * as _imp13 from "../../web/mostrador/polyglot_picker_view.js";
import * as _imp14 from "../../web/datos/authenticity_lab.js";

// === [data_layer.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { ARTIFACT_PROJECTION_SCHEMA, createDataLayer, resolveLocalizedBookMeta, STATUS, verifyArtifactProjectionClosure } = _imp5;
const { runWithoutProcess } = _imp6;

// Pruebas de la capa de datos (Ronda 20, S09). El adaptador de disco lee los shards reales que
// genera `xtask build-web-data` en web/data/.

const here = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const webDir = path.resolve(here, "..");

function resolveDiskPath(rel) {
  if (rel.startsWith("packs/")) {
    const rootPackPath = path.resolve(webDir, "..", rel);
    if (fs.existsSync(rootPackPath)) return rootPackPath;
  }
  return path.join(webDir, rel);
}

function diskSource({ delays = {} } = {}) {
  const wait = (rel) => new Promise((r) => setTimeout(r, delays[rel] || 0));
  return {
    async getJson(rel) {
      await wait(rel);
      const file = resolveDiskPath(rel);
      return fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, "utf8")) : null;
    },
    async getBytes(rel) {
      await wait(rel);
      const file = resolveDiskPath(rel);
      return fs.existsSync(file) ? new Uint8Array(fs.readFileSync(file)) : null;
    },
    async getRangeBytes(rel, startByte, endByteInclusive) {
      await wait(rel);
      const file = resolveDiskPath(rel);
      if (!fs.existsSync(file)) return null;
      const fd = fs.openSync(file, "r");
      try {
        const size = fs.fstatSync(fd).size;
        if (size === 0 || startByte >= size) return null;
        const clampedEnd = Math.min(size - 1, endByteInclusive);
        const len = clampedEnd - startByte + 1;
        const buf = Buffer.allocUnsafe(len);
        fs.readSync(fd, buf, 0, len, startByte);
        return new Uint8Array(buf.buffer, buf.byteOffset, buf.byteLength);
      } finally {
        fs.closeSync(fd);
      }
    },
    async getText(rel) {
      await wait(rel);
      const file = resolveDiskPath(rel);
      return fs.existsSync(file) ? fs.readFileSync(file, "utf8") : null;
    },
  };
}

test("rom_1_es_contains_pablo", async () => {
  const layer = createDataLayer({ source: diskSource() });
  const ch = await layer.loadChapter({ lang: "es", book: "ROM", chapter: 1 });
  assert.equal(ch.status, STATUS.READY);
  assert.equal(ch.key, "ROM.1");
  assert.match(ch.verses[0].text, /Pablo/i);
  assert.doesNotMatch(ch.verses[0].text, /En el principio era el Verbo/);
  assert.equal(ch.provenance.tier, "canonical_human_complete");
});

test("all_1189_chapters_resolve_to_their_own_key", async () => {
  const layer = createDataLayer({ source: diskSource(), cacheLimit: 80 });
  const catalog = await layer.loadCatalog();
  let chapters = 0;
  for (const book of catalog.book_order) {
    const counts = catalog.verse_counts[book];
    for (let c = 1; c <= counts.length; c++) {
      const ch = await layer.loadChapter({ lang: "es", book, chapter: c });
      assert.equal(ch.status, STATUS.READY, `${book} ${c}`);
      assert.equal(ch.key, `${book}.${c}`);
      const lastVerse = Math.max(...ch.verses.map((v) => v.end));
      assert.equal(lastVerse, counts[c - 1], `${book} ${c}: último versículo`);
      chapters += 1;
    }
  }
  assert.equal(chapters, 1189);
});

test("missing_lang_is_unavailable_not_fallback", async () => {
  const layer = createDataLayer({ source: diskSource() });
  const missing = await layer.loadChapter({ lang: "xx", book: "ROM", chapter: 1 });
  assert.equal(missing.status, STATUS.UNAVAILABLE);
  assert.deepEqual(missing.verses, []);
  const beyond = await layer.loadChapter({ lang: "es", book: "ROM", chapter: 17 });
  assert.equal(beyond.status, STATUS.UNAVAILABLE);
  const injected = await layer.loadChapter({ lang: "../x", book: "ROM", chapter: 1 });
  assert.equal(injected.status, STATUS.UNAVAILABLE);
  assert.equal(await layer.loadBytes("data/../../secret"), null);
});

test("stale_navigation_is_discarded", async () => {
  const baseSource = diskSource();
  let callIdx = 0;
  const staggeredSource = {
    ...baseSource,
    async getRangeBytes(rel, s, e) {
      callIdx += 1;
      if (callIdx === 1) await new Promise((r) => setTimeout(r, 60));
      return baseSource.getRangeBytes(rel, s, e);
    },
  };
  const layer = createDataLayer({ source: staggeredSource });
  const first = layer.navigate({ lang: "es", book: "GEN", chapter: 1 });
  const second = layer.navigate({ lang: "es", book: "ROM", chapter: 1 });
  const [r1, r2] = await Promise.all([first.result, second.result]);
  assert.equal(first.isCurrent(), false);
  assert.equal(second.isCurrent(), true);
  assert.equal(r1.key, "GEN.1");
  assert.equal(r2.key, "ROM.1");
});

test("matrix_chapter_has_columns_rows_and_attribution", async () => {
  const layer = createDataLayer({ source: diskSource() });
  const m = await layer.loadChapterMatrix("ROM", 1);
  assert.equal(m.status, STATUS.READY);
  assert.equal(m.columns[0], "verse");
  assert.equal(m.rows[0][0], 1);
  assert.match(m.rows[0][1], /Παῦλος/);
  assert.match(m.attribution, /CC BY 4\.0/);
});

test("zero_node_fs_tokens_in_module", () => {
  const src = fs.readFileSync(path.join(here, "data_layer.js"), "utf8");
  for (const token of ["node:fs", "process.versions", "readFileSync", "require(", "getBuiltinModule"]) {
    assert.ok(!src.includes(token), `data_layer.js contiene ${token}`);
  }
});

test("runs_with_process_undefined", () => {
  const esPackPath = resolveDiskPath("packs/es.ekpack");
  const wasmManifestPath = path.join(webDir, "wasm/wasm_manifest.json");
  const playerWasmPath = path.join(webDir, "wasm/ekovoz_player_wasm.wasm");
  const out = runWithoutProcess(
    path.join(here, "data_layer.js"),
    `async (m) => {
      const nodeFs = await import("node:fs");
      const diskAdapter = {
        async getJson(rel) {
          if (rel === "wasm/wasm_manifest.json") {
            return JSON.parse(nodeFs.readFileSync(${JSON.stringify(wasmManifestPath)}, "utf8"));
          }
          return null;
        },
        async getBytes(rel) {
          if (rel === "packs/es.ekpack" || rel === "data/packs/es.ekpack") return new Uint8Array(nodeFs.readFileSync(${JSON.stringify(esPackPath)}));
          if (rel === "wasm/ekovoz_player_wasm.wasm") return new Uint8Array(nodeFs.readFileSync(${JSON.stringify(playerWasmPath)}));
          return null;
        },
      };
      const layer = m.createDataLayer({ source: diskAdapter });
      const ch = await layer.loadChapter({ lang: "es", book: "ROM", chapter: 1 });
      return { status: ch.status, key: ch.key, first: ch.verses[0].text.slice(0, 40) };
    }`
  );
  assert.equal(out.processType, "undefined");
  assert.equal(out.result.status, "ready");
  assert.equal(out.result.key, "ROM.1");
  assert.match(out.result.first, /Pablo/i);
});

test("all_6_verified_registers_including_grc_load_rom_1_with_sovereign_tier", async () => {
  const layer = createDataLayer({ source: diskSource() });
  const catalog = await layer.loadCatalog();
  const codes = catalog.languages.map((l) => l.code);
  assert.deepEqual(codes, [
    "es",
    "es-1909",
    "en",
    "stp",
    "he",
    "grc",
  ]);
  for (const code of codes) {
    const ch = await layer.loadChapter({ lang: code, book: "ROM", chapter: 1 });
    assert.equal(ch.status, STATUS.READY, `ROM 1 en ${code}`);
    assert.ok(ch.verses.length >= 25, `ROM 1 en ${code} tiene ${ch.verses.length} versículos`);
    const expectedTier =
      code === "he" || code === "grc"
        ? "tier0_autograph_witness"
        : code === "stp"
          ? "tier2_nt_human_ot_synthesized"
          : "tier1_canonical_human_66";
    assert.equal(ch.provenance.sovereign_tier, expectedTier, `sovereign_tier en ${code}`);
  }
});

test("tier4_unavailable_lang_renders_gmis_4line_scaffold_from_matrix_shard", async () => {
  const { createMostradorController } = await import("../../web/mostrador.js");
  const elements = new Map();
  const makeEl = (id) => ({
    id,
    innerHTML: "",
    textContent: "",
    value: "",
    hidden: true,
    attrs: {},
    setAttribute(k, v) {
      this.attrs[k] = String(v);
    },
    getAttribute(k) {
      return this.attrs[k] ?? null;
    },
  });
  for (const id of [
    "bibleVerseViewport",
    "bibleSovereignSection",
    "epistemicStatusSeal",
    "btnOpenCompass",
  ]) {
    elements.set(id, makeEl(id));
  }
  const fakeDoc = {
    getElementById(id) {
      return elements.get(id) || null;
    },
  };
  const layer = createDataLayer({ source: diskSource() });
  const ctrl = createMostradorController({
    doc: fakeDoc,
    dataLayer: layer,
    lang: "kgv",
    book: "GEN",
    chapter: 1,
    verse: 1,
  });
  const navRes = await ctrl.navigate({ lang: "kgv", book: "GEN", chapter: 1, verse: 1 }, fakeDoc);
  assert.equal(navRes.status, STATUS.UNAVAILABLE);
  const vp = elements.get("bibleVerseViewport");
  assert.equal(vp.getAttribute("data-status"), "unavailable");
  assert.match(vp.innerHTML, /mostrador-status-unavailable/);
  assert.match(vp.innerHTML, /data-gmis-scaffold="true"/);
  assert.match(vp.innerHTML, /data-gmis-line="1"/);
  assert.match(vp.innerHTML, /data-gmis-line="4"/);
});

test("loads_nsm_realia_lexicon_celf250_region_shards_merkle_and_evangelios_corpus", async () => {
  const layer = createDataLayer({ source: diskSource(), cacheLimit: 64 });

  const nsmLex = await layer.loadNsmRealiaLexicon();
  assert.ok(nsmLex, "nsm_realia_lexicon.json must load");
  assert.equal(Array.isArray(nsmLex.metrology_units) && nsmLex.metrology_units.length, 24);
  assert.ok(Array.isArray(nsmLex.biblical_realia) && nsmLex.biblical_realia.length >= 1800);

  const ladder = await layer.loadElicitationLadder250();
  assert.ok(ladder, "elicitation_ladder_250.json must load");
  const items = Array.isArray(ladder) ? ladder : ladder.items || ladder.ladder || [];
  assert.equal(items.length, 250, "CELF-250 ladder must contain 250 diagnostic items");

  const reg1 = await layer.loadRegionShard(1);
  assert.ok(reg1 && reg1.macro_region_id === 1);
  assert.equal(await layer.loadRegionShard(99), null);

  const allRegions = await layer.loadAllRegionShards();
  assert.equal(allRegions.length, 12);

  const merkle = await layer.loadMerkleRoot();
  assert.ok(merkle && /^[0-9a-f]{64}$/.test(merkle.merkleRootHex));

  const evPlan = await layer.loadEvangeliosV2Plan();
  assert.ok(evPlan && evPlan.total_encounters === 104);
  assert.equal(evPlan.total_canonical_verses, 3779);
  const evGuarda = await layer.loadEvangeliosV2Guarda();
  assert.ok(evGuarda && evGuarda.locales?.es?.r);
  const evArchive = await layer.loadEvangeliosV2ArchiveIndex();
  assert.ok(evArchive && typeof evArchive === "object");
  const evSymbols = await layer.loadEvangeliosV2SymbolDefs();
  assert.match(String(evSymbols || ""), /<symbol/);
});

test("round25_loads_all_6_compiled_rust_artifacts_and_enforces_fail_closed_wasm_sha256", async () => {
  const layer = createDataLayer({ source: diskSource(), cacheLimit: 64 });

  const rosetta = await layer.loadPhilologyRosettaIndex();
  assert.ok(rosetta, "philology_rosetta_index.json must load");
  assert.ok(Array.isArray(rosetta.versification_eng_org) && rosetta.versification_eng_org.length >= 265);
  assert.ok(Array.isArray(rosetta.ketiv_qere_residuals) && rosetta.ketiv_qere_residuals.length >= 4);

  const pericopes = await layer.loadPericopesAndGlosses();
  assert.ok(pericopes, "pericopes_and_glosses.json must load");
  assert.equal(pericopes.evangelios_macro_threads, undefined, "V1 evangelios_macro_threads purged");
  assert.equal(Object.keys(pericopes.felices_12_dichas || {}).length, 12);

  const diachronic = await layer.loadDiachronicRegisterAudit();
  assert.ok(diachronic, "diachronic_register_es.json must load");
  assert.ok(Array.isArray(diachronic.intergenerational_core_rules) && diachronic.intergenerational_core_rules.length >= 250);

  const profiles = await layer.loadEditorialProfiles();
  assert.ok(profiles, "editorial_profiles.json must load");
  assert.equal(profiles.print_profiles_14.length, 14);
  assert.equal(profiles.branch_profiles_12.length, 12);
  assert.equal(profiles.canonical_80_blocks_catalog.length, 80);

  const workshop = await layer.loadFieldWorkshopData();
  assert.ok(workshop, "field_workshop_stp.json must load");
  assert.equal(workshop.stp_ot_lexicon_600.length, 600);
  assert.equal(workshop.canonical_5_ot_translation_waves.length, 5);
  assert.equal(await layer.loadFieldWorkshopData("fr"), null, "loadFieldWorkshopData('fr') must query field_workshop_fr.json without aliasing to stp");

  const navWithMatrix = await layer.navigate({ lang: "es", book: "ROM", chapter: 1 });
  assert.equal(navWithMatrix.status, STATUS.READY);
  assert.ok(navWithMatrix.matrix && Array.isArray(navWithMatrix.matrix.rows) && navWithMatrix.matrix.rows.length > 0, "dataLayer.navigate must attach matrix rows in O(1)");

  const playerWasm = await layer.loadWasmModule("ekovoz_player_wasm");
  assert.equal(playerWasm.status, STATUS.READY);
  assert.equal(typeof playerWasm.exports.ekovoz_wasm_abi_version, "function");
  assert.ok(playerWasm.exports.ekovoz_wasm_abi_version() >= 25);
  assert.ok(playerWasm.exports.memory instanceof WebAssembly.Memory, "D1-C+: ekovoz_player_wasm must export linear memory");
  const playerWasmBytes = fs.statSync(path.join(webDir, "wasm", "ekovoz_player_wasm.wasm")).size;
  assert.ok(playerWasmBytes <= 52000, `SLICE-PM-11: ekovoz_player_wasm.wasm (${playerWasmBytes} B) must stay <= 52,000 B`);
  assert.equal(playerWasm.exports.verify_audio_frame_crc16_in_place, undefined, "DEB-HIG15-04: audio legacy WASM export debe estar detrás de feature legacy-audio");
  const missingQr = await layer.loadWasmModule("qr_stream_receiver_wasm");
  assert.equal(missingQr.status, STATUS.UNAVAILABLE, "DEB-HIG15-01: qr_stream_receiver_wasm purgado del mostrador web");

  // Tampered WASM byte must fail closed with WASM_SHA256_MISMATCH
  const tamperedSource = {
    ...diskSource(),
    async getBytes(rel) {
      const orig = await diskSource().getBytes(rel);
      if (!orig) return null;
      const copy = new Uint8Array(orig);
      copy[copy.length - 1] ^= 0xff;
      return copy;
    },
  };
  const tamperedLayer = createDataLayer({ source: tamperedSource });
  const wasmTampered = await tamperedLayer.loadWasmModule("ekovoz_player_wasm");
  assert.equal(wasmTampered.status, STATUS.UNAVAILABLE);
  assert.equal(wasmTampered.reason, "WASM_SHA256_MISMATCH");
});

test("d1_a_plus_artifact_projection_schema_and_localized_book_meta_nsm_subtitle", async () => {
  const layer = createDataLayer({ source: diskSource() });
  assert.ok(Array.isArray(ARTIFACT_PROJECTION_SCHEMA) && ARTIFACT_PROJECTION_SCHEMA.length >= 6);

  const bookNamesEs = await layer.loadBookNames("es");
  assert.ok(bookNamesEs && Array.isArray(bookNamesEs.books) && bookNamesEs.books.length === 66);
  const exoMeta = resolveLocalizedBookMeta(bookNamesEs, "EXO");
  assert.equal(exoMeta.code, "EXO");
  assert.equal(exoMeta.name, "Éxodo");
  assert.ok(exoMeta.nsmSubtitle.length > 10, "D5-A+: Éxodo debe exponer nsm_subtitle desde book_names/es.json");

  const closureFail = verifyArtifactProjectionClosure({
    htmlSource: '<div id="bibleEasyDrawer"></div>',
    domBindings: [{ selector: "#toggleGhostA4" }],
    controllerCorpus: "cultural_glosses",
  });
  assert.equal(closureFail.ok, false);
  assert.ok(closureFail.missingDomIds.includes("#toggleGhostA4"));
  assert.ok(closureFail.unprojectedKeys.some((k) => k.includes("stp_vso_classifier_phrase")));
});

test("R45_SLICE_177_bible_constants_and_annotation_blind_calibration_reports", async () => {
  const mod = await import("../../web/mostrador/data_layer.js");
  assert.ok(mod.BIBLE_CONSTANTS, "ORPHAN-R45-01: BIBLE_CONSTANTS must be re-exported from data_layer.js");
  assert.equal(mod.BIBLE_CONSTANTS.CANONICAL_VERSES_COUNT, 31102);
  assert.equal(mod.BIBLE_CONSTANTS.CANONICAL_BLOCKS_COUNT, 80);
  assert.equal(mod.BIBLE_CONSTANTS.MATRIX_COLUMNS_COUNT, 15);

  const layer = createDataLayer({ source: diskSource() });
  assert.equal(layer.bibleConstants, mod.BIBLE_CONSTANTS);
  const annReport = await layer.loadAnnotationIndexReport();
  assert.ok(annReport && annReport.totals);
  assert.ok(annReport.totals.ot_tokens + annReport.totals.nt_tokens >= 444363);
  assert.equal(annReport.sources.length, 14);
  assert.equal(Object.keys(annReport.residuals_by_kind).length, 5);

  const blindRows = await layer.loadBlindCalibrationReport();
  assert.ok(Array.isArray(blindRows) && blindRows.length === 48, "12 languages x 4 books = 48 rows");
  assert.equal(ARTIFACT_PROJECTION_SCHEMA.length, 14);
});


test("SLICE_V2_15_webcrypto_ed25519_real_rfc8032_and_1bit_flip_rejection", async () => {
  const { SOVEREIGN_ED25519_PUBLIC_KEY_HEX, verifyEd25519ManifestSignature, verifyEd25519ManifestSignatureWebCrypto } = await import("../../web/mostrador/data_layer_wasm_codecs.js");
  const { STORED_ECO_PACKS, commitVerifiedPackToIndexedDb } = await import("../../web/mostrador/offline_mesh.js");
  const { computeEcoPackCrc32Hex } = await import("../../web/mostrador/ekpack_binary_codec.js");

  // 1. Vector oficial RFC 8032 §7.1 TEST 1
  const tv1Pk = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
  const tv1Sig =
    "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b";
  assert.equal(verifyEd25519ManifestSignature(new Uint8Array(0), tv1Sig, tv1Pk), true);
  assert.equal(await verifyEd25519ManifestSignatureWebCrypto(new Uint8Array(0), tv1Sig, tv1Pk), true);

  // 2. Vector legacy dev retirado rechazado contra pin público de release, validado solo contra su clave explícita (OBS-TEST-V2LE-01)
  const legacyDevPkHex = "5f7a02cab91d9022730752855ea280e6d8a6a6e18ac3724dd65c20583a327720";
  assert.notEqual(SOVEREIGN_ED25519_PUBLIC_KEY_HEX, legacyDevPkHex);
  const msg = "EKOVOZ_EKPACK_V1:es:bootstrap:bootstrap";
  const validSig =
    "694458dbe862c543e6e7723bcf2c185ffe91675853b31bd3b7a9c373f9971a161fc5b759856b72479b8ab2f20627020d7a8c46f624dfbe01bb0a8aa9a4c62d0c";
  assert.equal(
    await verifyEd25519ManifestSignatureWebCrypto(msg, validSig, SOVEREIGN_ED25519_PUBLIC_KEY_HEX),
    false,
    "Retired dev signature must NEVER verify against pinned release key",
  );
  assert.equal(
    await verifyEd25519ManifestSignatureWebCrypto(msg, validSig, legacyDevPkHex),
    true,
  );

  // Alterar 1 solo bit del payload
  const msgBytes = new TextEncoder().encode(msg);
  msgBytes[0] ^= 0x01;
  assert.equal(
    verifyEd25519ManifestSignature(msgBytes, validSig, legacyDevPkHex),
    false,
    "1-bit payload flip must fail sync RFC 8032 Ed25519",
  );
  assert.equal(
    await verifyEd25519ManifestSignatureWebCrypto(msgBytes, validSig, legacyDevPkHex),
    false,
    "1-bit payload flip must fail WebCrypto Ed25519",
  );

  // Alterar 1 solo bit de la firma de 64 B (primer nibble 6 -> 7)
  const flippedSig = `7${validSig.slice(1)}`;
  assert.equal(
    verifyEd25519ManifestSignature(msg, flippedSig, SOVEREIGN_ED25519_PUBLIC_KEY_HEX),
    false,
    "1-bit signature flip must fail sync RFC 8032 Ed25519",
  );
  assert.equal(
    await verifyEd25519ManifestSignatureWebCrypto(msg, flippedSig, SOVEREIGN_ED25519_PUBLIC_KEY_HEX),
    false,
    "1-bit signature flip must fail WebCrypto Ed25519",
  );

  // Rechazo de regex hex arbitrario de 64 B que antes pasaba por accidente
  assert.equal(
    verifyEd25519ManifestSignature(msg, "aa".repeat(64), SOVEREIGN_ED25519_PUBLIC_KEY_HEX),
    false,
    "Arbitrary 128-hex string must never pass as Ed25519",
  );

  // Pre-commit IndexedDB debe bloquear escritura ante firma EV3 alterada en envelope
  const realEsBytesForTamper = new Uint8Array(
    fs.readFileSync(resolveDiskPath("packs/es.ekpack")),
  );
  const f0OffTamper = new DataView(realEsBytesForTamper.buffer, 12, 4).getUint32(0, true);
  const tamperedEsSig = realEsBytesForTamper.slice();
  tamperedEsSig[f0OffTamper + 107] ^= 0x01;
  STORED_ECO_PACKS.delete("es");
  await assert.rejects(
    () =>
      commitVerifiedPackToIndexedDb({
        lang: "es",
        packBytes: tamperedEsSig,
        expectedCrc32: computeEcoPackCrc32Hex(tamperedEsSig),
      }),
    /Ed25519 RFC 8032 signature invalid/,
  );
  assert.equal(STORED_ECO_PACKS.has("es"), false);
});

test("SLICE_V2_15_ekpack_http206_range_hydrates_single_book_without_loose_json", async () => {
  const ekpackPath = resolveDiskPath("packs/es.ekpack");
  assert.ok(fs.existsSync(ekpackPath), "packs/es.ekpack must exist after build-web-data");
  const fullStat = fs.statSync(ekpackPath);
  let totalRangeBytesRead = 0;

  // Fuente que NO sirve `data/text/es/ROM.json`, forzando el carril HTTP 206 Range `.ekpack`
  const rangeOnlySource = {
    async getJson(rel) {
      if (rel.startsWith("data/text/") || rel.startsWith("data/matrix/")) return null;
      return diskSource().getJson(rel);
    },
    async getBytes(rel) {
      if (rel.startsWith("wasm/")) return diskSource().getBytes(rel);
      return null;
    },
    async getRangeBytes(rel, startByte, endByteInclusive) {
      const file = resolveDiskPath(rel);
      if (!fs.existsSync(file)) return null;
      const fd = fs.openSync(file, "r");
      try {
        const clampedEnd = Math.min(fs.fstatSync(fd).size - 1, endByteInclusive);
        if (startByte > clampedEnd) return null;
        const len = clampedEnd - startByte + 1;
        const buf = Buffer.allocUnsafe(len);
        fs.readSync(fd, buf, 0, len, startByte);
        totalRangeBytesRead += len;
        return new Uint8Array(buf.buffer, buf.byteOffset, buf.byteLength);
      } finally {
        fs.closeSync(fd);
      }
    },
  };

  const layer = createDataLayer({ source: rangeOnlySource });
  const ch = await layer.loadChapter({ lang: "es", book: "ROM", chapter: 1 });
  assert.equal(ch.status, STATUS.READY);
  assert.equal(ch.key, "ROM.1");
  assert.match(ch.verses[0].text, /Pablo/i);
  assert.equal(ch.provenance.source, "ekpack_http206_range");
  assert.equal(ch.provenance.ed25519_verified, true);
  assert.ok(
    totalRangeBytesRead < fullStat.size / 3,
    `HTTP 206 Range must transfer only Frame 0 + Frame <ROM> (${totalRangeBytesRead} B << ${fullStat.size} B)`,
  );
});

test("SLICE_V2R_04_dom_projection_contracts_reexported_1_to_1_from_data_layer", async () => {
  const contractsMod = await import("../../web/mostrador/surface_contracts.js");
  const dataLayerMod = await import("../../web/mostrador/data_layer.js");
  assert.strictEqual(contractsMod.MOSTRADOR_DOM_SCOPE_CONTRACTS, dataLayerMod.MOSTRADOR_DOM_SCOPE_CONTRACTS);
  assert.strictEqual(contractsMod.ARTIFACT_PROJECTION_SCHEMA, dataLayerMod.ARTIFACT_PROJECTION_SCHEMA);
  assert.strictEqual(contractsMod.verifyVplDomScopeContainment, dataLayerMod.verifyVplDomScopeContainment);
  assert.strictEqual(contractsMod.verifyArtifactProjectionClosure, dataLayerMod.verifyArtifactProjectionClosure);
  const indexHtml = fs.readFileSync(path.join(webDir, "index.html"), "utf8");
  const vpl = contractsMod.verifyVplDomScopeContainment(indexHtml);
  assert.equal(vpl.ok, true, JSON.stringify(vpl.violations));
});

test("SLICE_V2R_10_primary_ekpack_zstd_frame67_rlz_o1_cacheline_ef_and_matrix_tier0_zero_loose_json", async () => {
  assert.equal(fs.existsSync(path.join(webDir, "data/text")), false, "web/data/text/ must be physically absent");
  assert.equal(fs.existsSync(path.join(webDir, "data/matrix")), false, "web/data/matrix/ must be physically absent");
  assert.equal(fs.existsSync(path.join(webDir, "data/packs/es-1909.ekpack")), false, "es-1909.ekpack must not exist");

  const layer = createDataLayer({ source: diskSource(), cacheLimit: 48 });

  // 1. Frame 67 RLZ (`es-1909`) reconstruye Génesis 1 y Romanos 1 desde `es.ekpack`
  const r1909 = await layer.loadChapter({ lang: "es-1909", book: "GEN", chapter: 1 });
  assert.equal(r1909.status, STATUS.READY);
  assert.equal(r1909.provenance.source, "ekpack_http206_range_frame67_rlz");
  assert.equal(r1909.verses.length, 31);

  // 2. Salto O(1) CachelineEf (`decode_ekpack_verse_in_place`) en español y hebreo sin mojibake
  const v0Es = await layer.loadVerseFromEkpackO1("es", 0);
  assert.equal(v0Es.status, STATUS.READY);
  assert.equal(v0Es.osis, "GEN.1.1");
  assert.match(v0Es.text, /principio/i);

  const v0He = await layer.loadVerseFromEkpackO1("he", 0);
  assert.equal(v0He.status, STATUS.READY);
  assert.equal(v0He.osis, "GEN.1.1");
  assert.ok(!v0He.text.includes("\uFFFD"), "Zero U+FFFD mojibake in MYTE-restored Hebrew");

  // 3. `matrix_tier0.ekpack` HTTP 206 Range con MAT 1:1#1 Βίβλος (G0976) y proclíticos H9003+H7225
  const mat1 = await layer.loadChapterMatrix("MAT", 1);
  assert.equal(mat1.status, STATUS.READY);
  assert.equal(mat1.rows[0][1], "Βίβλος");
  assert.equal(mat1.rows[0][3], "G0976");
  assert.ok(!String(mat1.rows[2][1]).includes("˚"), "Zero critical apparatus sigla in MAT 1:1");

  const gen1 = await layer.loadChapterMatrix("GEN", 1);
  assert.equal(gen1.status, STATUS.READY);
  assert.match(String(gen1.rows[0][3]), /H9003\+H7225/);
  assert.equal(gen1.rows[0].length, 15, "v4 matrix_tier0.ekpack rows must carry all 15 self-describing fields");
  assert.equal(gen1.rows[0][13], 1, "C02 word_pos must be preserved losslessly");
  assert.ok(String(gen1.rows[0][1]).includes("/"), "GEN 1:1#1 surface must carry two-level '/' proclitic segmentation");

  // Medir bytes transferidos en arranque frío HTTP 206 Range para un capítulo de la Matriz (< 95 KB)
  let coldRangeBytes = 0;
  const baseSrc = diskSource();
  const meteredLayer = createDataLayer({
    source: {
      ...baseSrc,
      async getRangeBytes(rel, start, endInclusive) {
        const chunk = await baseSrc.getRangeBytes(rel, start, endInclusive);
        if (chunk && String(rel).includes("matrix_tier0.ekpack")) {
          coldRangeBytes += chunk.byteLength;
        }
        return chunk;
      },
    },
    cacheLimit: 16,
  });
  const coldRom1 = await meteredLayer.loadChapterMatrix("ROM", 1);
  assert.equal(coldRom1.status, STATUS.READY);
  assert.ok(
    coldRom1.rows.length > 0 && coldRangeBytes > 0 && coldRangeBytes < 95_000,
    `D3-V2F: Cold HTTP 206 Range transfer for matrix_tier0.ekpack must be < 95 KB, got ${coldRangeBytes} B`,
  );
});

test("SLICE_V2C_02_data_layer_wasm_codecs_reexported_with_zero_callsite_drift", async () => {
  const codecsMod = await import("../../web/mostrador/data_layer_wasm_codecs.js");
  const dataLayerMod = await import("../../web/mostrador/data_layer.js");
  assert.strictEqual(codecsMod.MATRIX_ROW_COLUMNS, dataLayerMod.MATRIX_ROW_COLUMNS);
  assert.equal(codecsMod.decodeFrameInWasmLinearMemory, undefined, "DEB-HIG15-01: QR frame dead wrapper purged");
  assert.equal(codecsMod.verifyRaptorQBlockInWasmLinearMemory, undefined, "DEB-HIG15-01: RaptorQ dead wrapper purged");
  assert.equal(codecsMod.verifyAudioPcmCrc16InWasmLinearMemory, undefined, "DEB-HIG15-04: audio CRC dead wrapper purged");
  assert.strictEqual(codecsMod.computeProsodyAndSyllableAlignmentInWasm, dataLayerMod.computeProsodyAndSyllableAlignmentInWasm);
  assert.strictEqual(codecsMod.resolveLocalizedBookMeta, dataLayerMod.resolveLocalizedBookMeta);
  assert.strictEqual(codecsMod.projectNsmRealiaLexicon3NF, dataLayerMod.projectNsmRealiaLexicon3NF);
  assert.strictEqual(codecsMod.sha256HexFromBytes, dataLayerMod.sha256HexFromBytes);
  assert.equal(
    codecsMod.sha256HexFromBytes(new TextEncoder().encode("abc")),
    "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
  );
  // Verifica empaquetado de entradas largas (>= 255 B, ej. diccionario Zstd compartido) y cortas
  const longDict = new Uint8Array(512);
  longDict.fill(0x5a);
  const packed = codecsMod.packFsstSymbolTableBytes([new Uint8Array([1, 2, 3]), longDict]);
  assert.equal(packed[0], 2);
  assert.equal(packed[2], 3);
  assert.equal(packed[6], 0xff);
  assert.equal(packed[7] | (packed[8] << 8), 512);
});

test("SLICE_EKO_V2G_09_12_same_origin_packs_mount_and_vault_v2_virtual_http206_zero_network", async () => {
  const offlineMod = await import("../../web/mostrador/offline_mesh.js");
  const esPath = resolveDiskPath("packs/es.ekpack");
  assert.equal(fs.existsSync(esPath), true);
  const realEsBytes = new Uint8Array(fs.readFileSync(esPath));

  let networkRangeHits = 0;
  const strictZeroNetSource = {
    isFetchNetworkSource: true,
    async getJson(rel) {
      if (rel.startsWith("wasm/") || rel === "downloads_manifest.json") {
        return diskSource().getJson(rel);
      }
      return null;
    },
    async getBytes(rel) {
      if (rel.startsWith("wasm/")) {
        return diskSource().getBytes(rel);
      }
      networkRangeHits += 1;
      return null;
    },
    async getRangeBytes(_rel, _s, _e) {
      networkRangeHits += 1;
      return null;
    },
  };

  const idbStore = new Map();
  const prevIdb = globalThis.indexedDB;
  globalThis.indexedDB = {
    open() {
      const req = {};
      queueMicrotask(() => {
        req.result = {
          objectStoreNames: { contains: () => true },
          transaction() {
            const tx = {
              oncomplete: null,
              onerror: null,
              onabort: null,
              objectStore() {
                return {
                  put(rec) {
                    const pReq = {};
                    idbStore.set(rec.lang || rec.fontKey, rec);
                    queueMicrotask(() => {
                      pReq.onsuccess && pReq.onsuccess();
                      queueMicrotask(() => tx.oncomplete && tx.oncomplete());
                    });
                    return pReq;
                  },
                  get(k) {
                    const gReq = { result: idbStore.get(k) || null };
                    queueMicrotask(() => gReq.onsuccess && gReq.onsuccess());
                    return gReq;
                  },
                  getAll() {
                    const aReq = { result: Array.from(idbStore.values()) };
                    queueMicrotask(() => aReq.onsuccess && aReq.onsuccess());
                    return aReq;
                  },
                };
              },
            };
            return tx;
          },
        };
        if (req.onsuccess) req.onsuccess();
      });
      return req;
    },
  };

  try {
    offlineMod.STORED_ECO_PACKS.clear();
    const committed = await offlineMod.commitVerifiedPackToIndexedDb({
      lang: "es",
      packBytes: realEsBytes,
      expectedCrc32: offlineMod.computeEcoPackCrc32Hex(realEsBytes),
    });
    assert.equal(committed.persistedInIdb, true);
    assert.equal(committed.isBinaryEkpack, true);
    assert.ok(committed.byteLen > 100_000);

    const vaultedLayer = createDataLayer({ source: strictZeroNetSource });
    const romCh = await vaultedLayer.loadChapter({ lang: "es", book: "ROM", chapter: 1 });
    assert.equal(romCh.status, STATUS.READY);
    assert.match(romCh.verses[0].text, /Pablo/i);
    assert.equal(
      networkRangeHits,
      0,
      "D3-V2G: data_layer.js must serve vaulted .ekpack via Blob.slice virtual HTTP 206 with 0 network Range hits",
    );
  } finally {
    offlineMod.STORED_ECO_PACKS.clear();
    globalThis.indexedDB = prevIdb;
  }
});

test("SLICE_EKO_V2LD_05_grc_96kb_single_probe_and_http200_slice_zero_heap_retention", async () => {
  const realGrcBytes = new Uint8Array(
    fs.readFileSync(resolveDiskPath("packs/grc.ekpack")),
  );
  let grcRangeCalls = 0;
  const maxChunkSeen = [];
  const grcSource = {
    async getJson(rel) {
      if (rel === "wasm/wasm_manifest.json") {
        return diskSource().getJson(rel);
      }
      if (rel === "data/offline_packs_catalog.json") {
        return {
          available_pack_langs: ["grc"],
          pack_mounts: [{ base_url: "packs" }],
        };
      }
      return null;
    },
    async getBytes(rel) {
      if (rel.startsWith("wasm/")) return diskSource().getBytes(rel);
      return null;
    },
    async getRangeBytes(rel, s, e) {
      if (rel === "packs/grc.ekpack" || rel === "data/packs/grc.ekpack") {
        grcRangeCalls += 1;
        const chunk = realGrcBytes.slice(s, Math.min(realGrcBytes.byteLength, e + 1));
        maxChunkSeen.push(chunk.byteLength);
        return chunk;
      }
      return null;
    },
    async getText() {
      return null;
    },
  };
  const layer = createDataLayer({ source: grcSource, cacheLimit: 8 });
  const jhn1 = await layer.loadBookText("grc", "JHN");
  assert.ok(jhn1 && jhn1.status === STATUS.READY && jhn1.data?.chapters, "grc book must load cleanly");
  assert.equal(grcRangeCalls, 2, "Expected 1 header probe (<= 96 KiB) + 1 JHN frame read");
  assert.ok(maxChunkSeen[0] <= 98_304, `Initial probe must be <= 98304 B, got ${maxChunkSeen[0]}`);

  const { createFetchSource } = await import("../../web/mostrador/data_layer.js");
  const fullPayload = new Uint8Array(4096);
  fullPayload.fill(0x5a);
  const fetchSrc = createFetchSource({
    async fetchImpl() {
      return {
        ok: true,
        status: 200,
        headers: new Headers(),
        async arrayBuffer() {
          return fullPayload.buffer.slice(0);
        },
      };
    },
  });
  const sliced = await fetchSrc.getRangeBytes("packs/es.ekpack", 16, 47);
  assert.equal(sliced.byteLength, 32);
  assert.equal(sliced.buffer.byteLength, 32, "HTTP 200 fallback must slice instead of retaining full buffer");

  const badRangeSrc = createFetchSource({
    async fetchImpl() {
      return {
        ok: true,
        status: 206,
        headers: new Headers({ "Content-Range": "bytes 0-3/999" }),
        async arrayBuffer() {
          return new Uint8Array(16).buffer;
        },
      };
    },
  });
  assert.equal(await badRangeSrc.getRangeBytes("packs/es.ekpack", 0, 15), null);
});

function buildFakeRawZstdFrame(payloadBytes) {
  const n = payloadBytes.byteLength;
  const blkHdr = (n << 3) | 1;
  const out = new Uint8Array(4 + 2 + 3 + n);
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

test("SLICE_EKO_V2J_13_fail_closed_meta_zstd_matrix_pinning_tier3_bits_and_load_assets", async () => {
  const baseSource = diskSource();
  const layer = createDataLayer({ source: baseSource, cacheLimit: 48 });

  // 1. loadBytes allows assets/* & mostrador/* while blocking path traversal; loadJson validates JSON routes
  const ttfBytes = await layer.loadBytes("assets/fonts/CharisSIL-Regular.ttf");
  assert.ok(ttfBytes instanceof Uint8Array && ttfBytes.byteLength > 1000, "loadBytes must load assets/fonts/CharisSIL-Regular.ttf");
  const catalogJson = await layer.loadJson("data/catalog.json");
  assert.ok(catalogJson && Array.isArray(catalogJson.tier3_portion_languages));
  assert.equal(await layer.loadJson("../package.json"), null);

  // 2. Tier 3 portion pack (arp LUK) exposes book_epistemic_tiers & classifies as tier_3_portion_ladder
  const arpLuk = await layer.loadBookFromEkpackRange("arp", "LUK");
  assert.equal(arpLuk.status, STATUS.READY);
  assert.equal(arpLuk.provenance.sovereign_tier, "tier_3_portion_ladder");
  assert.ok(Array.isArray(arpLuk.provenance.book_epistemic_tiers));
  assert.equal(arpLuk.provenance.book_epistemic_tiers.length, 17);

  // 3. Tampering a single byte inside meta_zstd inside es.ekpack fails closed pre-Zstd (EV3\x01)
  const realEsBytes = new Uint8Array(fs.readFileSync(resolveDiskPath("packs/es.ekpack")));
  const tamperedEs = new Uint8Array(realEsBytes);
  const f0Off = new DataView(tamperedEs.buffer).getUint32(12, true);
  const f0Base = f0Off + (tamperedEs[f0Off] === 0x45 ? 171 : 0);
  const actualF0Len = new DataView(tamperedEs.buffer).getUint32(f0Base, true);
  const symZstdLen = new DataView(tamperedEs.buffer).getUint32(f0Base + 4 + actualF0Len, true);
  const metaPos = f0Base + 8 + actualF0Len + symZstdLen;
  tamperedEs[metaPos + 6] ^= 0xff;
  const metaTamperSource = {
    getJson: (rel) => baseSource.getJson(rel),
    getBytes: (rel) => (rel.endsWith("es.ekpack") ? tamperedEs : baseSource.getBytes(rel)),
    getRangeBytes: (rel, s, e) => (rel.endsWith("es.ekpack") ? tamperedEs.subarray(s, Math.min(tamperedEs.byteLength, e + 1)) : baseSource.getRangeBytes(rel, s, e)),
  };
  const tamperLayer = createDataLayer({ source: metaTamperSource, cacheLimit: 16 });
  const tamperRes = await tamperLayer.loadBookFromEkpackRange("es", "GEN");
  assert.equal(tamperRes.status, STATUS.UNAVAILABLE);
  assert.match(tamperRes.reason, /EKPACK_ED25519_PRE_ZSTD_REJECTED|EKPACK_META_ZSTD_INVALID/);

  // 4. Unpinned Ed25519 key on matrix_tier0.ekpack fails closed
  const fakeMatrixHdr = new TextEncoder().encode(
    JSON.stringify({
      content_digest_sha256_hex: "00".repeat(32),
      merkle_root_sha256_hex: "11".repeat(32),
      ed25519_public_key_hex: "aa".repeat(32),
      ed25519_signature_hex: "bb".repeat(64),
      books: [["GEN", 512, 64, 64]],
    }),
  );
  const f0Frame = buildFakeRawZstdFrame(fakeMatrixHdr);
  const fakeMatrixPack = new Uint8Array(32 + 4 + f0Frame.byteLength);
  const mdv = new DataView(fakeMatrixPack.buffer);
  mdv.setUint32(0, 0x8f92eab1, true); // EKPACK_SEEKABLE_MAGIC
  mdv.setUint16(4, 1, true); // version = 1
  fakeMatrixPack[6] = 2; // codec_id = 2 (Zstd)
  mdv.setUint32(12, 32, true); // frame0Offset = 32
  mdv.setUint32(16, 4 + f0Frame.byteLength, true); // frame0ByteLen
  mdv.setBigUint64(24, BigInt(fakeMatrixPack.byteLength), true);
  mdv.setUint32(32, f0Frame.byteLength, true);
  fakeMatrixPack.set(f0Frame, 36);
  const unpinnedMatrixSource = {
    async getJson(rel) {
      return baseSource.getJson(rel);
    },
    async getBytes(rel) {
      if (rel === "data/packs/matrix_tier0.ekpack") return fakeMatrixPack;
      return baseSource.getBytes(rel);
    },
    async getRangeBytes(rel, s, e) {
      if (rel === "data/packs/matrix_tier0.ekpack") {
        return fakeMatrixPack.subarray(s, Math.min(fakeMatrixPack.byteLength, e + 1));
      }
      return baseSource.getRangeBytes(rel, s, e);
    },
  };
  const matrixTamperLayer = createDataLayer({ source: unpinnedMatrixSource, cacheLimit: 16 });
  const matrixTamperRes = await matrixTamperLayer.loadChapterMatrix("GEN", 1);
  assert.equal(matrixTamperRes.status, STATUS.UNAVAILABLE);
  assert.equal(matrixTamperRes.reason, "MATRIX_EKPACK_ED25519_INVALID");
});

test("SLICE_EKO_V2LC_A16_bible_constants_ssot_and_pure_epistemic_book_count_arp_to_es", async () => {
  const { BIBLE_CONSTANTS } = await import("../../web/bible_constants.js");
  const { parseEkpackContainerJs } = await import("../../web/mostrador/ekpack_binary_codec.js");
  const { isBookHumanVerifiedByEpistemicTier } = await import("../../web/mostrador/bridge_and_chapter.js");
  const { resolveVerifiedBookCount } = await import("../../web/mostrador/chapter_viewport_and_bridge.js");

  assert.equal(BIBLE_CONSTANTS.MATRIX_COLUMNS_COUNT, 15);
  assert.equal(BIBLE_CONSTANTS.MATRIX_TIER0_DESCRIPTORS_COUNT, 15);
  assert.equal(BIBLE_CONSTANTS.SOVEREIGN_SCRIPTS_ISO15924, 31);
  assert.equal(BIBLE_CONSTANTS.SOVEREIGN_FONTS_COUNT, 34);
  assert.equal(BIBLE_CONSTANTS.MAX_EV3_CONTROL_FRAME_DECOMPRESSED_BYTES, 1024 * 1024);

  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(webDir, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;
  const arpHdr = parseEkpackContainerJs(new Uint8Array(fs.readFileSync(resolveDiskPath("packs/arp.ekpack"))), playerExports);
  const esHdr = parseEkpackContainerJs(new Uint8Array(fs.readFileSync(resolveDiskPath("packs/es.ekpack"))), playerExports);
  assert.equal(arpHdr.book_epistemic_tiers.length, 17);
  assert.equal(esHdr.book_epistemic_tiers.length, 17);
  assert.equal(arpHdr.books.length, 1);
  assert.equal(esHdr.books.length, 66);

  const arpNav = { lang: "arp", provenance: { book_epistemic_tiers: arpHdr.book_epistemic_tiers } };
  const esNav = { lang: "es", provenance: { book_epistemic_tiers: esHdr.book_epistemic_tiers } };
  assert.equal(isBookHumanVerifiedByEpistemicTier("LUK", arpNav), true);
  assert.equal(isBookHumanVerifiedByEpistemicTier("GEN", arpNav), false);
  assert.equal(isBookHumanVerifiedByEpistemicTier("GEN", esNav), true);
  assert.equal(resolveVerifiedBookCount({ lastNavResult: arpNav }), 1);
  assert.equal(resolveVerifiedBookCount({ lastNavResult: esNav }), 66);
  const { compareUbsSixTraditions } = await import("../../web/mostrador/bridge_and_chapter.js");
  assert.deepEqual(compareUbsSixTraditions("JON", 1, 17, "es").traditions.ORG.ref, "JON.2.1");

  const layer = createDataLayer({ source: diskSource(), cacheLimit: 8 });
  const ukrBookNames = await layer.loadBookNames("ukr");
  assert.ok(ukrBookNames && Array.isArray(ukrBookNames.books) && ukrBookNames.books.length === 66);
  const { resolveCandidateBookNamesUrls } = await import("../../web/mostrador/data_layer_packs.js");
  assert.deepEqual(
    resolveCandidateBookNamesUrls("es"),
    ["data/book_names/es.json", "packs/book_names/es.json"],
  );
  assert.deepEqual(
    resolveCandidateBookNamesUrls("sw", { packCatalog: { packs: [{ lang: "sw", mount_base: "packs-r08" }] } }),
    ["packs-r08/book_names/sw.json", "packs/book_names/sw.json", "data/book_names/sw.json"],
  );

  const onomasticonLayer = createDataLayer({ source: diskSource(), cacheLimit: 8 });
  const catalog = await onomasticonLayer.loadOnomasticonCatalog();
  assert.equal(catalog.total_count, 3657);
  assert.equal(catalog.entries.length, 3657);
  assert.equal(onomasticonLayer.getHydratedOnomasticonCatalog(), catalog);

  // D13-SEO: findFirstAvailableChapter handles mixed-case BCP-47 + T2/T3 partial ladders
  const zhRes = await layer.loadChapter({ lang: "zh-Hans", book: "JHN", chapter: 1 });
  assert.equal(zhRes.status, STATUS.READY);
  assert.ok(zhRes.verses.length > 0);
  const kkyFirst = await layer.findFirstAvailableChapter("kky", "JHN");
  assert.deepEqual({ book: kkyFirst?.book, chapter: kkyFirst?.chapter }, { book: "MAT", chapter: 21 });
  const arpFirst = await layer.findFirstAvailableChapter("arp", "GEN");
  assert.deepEqual({ book: arpFirst?.book, chapter: arpFirst?.chapter }, { book: "LUK", chapter: 1 });
});

test("SLICE_EV2I_14_loadBookText_and_batched_offline_fallback_uses_idb_lru_v3", async () => {
  const { resetVaultDbCache, readCachedBookFromVault } = await import("../../web/mostrador/vault_and_offline_library.js");
  const booksMap = new Map();
  let upgradeSawBooksStore = false;
  const mockIdb = {
    open(_name, version) {
      const req = {};
      queueMicrotask(() => {
        const db = {
          objectStoreNames: { contains: (n) => n === "verified_ekpacks" || n === "verified_fonts_zst" },
          createObjectStore(n) {
            if (n === "cached_books_v1") upgradeSawBooksStore = true;
            return { indexNames: { contains: () => false }, createIndex() {} };
          },
          close() {},
          transaction() {
            const tx = {
              oncomplete: null,
              onerror: null,
              onabort: null,
              objectStore() {
                return {
                  put(rec) {
                    const pReq = {};
                    booksMap.set(rec.bookKey, rec);
                    queueMicrotask(() => {
                      pReq.onsuccess?.();
                      queueMicrotask(() => tx.oncomplete?.());
                    });
                    return pReq;
                  },
                  get(k) {
                    const gReq = { result: booksMap.get(k) || null };
                    queueMicrotask(() => gReq.onsuccess?.());
                    return gReq;
                  },
                  getAll() {
                    const aReq = { result: Array.from(booksMap.values()) };
                    queueMicrotask(() => aReq.onsuccess?.());
                    return aReq;
                  },
                  delete(k) {
                    const dReq = {};
                    booksMap.delete(k);
                    queueMicrotask(() => {
                      dReq.onsuccess?.();
                      queueMicrotask(() => tx.oncomplete?.());
                    });
                    return dReq;
                  },
                };
              },
            };
            return tx;
          },
        };
        req.result = db;
        if (version >= 3 && req.onupgradeneeded) req.onupgradeneeded();
        req.onsuccess?.();
      });
      return req;
    },
  };
  const prevIdb = globalThis.indexedDB;
  globalThis.indexedDB = mockIdb;
  resetVaultDbCache();
  try {
    // 1. Online batched load populates cached_books_v1
    const onlineLayer = createDataLayer({ source: diskSource(), cacheLimit: 4 });
    const batched = await onlineLayer.loadEvangeliosManualBooksBatched("es", ["MRK"], 2);
    assert.equal(batched.MRK?.status, STATUS.READY);
    const stored = await readCachedBookFromVault("es", "MRK");
    assert.ok(stored?.data?.chapters?.length >= 16);
    assert.equal(upgradeSawBooksStore, true);

    // 2. Offline network source (0 files accessible) hits IDB LRU v3 fallback seamlessly
    const offlineNetLayer = createDataLayer({
      source: {
        isFetchNetworkSource: true,
        async getJson() { return null; },
        async getBytes() { return null; },
        async getRangeBytes() { return null; },
      },
      cacheLimit: 4,
    });
    const offlineMrk = await offlineNetLayer.loadBookText("es", "MRK");
    assert.equal(offlineMrk.status, STATUS.READY);
    assert.ok(offlineMrk.data?.chapters?.length >= 16);

    // 3. H113: Same layer with warm ekpackHeaderCache falls back to IDB v3 when mid-session HTTP 206 drops
    const baseSrc = diskSource();
    let dropRange206 = false;
    const midDropLayer = createDataLayer({
      source: {
        isFetchNetworkSource: true,
        getJson: (r) => baseSrc.getJson(r),
        getBytes: (r) => (dropRange206 ? Promise.resolve(null) : baseSrc.getBytes(r)),
        getRangeBytes: (r, s, e) => (dropRange206 ? Promise.resolve(null) : baseSrc.getRangeBytes(r, s, e)),
      },
      cacheLimit: 4,
    });
    const warmFirst = await midDropLayer.loadBookText("es", "MRK");
    assert.equal(warmFirst.status, STATUS.READY);
    dropRange206 = true;
    const warmDrop = await midDropLayer.loadBookText("es", "MRK");
    assert.equal(warmDrop.status, STATUS.READY);
    assert.ok(warmDrop.data?.chapters?.length >= 16);

    // 4. Range fetch exception (rejected promise) falls back cleanly to IDB v3 offline
    const throwDropLayer = createDataLayer({
      source: {
        isFetchNetworkSource: true,
        async getJson() { throw new Error("TypeError: Failed to fetch"); },
        async getBytes() { throw new Error("TypeError: Failed to fetch"); },
        async getRangeBytes() { throw new Error("TypeError: Failed to fetch"); },
      },
      cacheLimit: 4,
    });
    const offlineThrow = await throwDropLayer.loadBookText("es", "MRK");
    assert.equal(offlineThrow.status, STATUS.READY);
    assert.ok(offlineThrow.data?.chapters?.length >= 16);
  } finally {
    resetVaultDbCache();
    globalThis.indexedDB = prevIdb;
  }
});
}

// === [pack_route_resolver.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const test = _imp3.default ?? _imp3;
const { REGIONAL_PACK_MOUNT_BASES, computeRegionalPackMount, normalizePackMountBase, resolveCandidatePackUrls, resolvePackRoute } = _imp7;

test("resolvePackRoute pins matrix_tier0 to data/packs and active langs to packs/", () => {
  assert.equal(resolvePackRoute("matrix_tier0"), "data/packs/matrix_tier0.ekpack");
  assert.equal(resolvePackRoute("es"), "packs/es.ekpack");
  assert.equal(resolvePackRoute("ron"), "packs/ron.ekpack");
  assert.equal(
    resolvePackRoute("vie", { mount_base: "/packs-r04/" }),
    "packs-r04/vie.ekpack",
  );
  assert.equal(
    resolvePackRoute("ces", { ekpackUrl: "/packs-r02/ces.ekpack" }),
    "packs-r02/ces.ekpack",
  );
});

test("normalizePackMountBase accepts primary, embedded matrix base, and packs-r01..r12", () => {
  assert.equal(REGIONAL_PACK_MOUNT_BASES.length, 12);
  assert.equal(normalizePackMountBase("/packs/"), "packs");
  assert.equal(normalizePackMountBase("/data/packs/"), "data/packs");
  assert.equal(normalizePackMountBase("packs-r01"), "packs-r01");
  assert.equal(normalizePackMountBase("/packs-r12/"), "packs-r12");
  assert.equal(normalizePackMountBase("packs-r13"), "");
  assert.equal(normalizePackMountBase("https://evil.example/packs"), "");
});

test("resolveCandidatePackUrls honors pack_mounts including regional shards and prunes failed probes", () => {
  const urls = resolveCandidatePackUrls("stp", {
    packCatalog: {
      pack_mounts: [
        { base_url: "packs-r07" },
        { base_url: "packs" },
        { base_url: "data/packs" },
      ],
    },
    failedProbes: new Set(["packs-r07/stp.ekpack"]),
  });
  assert.deepEqual(urls, ["packs/stp.ekpack", "data/packs/stp.ekpack"]);

  const withFallback = resolveCandidatePackUrls("stp", {
    includeRegionalFallback: true,
  });
  assert.equal(withFallback[0], "packs/stp.ekpack");
  assert.equal(withFallback[1], `${computeRegionalPackMount("stp")}/stp.ekpack`);
  assert.equal(withFallback[2], "data/packs/stp.ekpack");
});

test("computeRegionalPackMount distributes cleanly inside packs-r01..r12", () => {
  const shard = computeRegionalPackMount("ron");
  assert.match(shard, /^packs-r(?:0[1-9]|1[0-2])$/);
  assert.equal(computeRegionalPackMount("ron"), shard);
});

test("D13-SEO: resolvePackRoute and resolveCandidatePackUrls preserve canonical BCP-47 case (zh-Hans, zh-Hant)", () => {
  assert.equal(
    resolvePackRoute("zh-Hans", { lang: "zh-Hans", mount_base: "packs" }),
    "packs/zh-Hans.ekpack",
  );
  assert.equal(
    resolvePackRoute("zh-Hant", { lang: "zh-Hant", mount_base: "packs" }),
    "packs/zh-Hant.ekpack",
  );
  const zhHansUrls = resolveCandidatePackUrls("zh-Hans", {
    packCatalog: {
      pack_mounts: [{ base_url: "packs" }],
      packs: [{ lang: "zh-Hans", mount_base: "packs" }],
    },
  });
  assert.equal(zhHansUrls[0], "packs/zh-Hans.ekpack");
  const zhHantFromLower = resolveCandidatePackUrls("zh-hant", {
    packCatalog: {
      pack_mounts: [{ base_url: "packs" }],
      packs: [{ lang: "zh-Hant", mount_base: "packs" }],
    },
  });
  assert.equal(zhHantFromLower[0], "packs/zh-Hant.ekpack");
});
}

// === [reactive_dataset_exposure.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { formatSeBridgeRecommendationChipHtml } = _imp8;
const { findDirectSimplexForLang, hydrateReactiveMirrorAndOoniContext } = _imp9;
const { resolveSeBridgeRecommendation } = _imp10;
const { renderUnified13Plus2SelectorHtml } = _imp11;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE-OPT-A12: se_bridge_index surfaces actionable bridge chip for partial portions (< 66 books)", () => {
  const seBridgeDoc = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, "web/data/se_bridge_index.json"), "utf8"),
  );
  const rec = resolveSeBridgeRecommendation({
    iso: "stp",
    seBridgeIndex: seBridgeDoc,
    availableBooksCount: 27,
    ssotEntry: { country: "MX" },
  });
  assert.equal(rec.partialCorpus, true);
  assert.equal(rec.hasSeBridge, true);
  assert.equal(rec.recommendedBridgeCode, "es");
  const chipHtml = formatSeBridgeRecommendationChipHtml({
    recommendedBridgeCode: rec.recommendedBridgeCode,
    uiLocale: "es",
  });
  assert.match(chipHtml, /data-bridge-recommend="es"/);
  assert.match(chipHtml, /puente recomendado \(ES\)/);
});

test("SLICE-OPT-A13: hydrateReactiveMirrorAndOoniContext loads local JSONs with zero external network leaks in R4/CN", async () => {
  const mirrorsDoc = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, "web/data/distribution_mirrors.json"), "utf8"),
  );
  const ooniDoc = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, "web/data/ooni_reachability_snapshot.json"), "utf8"),
  );
  const requestedUrls = [];
  const fakeFetch = async (url) => {
    requestedUrls.push(String(url));
    if (String(url).startsWith("http")) {
      throw new Error(`Forbidden external probe in censored regime: ${url}`);
    }
    const payload = String(url).includes("ooni_reachability_snapshot") ? ooniDoc : mirrorsDoc;
    return { ok: true, json: async () => payload };
  };

  const state = { lang: "zh-Hans", countryIso2: "CN" };
  const res = await hydrateReactiveMirrorAndOoniContext({
    state,
    fetchImpl: fakeFetch,
    countryCode: "CN",
  });
  assert.equal(requestedUrls.every((u) => !/^https?:/i.test(u)), true);
  assert.equal(res.ooni.regime, "R4");
  assert.ok(findDirectSimplexForLang(state.distributionMirrors, "es")?.release_url);
});

test("SLICE-OPT-A14: renderUnified13Plus2SelectorHtml hides CLI Braille jargon in visible prose", () => {
  const html = renderUnified13Plus2SelectorHtml({
    state: { activePrintProfileId: "02_2col_pastoral" },
    archiveFullEditions: { total_editions: 221 },
    uiLocale: "es",
  });
  const textOnly = html.replace(/<[^>]+>/g, " ");
  assert.doesNotMatch(textOnly, /11_braille_nemeth_b70|CLI\/archivo/);
  assert.match(textOnly, /Alta visibilidad/);
});

test("SLICE-RC-B12: OONI diagnostic badge stays silent in R1 and absent in Evangelios", async () => {
  const { mountOfflineFontVaultSubpanel } = await import("../../web/mostrador/vault_and_offline_library.js");
  const renderHostFor = (state) => {
    const host = { innerHTML: "" };
    const doc = {
      getElementById: (id) => (id === "editorialFontPackVaultPanel" ? host : null),
      createElement: () => ({ id: "", innerHTML: "", setAttribute() {}, querySelectorAll: () => [] }),
    };
    mountOfflineFontVaultSubpanel({
      state,
      dataLayer: { getHydratedOfflinePacksCatalog: () => [], getHydratedFontManifest: () => null },
      targetDoc: doc,
      getEl: (id) => (id === "editorialFontPackVaultPanel" ? host : null),
      ensureShareChildHost: () => host,
    });
    return host.innerHTML;
  };
  const r1Html = renderHostFor({ activeWork: "biblia", lang: "es", uiLocale: "es", empiricalRegime: "R1", ooniSeStatus: "ok", preferLocalMirror: false });
  assert.doesNotMatch(r1Html, /data-ooni-status=/, "OONI badge must stay silent in R1");
  const r4BibliaHtml = renderHostFor({ activeWork: "biblia", lang: "es", uiLocale: "es", empiricalRegime: "R4", ooniSeStatus: "blocked", preferLocalMirror: true });
  assert.match(r4BibliaHtml, /data-ooni-status="blocked"/, "OONI badge must still warn in censored Bible R4");
  const evHtml = renderHostFor({ activeWork: "evangelios", lang: "es", uiLocale: "es", empiricalRegime: "R4", ooniSeStatus: "blocked", preferLocalMirror: true });
  assert.doesNotMatch(evHtml, /data-ooni-status=/, "OONI badge must be omitted in Evangelios");
});
}

// === [catalogs.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const { fileURLToPath } = _imp4;
const { createI18n, pseudoLocalizeCatalog, formatMessage } = _imp12;

// Pruebas de los catálogos de UI (Ronda 20, S08). Leen web/i18n/*.json reales.

const i18nDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/i18n");
const read = (code) => JSON.parse(fs.readFileSync(path.join(i18nDir, `${code}.json`), "utf8"));
const codes = fs
  .readdirSync(i18nDir)
  .filter((f) => f.endsWith(".json") && f !== "index.json")
  .map((f) => f.replace(/\.json$/, ""));
const en = read("en");
const enKeys = Object.keys(en.messages);

function placeholders(message) {
  const names = new Set();
  const re = /\{\s*(\w+)\s*(,\s*plural\s*,)?/g;
  let m;
  while ((m = re.exec(message))) names.add(m[1]);
  return [...names].sort();
}

function pluralSelectors(message) {
  const m = /\{\s*\w+\s*,\s*plural\s*,([\s\S]*)\}/.exec(message);
  if (!m) return [];
  return [...m[1].matchAll(/(=\d+|zero|one|two|few|many|other)\s*\{/g)].map((x) => x[1]);
}

test("en_is_complete_source_with_mostrador_keys", () => {
  assert.ok(enKeys.some((k) => k.startsWith("mostrador.")));
  assert.ok(enKeys.some((k) => k.startsWith("dose.")));
  assert.ok(enKeys.some((k) => k.startsWith("seal.")));
  assert.equal(en.meta.dir, "ltr");
  for (const key of enKeys) assert.ok(en.messages[key].trim().length > 0, key);
});

test("every_locale_keys_subset_of_en", () => {
  for (const code of codes) {
    for (const key of Object.keys(read(code).messages)) {
      assert.ok(enKeys.includes(key), `${code}: clave «${key}» no existe en en.json`);
    }
  }
});

test("placeholders_match_en", () => {
  for (const code of codes) {
    const catalog = read(code);
    for (const [key, value] of Object.entries(catalog.messages)) {
      assert.deepEqual(placeholders(value), placeholders(en.messages[key]), `${code}.${key}`);
    }
  }
});

test("plural_forms_valid_for_locale", () => {
  for (const code of codes) {
    const categories = new Intl.PluralRules(code).resolvedOptions().pluralCategories;
    for (const [key, value] of Object.entries(read(code).messages)) {
      const selectors = pluralSelectors(value);
      if (selectors.length === 0) continue;
      assert.ok(selectors.includes("other"), `${code}.${key}: falta «other»`);
      for (const sel of selectors) {
        assert.ok(sel.startsWith("=") || categories.includes(sel), `${code}.${key}: «${sel}» no es categoría de ${code}`);
      }
      for (const n of [0, 1, 2, 3, 5, 11, 100]) {
        const out = formatMessage(value, { n, pages: n, block: 7, size: "4 MB", pct: 50, book: "X", chapter: 1, text: "x" }, code);
        assert.ok(!out.includes("{"), `${code}.${key} con n=${n}: «${out}»`);
      }
    }
  }
});

test("pseudo_locale_en_xa_expands_40_percent", () => {
  const pseudo = pseudoLocalizeCatalog(en, "en-XA");
  for (const key of enKeys) {
    const original = en.messages[key];
    const visible = original.replace(/\{[^{}]*\}/g, "");
    if (visible.length < 10) continue;
    assert.ok(pseudo.messages[key].length >= original.length * 1.35, `${key}: expansión insuficiente`);
    assert.deepEqual(placeholders(pseudo.messages[key]), placeholders(original), key);
  }
  assert.equal(pseudo.meta.status, "pseudo");
});

test("pseudo_locale_ar_xb_is_rtl", async () => {
  const pseudo = pseudoLocalizeCatalog(en, "ar-XB");
  assert.equal(pseudo.meta.dir, "rtl");
  const i18n = createI18n({
    loadCatalog: async (code) => (code === "ar-XB" ? pseudo : code === "en" ? en : null),
    available: ["en", "ar-XB"],
  });
  await i18n.setLocale(["ar-XB"]);
  assert.equal(i18n.meta().dir, "rtl");
  assert.ok(i18n.t("mostrador.title").startsWith("\u200F"));
});

test("coverage_reported_per_locale", () => {
  const index = JSON.parse(fs.readFileSync(path.join(i18nDir, "index.json"), "utf8"));
  assert.equal(index.default, "en");
  const byCode = new Map(index.locales.map((l) => [l.code, l]));
  assert.equal(byCode.get("en").coverage, 1);
  assert.equal(byCode.get("es").coverage, 1);
  for (const code of codes) {
    const entry = byCode.get(code);
    assert.ok(entry, `${code} falta en index.json`);
    const own = Object.keys(read(code).messages).filter((k) => enKeys.includes(k)).length;
    assert.ok(Math.abs(entry.coverage - own / enKeys.length) < 0.001, `${code}: cobertura desfasada`);
    assert.ok(["human", "reviewed", "machine-draft"].includes(entry.status), `${code}: status ${entry.status}`);
  }
});

test("R38_SLICE_124_monolingual_pastoral_i18n_catalog_parity_and_zero_jargon_leak", () => {
  const es = read("es");
  assert.equal(Object.keys(es.messages).length, enKeys.length);
  for (const [k, v] of Object.entries(es.messages)) {
    assert.equal(/INV-EKO-TYP|Sauvola|GF\(2\)/i.test(v), false, `es.${k} must not leak raw technical jargon: ${v}`);
  }
  for (const [k, v] of Object.entries(en.messages)) {
    assert.equal(/INV-EKO-TYP|Sauvola|GF\(2\)/i.test(v), false, `en.${k} must not leak raw technical jargon: ${v}`);
  }
});

test("R45_SLICE_175_zero_dead_i18n_keys_and_accurate_diachronic_subtab_label", () => {
  const webRoot = path.resolve(i18nDir, "..");
  const prodFiles = [];
  const walk = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      if (["node_modules", "i18n", "dist", ".git"].includes(entry.name)) continue;
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (!/\.(test|spec)\.(js|mjs|ts)$/.test(entry.name) && /\.(html|js|mjs)$/.test(entry.name)) {
        prodFiles.push(full);
      }
    }
  };
  walk(webRoot);
  const prodCorpus = prodFiles.map((f) => fs.readFileSync(f, "utf8")).join("\n");
  const dynamicPrefixes = new Set();
  for (const m of prodCorpus.matchAll(/startsWith\(\s*["'`]([A-Za-z0-9_.-]+\.)["'`]\s*\)/g)) {
    dynamicPrefixes.add(m[1]);
  }
  for (const m of prodCorpus.matchAll(/`([A-Za-z0-9_.-]+\.)\$\{/g)) {
    dynamicPrefixes.add(m[1]);
  }

  const deadKeys = enKeys.filter(
    (k) => ![...dynamicPrefixes].some((p) => k.startsWith(p)) && !prodCorpus.includes(k),
  );
  assert.deepEqual(deadKeys, [], `DEB-R45-02: expected 0 dead i18n keys in en.json, found ${deadKeys.join(", ")}`);

  const es = read("es");
  assert.equal(en.messages["study.subtab.diachronic"], "2. Context");
  assert.equal(es.messages["study.subtab.diachronic"], "2. Contexto");
  assert.equal("study.subtab.rosetta" in en.messages, false);
});
}

// === [corpora_registry_r13.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { renderVerifiedCorpusPillsHtml } = _imp13;
const { computeCatalogMetrics, formatCanonLabel, resolvePdfLandingHref } = _imp9;
const { renderMasterCensusBoardSectionHtml } = _imp14;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE_R13_11_15: corpora_registry, packs_manifest, web/pdf/<lang>/index.html y sitemap.xml mantienen paridad sin Tier 4 doorway", async () => {
  const manifest = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "packs/packs_manifest.json"), "utf8"));
  const slimCatalog = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/offline_packs_catalog.json"), "utf8"));
  assert.ok(!fs.existsSync(path.join(REPO_ROOT, "web/data/packs/packs_manifest.json")), "D2-RC/HRV2: web/data/packs/packs_manifest.json duplicado debe permanecer eliminado");
  const dm = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/downloads_manifest.json"), "utf8"));
  const fm = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/fonts_zst_manifest.json"), "utf8"));
  const packLangs = manifest.packs.map((p) => String(p.lang)).sort();
  assert.equal((slimCatalog.packs || []).length, packLangs.length, "offline_packs_catalog.json debe reflejar 1:1 packs_manifest.json");
  assert.ok(packLangs.length >= 38, `Se esperaban >= 38 packs en packs_manifest.json, encontrados: ${packLangs.length}`);

  const ssotMetrics = computeCatalogMetrics({ packsManifest: manifest, downloadsManifest: dm, fontsManifest: fm });
  assert.equal(ssotMetrics.totalPacks, packLangs.length);
  assert.equal(ssotMetrics.fontsCount, 34);
  assert.equal(formatCanonLabel("Canon español (66 libros)", "es"), "Canon: Español (66 libros)");
  assert.equal(resolvePdfLandingHref("es"), "pdf/es/");

  const registryToml = fs.readFileSync(path.join(REPO_ROOT, "obras/biblia/corpora_registry.toml"), "utf8");
  assert.doesNotMatch(registryToml, /spdx_license\s*=\s*"[^"]*-ND/i, "corpora_registry.toml no puede contener licencias -ND");
  assert.ok(!packLangs.includes("epo"), "epo no debe figurar en packs_manifest.json");
  assert.ok(packLangs.includes("ces") && !packLangs.includes("ces1613") && !packLangs.includes("ron"), "Ediciones archaic_hold (ces1613, ron1924) deben quedar fuera de packs activos; ces moderno (ces_bib 0-ND) sustituye a ces1613");

  const pdfRoot = path.join(REPO_ROOT, "web/pdf");
  const pdfDirs = fs
    .readdirSync(pdfRoot, { withFileTypes: true })
    .filter((d) => d.isDirectory())
    .map((d) => d.name)
    .sort();
  assert.deepEqual(
    pdfDirs,
    packLangs,
    "D3-SEO: web/pdf/<lang>/ debe cubrir 100% de packs_manifest.json sin huérfanos ni Tier 4",
  );
  assert.ok(fs.existsSync(path.join(pdfRoot, "index.html")), "Falta hub estático web/pdf/index.html");
  assert.ok(!fs.existsSync(path.join(REPO_ROOT, "web/sitemap_biblia.xml")), "D8-SEO: web/sitemap_biblia.xml (7,164 URLs fantasma) debe permanecer purgado");

  const canonicalOrigin = fs.existsSync(path.join(REPO_ROOT, "web/CNAME"))
    ? `https://${fs.readFileSync(path.join(REPO_ROOT, "web/CNAME"), "utf8").trim().replace(/^https?:\/\//, "").replace(/\/+$/, "")}`
    : "https://ekovoz.github.io";
  const sitemapXml = fs.readFileSync(path.join(REPO_ROOT, "web/sitemap.xml"), "utf8");
  if (!fs.existsSync(path.join(REPO_ROOT, "web/CNAME"))) {
    assert.doesNotMatch(sitemapXml, /ekovoz\.org/, "D2-SEO: sitemap.xml no debe citar ekovoz.org sin web/CNAME");
  }
  const hubHtml = fs.readFileSync(path.join(pdfRoot, "index.html"), "utf8");
  for (const lang of pdfDirs) {
    const htmlPath = path.join(pdfRoot, lang, "index.html");
    assert.ok(fs.existsSync(htmlPath), `Falta ${htmlPath}`);
    const stat = fs.statSync(htmlPath);
    assert.ok(stat.size > 400 && stat.size <= 12288, `web/pdf/${lang}/index.html debe medir <= 12 KB, midió ${stat.size}`);
    const html = fs.readFileSync(htmlPath, "utf8");
    assert.match(html, /DigitalDocument/);
    assert.match(html, /<blockquote/);
    assert.match(html, /property="og:title"/);
    assert.ok(
      html.includes(`&amp;lang=${lang}&amp;ref=`) ||
        html.includes(`&lang=${lang}&ref=`) ||
        html.includes(`&amp;lang=${lang}&amp;book=`) ||
        html.includes(`&lang=${lang}&book=`),
      `web/pdf/${lang}/index.html debe incluir deep-link con ref/book válido`,
    );
    assert.ok(hubHtml.includes(`./${lang}/`), `Hub web/pdf/index.html debe enlazar ./${lang}/`);
    assert.ok(sitemapXml.includes(`${canonicalOrigin}/pdf/${lang}/`), `sitemap.xml debe incluir /pdf/${lang}/`);
  }
  assert.doesNotMatch(sitemapXml, /\/pdf\/(?:tlh|qaa)\//, "Lenguas Tier 4 no deben tener página /pdf/");

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const gridMatch = indexHtml.match(/id="bibleVerifiedCorpusPills"[\s\S]*?<\/div>/);
  assert.ok(gridMatch, "#bibleVerifiedCorpusPills must exist");
  const ssrPillMatches = gridMatch[0].match(/data-corpus-lang="/g) || [];
  assert.ok(ssrPillMatches.length >= 5, "#bibleVerifiedCorpusPills debe conservar >= 5 píldoras semilla SSR");
  assert.doesNotMatch(gridMatch[0], /id="quickLangEs1909"/);

  const defaultWindowHtml = renderVerifiedCorpusPillsHtml(manifest.packs, { activeLang: "es", activeTier: "all" });
  const defaultPills = defaultWindowHtml.match(/data-corpus-lang="/g) || [];
  assert.ok(defaultPills.length <= 12, `L1 default pill window must render <= 12 pills, got ${defaultPills.length}`);

  const dynHtml = renderVerifiedCorpusPillsHtml(manifest.packs, { activeLang: "es", activeTier: "all", limit: 0 });
  const dynPills = dynHtml.match(/data-corpus-lang="/g) || [];
  assert.equal(dynPills.length, packLangs.length, "Renderizado dinámico multi-Tier con limit:0 debe proyectar 100% de packs_manifest.json");
  const tier3Html = renderVerifiedCorpusPillsHtml(manifest.packs, { activeTier: "3", limit: 0 });
  assert.match(tier3Html, /data-corpus-lang="arp"/);
  assert.match(dynHtml, /Українська/);
  assert.doesNotMatch(dynHtml, />\s*UKR\s*<\/span>\s*<bdi[^>]*>\s*UKR\s*<\/bdi>/i);
  assert.match(dynHtml, /Adang/);
  const tooltipHtml = renderVerifiedCorpusPillsHtml([
    { lang: "ar", tier: 1, autonym: "العربية", translationName: "Ketab El Hayat", publicationYear: 2012, spdxLicense: "CC-BY-SA-4.0" },
    { lang: "ces", tier: 1, autonym: "Čeština", status: "archaic_hold", readingRegister: "archaic_hold" },
  ]);
  assert.match(tooltipHtml, /Ketab El Hayat \(2012\) · CC-BY-SA-4\.0/);
  assert.doesNotMatch(tooltipHtml, /data-corpus-lang="ces"/);
  const packsUkrBooksPath = path.join(REPO_ROOT, "packs/book_names/ukr.json");
  const webUkrBooksPath = path.join(REPO_ROOT, "web/data/book_names/ukr.json");
  const ukrBooksPath = fs.existsSync(packsUkrBooksPath) ? packsUkrBooksPath : webUkrBooksPath;
  if (fs.existsSync(ukrBooksPath)) {
    const ukrBooks = JSON.parse(fs.readFileSync(ukrBooksPath, "utf8"));
    assert.equal(ukrBooks.name_source, "usfm_toc2");
    const gen = ukrBooks.books?.find((b) => b.code === "GEN");
    assert.ok(gen && gen.name && gen.name !== "Génesis", `Expected native Ukrainian GEN name, got ${gen?.name}`);
  }

  const hrvBoardHtml = renderMasterCensusBoardSectionHtml({
    total_living_languages: 7164,
    tier_completeness: {
      copr_audit_coverage_pct: 75.5,
      pct_world_canon_equivalent_l1: 68.42,
      tiers: [
        { tier: "T1", active_count: 50, pct_open_capture: 60.0, pct_intracanon_human_verses: 100.0, pct_world_l1: 66.5 },
      ],
      hrv_waterfall: {
        pct_world_canon_equivalent_l1: 68.42,
        top_bottlenecks: [{ lang_code: "npi", tier: 1, lane: "hygiene", l1_speakers: 16_000_000 }],
      },
    },
  }, "es");
  assert.match(hrvBoardHtml, /66\.50% L1/);
  assert.match(hrvBoardHtml, /Equiv\. Canon L1: 68\.42%/);
  assert.match(hrvBoardHtml, /npi \(T1 · hygiene · 16\.0M L1\)/);
  const hrvBoardEn = renderMasterCensusBoardSectionHtml({
    total_living_languages: 7164,
    tier_completeness: {
      tiers: [{ tier: "T1", active_count: 50, pct_open_capture: 60.0, pct_intracanon_human_verses: 100.0, pct_world_l1: 66.5 }],
      hrv_waterfall: { pct_world_canon_equivalent_l1: 68.42, top_bottlenecks: [{ lang_code: "asm", tier: 1, lane: "zstd_bound", l1_speakers: 15_000_000 }] },
    },
  }, "en");
  assert.match(hrvBoardEn, /Canon Eq\. L1: 68\.42%/);
  assert.match(hrvBoardEn, /Priority Open Gaps \(Population\)/);

  const { resolveDatosContextFromSearch } = await import("../../web/datos/datos.js");
  const ctx = resolveDatosContextFromSearch("?lang=stp&territory=MX", "es");
  assert.equal(ctx.lang, "stp");
  assert.equal(ctx.territory, "MX");
  assert.equal(ctx.backHref, "../?ui=es&lang=stp");
});
}
