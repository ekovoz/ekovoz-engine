import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  CANONICAL_ECO_PACKS_MANIFEST,
  STORED_ECO_PACKS,
  commitVerifiedPackToIndexedDb,
  computeEcoPackCrc32Hex,
  ensureVaultHydrated,
  hydratePacksFromIndexedDb,
  listPacksFromIndexedDb,
  listPacksFromIndexedDbAsync,
  sliceVaultEkpackRange,
  verifyAndStoreEcoPack,
} from "../../web/mostrador/offline_mesh.js";
import {
  IDB_STORE_BOOKS,
  IDB_STORE_PACKS,
  deleteRecordFromIndexedDb,
  listRecordsFromIndexedDb,
  readCachedBookFromVault,
  resetVaultDbCache,
  sliceBlobRangeBytes,
  writeCachedBookToVaultWithLru,
  writeRecordToIndexedDb,
} from "../../web/mostrador/vault_indexeddb.js";

const WEB_DIR = fileURLToPath(new URL("../../web", import.meta.url));

function createStrictAcidMockIndexedDb() {
  const storeMap = new Map();
  let autoCommit = true;
  let pendingComplete = null;
  const mockIdb = {
    storeMap,
    setAutoCommit(flag) {
      autoCommit = Boolean(flag);
    },
    flushPendingCommit() {
      if (pendingComplete) {
        const fn = pendingComplete;
        pendingComplete = null;
        fn();
      }
    },
    open() {
      const req = {};
      queueMicrotask(() => {
        req.result = {
          objectStoreNames: { contains: () => true },
          close() { },
          transaction() {
            const tx = {
              oncomplete: null,
              onerror: null,
              onabort: null,
              objectStore() {
                return {
                  put(rec) {
                    const pReq = {};
                    storeMap.set(rec.lang || rec.fontKey, rec);
                    queueMicrotask(() => {
                      if (pReq.onsuccess) pReq.onsuccess();
                      const finishTx = () => {
                        if (tx.oncomplete) tx.oncomplete();
                      };
                      if (autoCommit) {
                        queueMicrotask(finishTx);
                      } else {
                        pendingComplete = finishTx;
                      }
                    });
                    return pReq;
                  },
                  get(k) {
                    const gReq = { result: storeMap.get(k) || null };
                    queueMicrotask(() => gReq.onsuccess && gReq.onsuccess());
                    return gReq;
                  },
                  getAll() {
                    const aReq = { result: Array.from(storeMap.values()) };
                    queueMicrotask(() => aReq.onsuccess && aReq.onsuccess());
                    return aReq;
                  },
                  delete(k) {
                    const dReq = {};
                    storeMap.delete(k);
                    queueMicrotask(() => {
                      if (dReq.onsuccess) dReq.onsuccess();
                      if (autoCommit && tx.oncomplete) queueMicrotask(() => tx.oncomplete());
                    });
                    return dReq;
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
  return mockIdb;
}

test("SLICE_EKO_V2LD_03_vault_acid_tx_oncomplete_reload_matrix_tier0_and_zero_cache_duplication", async () => {
  const mockIdb = createStrictAcidMockIndexedDb();
  const prevIdb = globalThis.indexedDB;
  globalThis.indexedDB = mockIdb;
  resetVaultDbCache();

  try {
    // 1. writeRecordToIndexedDb NO resuelve en putReq.onsuccess; espera tx.oncomplete
    mockIdb.setAutoCommit(false);
    let resolvedEarly = false;
    const pendingWrite = writeRecordToIndexedDb(
      IDB_STORE_PACKS,
      { lang: "probe", byteLen: 4 },
      mockIdb,
    ).then((ok) => {
      resolvedEarly = ok;
      return ok;
    });
    await new Promise((r) => setTimeout(r, 15));
    assert.equal(resolvedEarly, false, "ACID: writeRecordToIndexedDb must NOT resolve before tx.oncomplete");
    mockIdb.flushPendingCommit();
    assert.equal(await pendingWrite, true);

    mockIdb.setAutoCommit(true);
    mockIdb.storeMap.clear();
    STORED_ECO_PACKS.clear();
    resetVaultDbCache();

    // 2. verifyAndStoreEcoPack almacena en IDB sin duplicar .ekpack en CacheStorage
    let cacheOpens = 0;
    const mockCaches = {
      async open() {
        cacheOpens += 1;
        return { async add() { } };
      },
    };
    const esBytes = new Uint8Array(fs.readFileSync(path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
    const esRec = await verifyAndStoreEcoPack({
      lang: "es",
      packBytes: esBytes,
      expectedCrc32: computeEcoPackCrc32Hex(esBytes),
      cachesApi: mockCaches,
    });
    assert.equal(esRec.persistedInIdb, true);
    assert.equal(esRec.storedInCache, false, "DEBRIS-V2LD-03: no duplicate .ekpack copy in CacheStorage");
    assert.equal(cacheOpens, 0);

    // 3. Simular recarga completa (RAM vacía) y verificar hidratación real desde IDB getAll() + single-flight
    assert.ok(
      CANONICAL_ECO_PACKS_MANIFEST.every((p) => p.signatureStatus === "unverified_manifest"),
      "GAP-V2LE-09: initial manifest signatureStatus must be 'unverified_manifest', never 'pending'",
    );
    STORED_ECO_PACKS.clear();
    resetVaultDbCache();
    assert.equal(STORED_ECO_PACKS.size, 0);
    const origOpen = mockIdb.open.bind(mockIdb);
    let openCalls = 0;
    let shouldFailOpenOnce = false;
    mockIdb.open = (...args) => {
      openCalls += 1;
      if (shouldFailOpenOnce) {
        shouldFailOpenOnce = false;
        throw new Error("TRANSIENT_IDB_FAIL");
      }
      return origOpen(...args);
    };
    const [h1, h2] = await Promise.all([
      ensureVaultHydrated({ force: true }),
      ensureVaultHydrated(),
    ]);
    assert.equal(h1.length, 1);
    assert.equal(h2.length, 1);
    assert.equal(openCalls, 1, "ensureVaultHydrated must coalesce concurrent boot reads into 1 IDB open");
    const cachedAsync = await listPacksFromIndexedDbAsync();
    assert.equal(cachedAsync.length, 1);
    assert.equal(openCalls, 1, "listPacksFromIndexedDbAsync must reuse hydrated state once settled");
    // Fallo transitorio al abrir IDB falla seguro (sin rechazo no capturado) y permite reintento con force:true
    resetVaultDbCache();
    shouldFailOpenOnce = true;
    const safeFallback = await ensureVaultHydrated({ force: true });
    assert.ok(Array.isArray(safeFallback));
    resetVaultDbCache();
    const recovered = await ensureVaultHydrated({ force: true });
    assert.equal(recovered.length, 1);
    mockIdb.open = origOpen;

    STORED_ECO_PACKS.clear();
    resetVaultDbCache();
    const hydrated = await hydratePacksFromIndexedDb({ idbApi: mockIdb });
    assert.equal(hydrated.length, 1);
    assert.equal(listPacksFromIndexedDb().length, 1);
    assert.equal(listPacksFromIndexedDb()[0].lang, "es");

    // 4. Soportar matrix_tier0.ekpack (7.51 MB, EKOVOZ_MATRIX_TIER0_V2) en bóveda + Blob.slice O(1)
    const matrixBytes = new Uint8Array(
      fs.readFileSync(path.join(WEB_DIR, "data", "packs", "matrix_tier0.ekpack")),
    );
    const matrixCommit = await commitVerifiedPackToIndexedDb({
      lang: "matrix_tier0",
      file: "matrix_tier0.ekpack",
      packBytes: matrixBytes,
      expectedCrc32: computeEcoPackCrc32Hex(matrixBytes),
    });
    assert.equal(matrixCommit.persistedInIdb, true);
    assert.equal(matrixCommit.ed25519Verified, true);
    assert.equal(matrixCommit.isMatrixTier0, true);
    assert.ok(matrixCommit.byteLen > 7_000_000);

    const directRows = await listRecordsFromIndexedDb(IDB_STORE_PACKS, mockIdb);
    assert.equal(directRows.length, 2);

    const headSlice = await sliceVaultEkpackRange("data/packs/matrix_tier0.ekpack", 0, 31);
    assert.equal(headSlice?.byteLength, 32);
    assert.equal(new DataView(headSlice.buffer, headSlice.byteOffset, 4).getUint32(0, true) >>> 0, 0x8f92eab1);
    const rawBlobSlice = await sliceBlobRangeBytes(matrixCommit, 0, 15);
    assert.equal(rawBlobSlice?.byteLength, 16);

    // 5. GAP-V2LF-05: renderOfflineMeshEcoCardHtml con vaultPacks explícitos tras await IDB (STORED_ECO_PACKS vacío)
    const { renderOfflineMeshEcoCardHtml } = await import("../../web/mostrador/offline_mesh.js");
    const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_share.js");
    STORED_ECO_PACKS.clear();
    const explicitHtml = renderOfflineMeshEcoCardHtml({
      activeLang: "es",
      vaultPacks: directRows,
    });
    assert.match(explicitHtml, /data-vault-packs-count="2"/);
    assert.match(explicitHtml, /data-eco-verified="true"/);

    STORED_ECO_PACKS.clear();
    resetVaultDbCache();
    await ensureVaultHydrated({ force: true });
    STORED_ECO_PACKS.clear();
    const packsPanelEl = { innerHTML: "", isConnected: true };
    const quineBtnEl = { setAttribute() { } };
    const drawerEls = new Map([
      ["offlinePacksCatalogPanel", packsPanelEl],
      ["btnShareQuine", quineBtnEl],
    ]);
    const mockState = {
      uiLocale: "es",
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      offlinePacksCatalogLoaded: true,
    };
    const renderDrawerOnce = () =>
      hydrateShareAndAuditDrawerPanel({
        state: mockState,
        dataLayer: {},
        targetDoc: { getElementById: (id) => drawerEls.get(id) || null },
        getEl: (id) => drawerEls.get(id) || null,
        hydrateShareAndAuditDrawer: renderDrawerOnce,
      });
    renderDrawerOnce();
    await new Promise((r) => setTimeout(r, 25));
    assert.match(packsPanelEl.innerHTML, /data-vault-packs-count="2"/);
    assert.match(packsPanelEl.innerHTML, /data-eco-verified="true"/);

    // 6. GAP-V2LF-08: Versionado de fuentes en bóveda (fontFile, rawSha256)
    const { storeFontBytesInVault, loadFontBytesFromVault } = await import(
      "../../web/mostrador/offline_mesh.js"
    );
    const dummyFont = new Uint8Array(128).fill(0x41);
    const storedOk = await storeFontBytesInVault("NotoSansDevanagari-Regular.ttf", dummyFont, {
      fontFile: "NotoSansDevanagari-Regular.ttf",
      rawSha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    });
    assert.equal(storedOk, true);
    const matchingFont = await loadFontBytesFromVault("NotoSansDevanagari-Regular.ttf", {
      expectedRawSha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    });
    assert.equal(matchingFont?.byteLength, 128);
    const mismatchedFont = await loadFontBytesFromVault("NotoSansDevanagari-Regular.ttf", {
      expectedRawSha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    });
    assert.equal(mismatchedFont, null, "Vault must invalidate font entry on rawSha256 mismatch");
  } finally {
    STORED_ECO_PACKS.clear();
    resetVaultDbCache();
    globalThis.indexedDB = prevIdb;
  }
});

test("SLICE_R2_B05_B06_B08_vault_delete_quota_chunk_progress_and_24_pack_manager", async () => {
  const prevIdb = globalThis.indexedDB;
  const mockIdb = createStrictAcidMockIndexedDb();
  globalThis.indexedDB = mockIdb;
  resetVaultDbCache();
  try {
    const {
      IDB_STORE_PACKS, writeRecordToIndexedDb, listRecordsFromIndexedDb,
      deleteRecordFromIndexedDb, estimateVaultStorageQuota, fetchPackWithChunkProgress,
    } = await import("../../web/mostrador/vault_indexeddb.js");
    const { renderVaultStorageManagerHtml, hydrateVaultStorageManagerPanel, resolveCanonicalVaultPackUrl } = await import(
      "../../web/mostrador/vault_manager_panel.js"
    );
    assert.equal(resolveCanonicalVaultPackUrl("es"), "packs/es.ekpack");
    assert.equal(resolveCanonicalVaultPackUrl("matrix_tier0"), "data/packs/matrix_tier0.ekpack");
    assert.equal(resolveCanonicalVaultPackUrl("pt"), "packs/pt.ekpack");
    assert.equal(resolveCanonicalVaultPackUrl("bn"), "packs/bn.ekpack");
    assert.equal(
      resolveCanonicalVaultPackUrl("de", { sameOriginPackUrl: "/custom/de.ekpack" }),
      "/custom/de.ekpack",
    );

    await writeRecordToIndexedDb(IDB_STORE_PACKS, { lang: "de", file: "de.ekpack", byteLen: 4096 }, mockIdb);
    let rows = await listRecordsFromIndexedDb(IDB_STORE_PACKS, mockIdb);
    assert.equal(rows.length, 1);

    const quota = await estimateVaultStorageQuota({
      estimate: async () => ({ usage: 4096, quota: 1024 * 1024 }),
      persisted: async () => true,
    });
    assert.equal(quota.usageBytes, 4096);
    assert.equal(quota.persisted, true);

    const progressEvents = [];
    const downloaded = await fetchPackWithChunkProgress("data/packs/ja.ekpack", {
      fetchImpl: async () => ({
        ok: true,
        status: 200,
        headers: { get: () => "6" },
        body: {
          getReader() {
            let i = 0;
            const chunks = [new Uint8Array([1, 2, 3]), new Uint8Array([4, 5, 6])];
            return { async read() { return i < chunks.length ? { done: false, value: chunks[i++] } : { done: true }; } };
          },
        },
      }),
      onProgress: (p) => progressEvents.push(p.pct),
    });
    assert.equal(downloaded.byteLength, 6);
    assert.deepEqual(progressEvents, [50, 100, 100]);

    const panelHtml = renderVaultStorageManagerHtml({ storedPacks: rows, quota, activeLang: "es", uiLocale: "es" });
    assert.match(panelHtml, /data-vault-pack="de"[^>]*data-vault-installed="true"/);
    assert.match(panelHtml, /Biblias completas: 1 · Capítulos en caché: 0 · En catálogo: 38/);
    assert.doesNotMatch(panelHtml, /Bajar matriz/);
    assert.doesNotMatch(panelHtml, /Canon:\s*Canon/i, "D3-HIG15: cero duplicación Canon: Canon");
    assert.match(panelHtml, /<strong>Español/);
    assert.match(panelHtml, /id="vaultPacksFilterInput"/);
    assert.doesNotMatch(panelHtml, /<strong>[^<]*\.ekpack<\/strong>/);
    for (const langP1 of ["es", "de", "matrix_tier0", "he", "grc"]) {
      assert.match(panelHtml, new RegExp(`data-vault-pack="${langP1}"`));
    }
    const page2Html = renderVaultStorageManagerHtml({ storedPacks: rows, quota, activeLang: "es", packPage: 2, uiLocale: "es" });
    assert.match(page2Html, /data-vault-pack="en"/);
    assert.match(page2Html, /data-vault-pack="ar"/);
    const page3Html = renderVaultStorageManagerHtml({ storedPacks: rows, quota, activeLang: "es", packPage: 3, uiLocale: "es" });
    assert.match(page3Html, /data-vault-pack="fr"/);
    const page4Html = renderVaultStorageManagerHtml({ storedPacks: rows, quota, activeLang: "es", packPage: 4, uiLocale: "es" });
    assert.match(page4Html, /data-vault-pack="ru"/);
    const filteredChaHtml = renderVaultStorageManagerHtml({ storedPacks: rows, quota, activeLang: "es", filterQuery: "cha", uiLocale: "es" });
    assert.match(filteredChaHtml, /data-vault-pack="cha"/);
    assert.doesNotMatch(panelHtml, /\bstyle="/i);

    const hostEl = { innerHTML: "", addEventListener() { }, querySelector() { return null; } };
    await hydrateVaultStorageManagerPanel({ state: { uiLocale: "es" }, getEl: (id) => (id === "vaultStorageManagerHost" ? hostEl : null), idbOverride: mockIdb });
    assert.match(hostEl.innerHTML, /id="vaultStorageManagerPanel"/);

    const syntheticQuotaHtml = renderVaultStorageManagerHtml({
      storedPacks: [],
      quota: { usageBytes: 0, quotaBytes: 10738840371, usagePct: 0, persisted: false },
      activeLang: "es",
      uiLocale: "es",
    });
    assert.doesNotMatch(syntheticQuotaHtml, /10241\.39\s*MB/, "SLICE-R12-13: must suppress synthetic browser GB quota cap");
    assert.match(syntheticQuotaHtml, /<progress class="vault-quota-bar" max="100" value="0" hidden>/, "SLICE-R12-13: idle vault progress bar must stay hidden");

    const deleted = await deleteRecordFromIndexedDb(IDB_STORE_PACKS, "de", mockIdb);
    assert.equal(deleted, true);
    rows = await listRecordsFromIndexedDb(IDB_STORE_PACKS, mockIdb);
    assert.equal(rows.length, 0);
  } finally {
    resetVaultDbCache();
    globalThis.indexedDB = prevIdb;
  }
});

test("SLICE_EKO_HIG3_10: vault_manager_panel highlights active lang and matrix_tier0 priority entries cleanly", async () => {
  const { renderVaultStorageManagerHtml } = await import("../../web/mostrador/vault_manager_panel.js");
  const html = renderVaultStorageManagerHtml({ storedPacks: [], quota: { usageBytes: 0, quotaBytes: 0 }, activeLang: "stp", uiLocale: "es" });
  assert.match(html, /data-vault-priority="active_lang"/);
  assert.match(html, /data-vault-priority="matrix_tier0"/);
});

test("SLICE_EKO_HIG8_24_25: zero <details> in vault panel, honest /packs/ 404 status, and Rosetta 444,364 parity", async () => {
  const { renderVaultStorageManagerHtml, renderPortabilityResearchCardHtml } = await import("../../web/mostrador/vault_manager_panel.js");
  const { renderPhilologyRosettaInspectorHtml, renderPhilologyRosettaExplorerHtml } = await import("../../web/mostrador/estudio_rosetta_and_realia.js");
  const vaultHtml = renderVaultStorageManagerHtml({
    storedPacks: [],
    quota: { usageBytes: 0, quotaBytes: 0 },
    activeLang: "es",
    errorByLang: { pt: "Paquete (/packs/) no montado en esta vista local." },
    uiLocale: "es",
  });
  const portHtml = renderPortabilityResearchCardHtml({ dlEntries: [], isEn: false });
  assert.doesNotMatch(portHtml, /<details\b/);
  assert.match(vaultHtml, /id="vaultStorageManagerPanel"/);
  assert.doesNotMatch(vaultHtml, /data-technical-plane="true"/);
  assert.match(vaultHtml, /data-vault-error="pt"/);
  const rosettaHtml = renderPhilologyRosettaInspectorHtml([], { book: "EXO", chapter: 1, verse: 1, activeStrongId: "H7225", uiLocale: "es" });
  assert.match(rosettaHtml, /href="datos\/#calibracion"/);
  assert.doesNotMatch(rosettaHtml, /444,364|444\.364|5 Clases/);
  assert.match(rosettaHtml, /H7225/);
  const explorerHtml = renderPhilologyRosettaExplorerHtml({ activeRef: "PSA.23.1", uiLocale: "es" });
  assert.match(explorerHtml, /PSA\.23\.1/);
});

test("SLICE_EV2I_13_idb_v3_cached_books_v1_lru16_and_quota_recovery", async () => {
  const storeMap = new Map();
  let openedVersion = 0;
  let quotaFailOnce = false;
  let indexCreated = false;
  const mockIdb = {
    open(_name, version) {
      openedVersion = version;
      const req = {};
      queueMicrotask(() => {
        const db = {
          objectStoreNames: { contains: (n) => n === "verified_ekpacks" || n === "verified_fonts_zst" },
          createObjectStore(n) {
            return {
              indexNames: { contains: () => false },
              createIndex(idx) {
                if (n === IDB_STORE_BOOKS && idx === "ts") indexCreated = true;
              },
            };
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
                    queueMicrotask(() => {
                      if (quotaFailOnce && rec.bookKey === "l99:JHN") {
                        quotaFailOnce = false;
                        pReq.error = new Error("QuotaExceededError");
                        pReq.onerror?.();
                        tx.onerror?.();
                        return;
                      }
                      storeMap.set(rec.bookKey || rec.lang || rec.fontKey, rec);
                      pReq.onsuccess?.();
                      queueMicrotask(() => tx.oncomplete?.());
                    });
                    return pReq;
                  },
                  get(k) {
                    const gReq = { result: storeMap.get(k) || null };
                    queueMicrotask(() => gReq.onsuccess?.());
                    return gReq;
                  },
                  getAll() {
                    const aReq = { result: Array.from(storeMap.values()) };
                    queueMicrotask(() => aReq.onsuccess?.());
                    return aReq;
                  },
                  delete(k) {
                    const dReq = {};
                    storeMap.delete(k);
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
        req.onupgradeneeded?.();
        req.onsuccess?.();
      });
      return req;
    },
  };
  resetVaultDbCache();
  try {
    // 1. Write 18 books -> LRU caps cleanly at 16 entries & v3 store/index created
    for (let i = 1; i <= 18; i += 1) {
      const ok = await writeCachedBookToVaultWithLru(`l${i}`, "MRK", { chapters: [[`v${i}`]] }, {
        maxEntries: 16,
        idbOverride: mockIdb,
      });
      assert.equal(ok, true);
      // Ensure strictly increasing ts order for deterministic LRU
      const row = storeMap.get(`l${i}:MRK`);
      if (row) row.ts = 1000 + i * 10;
    }
    assert.equal(openedVersion, 3);
    assert.equal(indexCreated, true);
    assert.equal(storeMap.size, 16);
    assert.equal(storeMap.has("l1:MRK"), false, "Oldest entry l1:MRK must be evicted");
    assert.equal(storeMap.has("l2:MRK"), false, "2nd oldest l2:MRK must be evicted");
    assert.equal(storeMap.has("l18:MRK"), true);

    // 2. Roundtrip read
    const hit = await readCachedBookFromVault("l18", "MRK", mockIdb);
    assert.deepEqual(hit?.data, { chapters: [["v18"]] });

    // 3. QuotaExceededError recovery evicts half & retries cleanly
    quotaFailOnce = true;
    const recovered = await writeCachedBookToVaultWithLru("l99", "JHN", { chapters: [["j1"]] }, {
      maxEntries: 16,
      idbOverride: mockIdb,
    });
    assert.equal(recovered, true);
    assert.equal(storeMap.has("l99:JHN"), true);
    assert.ok(storeMap.size <= 9, `Expected half eviction on QuotaExceededError, got size=${storeMap.size}`);

    // 4. D-L12 SIEVE cap 24 + Gospel pinning: writing 24 echo OT books preserves pinned MAT Gospel
    storeMap.clear();
    await writeCachedBookToVaultWithLru("es", "MAT", { chapters: [["mat"]] }, { idbOverride: mockIdb });
    for (let ei = 1; ei <= 24; ei += 1) {
      await writeCachedBookToVaultWithLru("es", `P${ei}`, { chapters: [[`e${ei}`]] }, { idbOverride: mockIdb });
      const erow = storeMap.get(`es:P${ei}`);
      if (erow) erow.ts = 2000 + ei * 10;
    }
    assert.equal(storeMap.size, 24, "Default SIEVE cap must be 24");
    assert.equal(storeMap.has("es:MAT"), true, "SIEVE must evict echo books before primary Gospel MAT");

    // 5. D-M03: vault_manager_panel exposes cached_books_v1 count & clear action
    const { hydrateVaultStorageManagerPanel } = await import("../../web/mostrador/vault_manager_panel.js");
    const hostListeners = new Map();
    const host = {
      innerHTML: "",
      addEventListener(type, fn) { hostListeners.set(type, fn); },
    };
    await hydrateVaultStorageManagerPanel({
      state: { uiLocale: "es" },
      targetDoc: { getElementById: (id) => (id === "vaultStorageManagerHost" ? host : null) },
      getEl: (id) => (id === "vaultStorageManagerHost" ? host : null),
      idbOverride: mockIdb,
      storageOverride: { estimate: async () => ({ usage: 1024, quota: 102400 }) },
    });
    assert.match(host.innerHTML, /data-offline-cards="2"/);
    assert.match(host.innerHTML, /data-cached-books="24"/);
    assert.match(host.innerHTML, /data-vault-clear-cached-books="true"/);
    await hostListeners.get("click")({ target: { closest: () => null, getAttribute: () => null } });
    assert.equal(storeMap.size, 24, "Unrelated click keeps store intact");
    await hostListeners.get("click")({
      target: { closest: (s) => (s === "[data-vault-clear-cached-books]" ? { getAttribute: () => "true" } : null), getAttribute: () => null },
    });
    assert.equal(storeMap.size, 24, "First tap arms confirmation without wiping IDB_STORE_BOOKS (Norman 1983)");
    assert.match(host.innerHTML, /data-vault-clear-confirm="true"/);
    await hostListeners.get("click")({
      target: { closest: (s) => (s === "[data-vault-clear-confirm]" ? { getAttribute: () => "true" } : null), getAttribute: () => null },
    });
    assert.equal(storeMap.size, 0, "Confirming clear cached books empties IDB_STORE_BOOKS");
    assert.match(host.innerHTML, /data-cached-books="0"/);

    // SLICE-HIG17B-08: 0 automatic OONI/network fetches when opening offline drawer in R3-R5
    const { mountOfflineFontVaultSubpanel } = await import("../../web/mostrador/offline_library_panel.js");
    let fetchCalls = 0;
    const origFetch = globalThis.fetch;
    globalThis.fetch = async () => { fetchCalls += 1; return { ok: true, json: async () => ({}) }; };
    try {
      const dummyFontHost = { innerHTML: "" };
      mountOfflineFontVaultSubpanel({
        ensureShareChildHost: (id) => (id === "editorialFontPackVaultPanel" ? dummyFontHost : null),
        state: { lang: "es", uiLocale: "es", empiricalRegime: "R4" },
        packsPanel: { isConnected: true },
        targetDoc: { getElementById: () => null },
        getEl: () => null,
        isEn: false,
      });
      await hydrateVaultStorageManagerPanel({
        state: { uiLocale: "es", empiricalRegime: "R4" },
        targetDoc: { getElementById: (id) => (id === "vaultStorageManagerHost" ? host : null) },
        getEl: (id) => (id === "vaultStorageManagerHost" ? host : null),
        idbOverride: mockIdb,
        storageOverride: { estimate: async () => ({ usage: 1024, quota: 102400 }) },
        fetchImpl: async () => { fetchCalls += 1; return { ok: true, json: async () => ({}) }; },
      });
      assert.equal(fetchCalls, 0, "R3-R5 offline drawer open must trigger 0 automatic network/OONI probes");
      assert.match(dummyFontHost.innerHTML, /id="btnCheckMirrorAvailability"/);
    } finally {
      globalThis.fetch = origFetch;
    }

    // D-N14: filter input preserves focus across re-render
    let filterFocused = false;
    host.querySelector = (s) => (s === "#vaultPacksFilterInput" ? { focus: () => { filterFocused = true; }, setSelectionRange() {} } : null);
    await hostListeners.get("input")({ target: { id: "vaultPacksFilterInput", value: "pt", selectionStart: 2 } });
    assert.equal(filterFocused, true);
  } finally {
    resetVaultDbCache();
  }
});
