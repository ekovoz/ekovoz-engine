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
  IDB_STORE_PACKS,
  listRecordsFromIndexedDb,
  resetVaultDbCache,
  sliceBlobRangeBytes,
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
    assert.match(panelHtml, /1 de 38 Biblias listas/);
    assert.doesNotMatch(panelHtml, /Canon:\s*Canon/i, "D3-HIG15: cero duplicación Canon: Canon");
    assert.match(panelHtml, /<strong>Español/);
    assert.match(panelHtml, /id="vaultMorePacksDetails"/);
    assert.match(panelHtml, /id="vaultPacksFilterInput"/);
    assert.doesNotMatch(panelHtml, /<strong>[^<]*\.ekpack<\/strong>/);
    for (const lang9 of ["de", "it", "ja", "ko", "sw", "tr", "arp", "bre", "cha"]) {
      assert.match(panelHtml, new RegExp(`data-vault-pack="${lang9}"`));
    }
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
  assert.doesNotMatch(vaultHtml + portHtml, /<details\b/);
  assert.match(vaultHtml, /id="vaultMorePacksDetails"/);
  assert.doesNotMatch(vaultHtml, /data-technical-plane="true"/);
  assert.match(vaultHtml, /data-vault-error="pt"/);
  const rosettaHtml = renderPhilologyRosettaInspectorHtml([], { book: "EXO", chapter: 1, verse: 1, activeStrongId: "H7225", uiLocale: "es" });
  assert.match(rosettaHtml, /444,364|444\.364/);
  assert.match(rosettaHtml, /H7225/);
  const explorerHtml = renderPhilologyRosettaExplorerHtml({ activeRef: "PSA.23.1", uiLocale: "es" });
  assert.match(explorerHtml, /PSA\.23\.1/);
});
