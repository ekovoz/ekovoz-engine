import assert from "node:assert/strict";
import test from "node:test";

import {
  COMMUNITY_REVIEW_BATCH_VERSION,
  buildCommunityReviewBatch,
  buildDirectGithubBatchIssueUrl,
  clearWorkshopTray,
  enqueueWorkshopApproval,
  enqueueWorkshopSuggestion,
  formatWorkshopBatchHumanText,
  loadWorkshopTray,
  removeWorkshopTrayItem,
  serializeWorkshopBatchJson,
  submitWorkshopBatch,
  validateWorkshopProposalInput,
} from "../../web/mostrador/workshop_inbox_client.js";

function makeMockSessionStorage() {
  const map = new Map();
  return {
    getItem(k) {
      return map.has(k) ? map.get(k) : null;
    },
    setItem(k, v) {
      map.set(k, String(v));
    },
    removeItem(k) {
      map.delete(k);
    },
  };
}

test("SLICE-EKO-WSH1-01 validateWorkshopProposalInput rejects empty, identical, links, and unbalanced quotes", () => {
  assert.equal(validateWorkshopProposalInput({ oldText: "abc", newText: "   " }).code, "EMPTY_PROPOSAL");
  assert.equal(validateWorkshopProposalInput({ oldText: "En el principio", newText: "En el principio" }).code, "UNCHANGED_TEXT");
  assert.equal(
    validateWorkshopProposalInput({ oldText: "a", newText: "Mira https://spam.example ahora" }).code,
    "LINKS_NOT_ALLOWED",
  );
  assert.equal(
    validateWorkshopProposalInput({ oldText: "a", newText: 'Dijo "hola mundo' }).code,
    "UNBALANCED_DELIMITERS",
  );
  assert.equal(
    validateWorkshopProposalInput({ oldText: "En el principio", newText: "Al comienzo creó Dios los cielos." }).ok,
    true,
  );
});

test("SLICE-EKO-WSH1-01 ephemeral sessionStorage tray accumulates items and auto-clears on 201 relay success", async () => {
  const storage = makeMockSessionStorage();
  enqueueWorkshopApproval({ lang: "es", ref: "GEN.1.1", oldText: "En el principio..." }, storage);
  const resAdd = enqueueWorkshopSuggestion(
    {
      lang: "es",
      ref: "JHN.1.1",
      strongId: "G0746",
      oldText: "En el principio era el Verbo",
      newText: "Desde el comienzo existía la Palabra",
      reasonTag: "naturalness",
      note: "Más claro al oído actual",
    },
    storage,
  );
  assert.equal(resAdd.ok, true);
  assert.equal(loadWorkshopTray(storage).length, 2);

  const batch = buildCommunityReviewBatch({
    lang: "es",
    uiLocale: "es",
    items: loadWorkshopTray(storage),
    now: new Date("2026-11-28T18:00:00Z"),
  });
  assert.equal(batch.version, COMMUNITY_REVIEW_BATCH_VERSION);
  assert.equal(batch.created_at_day, "2026-11-28");
  assert.equal(batch.items.length, 2);
  assert.equal("ip" in batch, false);
  assert.equal("userAgent" in batch, false);

  let postedBody = null;
  const submitRes = await submitWorkshopBatch({
    endpoint: "https://ekovoz-inbox.example.workers.dev",
    batch,
    storage,
    fetchImpl: async (_url, opts) => {
      postedBody = JSON.parse(opts.body);
      return {
        status: 201,
        json: async () => ({ ok: true, issue_number: 42 }),
      };
    },
  });
  assert.equal(submitRes.ok, true);
  assert.equal(submitRes.issueNumber, 42);
  assert.equal(postedBody.website, "");
  assert.ok(postedBody.pow && Number.isInteger(postedBody.pow.nonce));
  assert.equal(loadWorkshopTray(storage).length, 0);

  // Allowlist: scriptureearth.org pasa mientras spam externo es bloqueado
  assert.equal(
    validateWorkshopProposalInput({ oldText: "a", newText: "Ver https://scriptureearth.org/data/stp/" }).ok,
    true,
  );
  // Fallback FIPS 180-4 cuando crypto.subtle no existe (Quine file:///)
  const { sha256HexClient, sha256SyncHex } = await import("../../web/mostrador/inbox_relay_transport.js");
  assert.equal(await sha256HexClient("ekovoz-test"), sha256SyncHex("ekovoz-test"));
});

test("SLICE-EKO-WSH1-01 preserves tray intact when offline or relay unreachable and builds offline backups", async () => {
  const storage = makeMockSessionStorage();
  enqueueWorkshopApproval({ lang: "es", ref: "PSA.23.1", oldText: "El Señor es mi pastor" }, storage);
  const batch = buildCommunityReviewBatch({ lang: "es", items: loadWorkshopTray(storage) });

  const failRes = await submitWorkshopBatch({
    endpoint: "https://ekovoz-inbox.example.workers.dev",
    batch,
    storage,
    fetchImpl: async () => {
      throw new Error("OFFLINE");
    },
  });
  assert.equal(failRes.ok, false);
  assert.equal(failRes.mode, "network_error");
  assert.equal(loadWorkshopTray(storage).length, 1);

  const textSummary = formatWorkshopBatchHumanText(batch, "es");
  assert.ok(textSummary.includes("PSA.23.1"));
  const jsonText = serializeWorkshopBatchJson(batch);
  assert.ok(jsonText.includes("ekovoz-batch-v1"));
  const ghUrl = buildDirectGithubBatchIssueUrl(batch);
  assert.ok(ghUrl.startsWith("https://github.com/ekovoz/ekovoz/issues/new"));

  removeWorkshopTrayItem("approved:es:PSA.23.1", storage);
  assert.equal(loadWorkshopTray(storage).length, 0);
  clearWorkshopTray(storage);
});

test("SLICE_HIG4_B08: OONI no_sample marca uncertain_no_sample+preferLocalMirror y soporte sondea /health solo al abrir", async () => {
  const { hydrateOoniStateFromSnapshot } = await import("../../web/mostrador/distribution_and_ooni_client.js");
  const { probeInboxRelayHealthLazy } = await import("../../web/mostrador/workshop_inbox_client.js");
  const { bindSupportContactDialog } = await import("../../web/mostrador/support_contact_modal.js");

  const stNoSample = {};
  const resNoSample = hydrateOoniStateFromSnapshot(stNoSample, { status: "no_sample", default_regime: "R1" }, "ZZ");
  assert.equal(resNoSample.ooniSeStatus, "uncertain_no_sample");
  assert.equal(resNoSample.preferLocalMirror, true);
  assert.equal(stNoSample.preferLocalMirror, true);

  let healthHits = 0;
  const healthOk = await probeInboxRelayHealthLazy({
    endpoint: "https://ekovoz-inbox.example.workers.dev",
    fetchImpl: async (url) => {
      healthHits += 1;
      assert.match(String(url), /\/health$/);
      return { ok: true, status: 200, json: async () => ({ status: "ok" }) };
    },
  });
  assert.equal(healthHits, 1);
  assert.equal(healthOk.reachable, true);

  let modalHealthHits = 0;
  const elements = new Map();
  const makeEl = (id) => {
    const ls = new Map();
    const el = {
      id,
      innerHTML: "",
      textContent: "",
      open: false,
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      removeAttribute(k) { delete this.attrs[k]; },
      addEventListener(type, fn) {
        if (!ls.has(type)) ls.set(type, []);
        ls.get(type).push(fn);
      },
      async trigger(type, ...args) {
        for (const fn of ls.get(type) || []) await fn(...args);
      },
    };
    elements.set(id, el);
    return el;
  };
  const btn = makeEl("footerContactBtn");
  makeEl("supportContactDialog");
  makeEl("supportContactDialogBody");
  makeEl("btnCloseSupportDialog");
  makeEl("supportRelayHealthStatus");
  makeEl("supportReportStatus");

  bindSupportContactDialog({
    state: { uiLocale: "es" },
    getEl: (id) => elements.get(id) || null,
    endpoint: "https://ekovoz-inbox.example.workers.dev",
    fetchImpl: async (url) => {
      modalHealthHits += 1;
      assert.match(String(url), /\/health$/);
      return { ok: true, status: 200, json: async () => ({ ok: true }) };
    },
  });
  assert.equal(modalHealthHits, 0, "No health probe on cold mount");
  await btn.trigger("click");
  await new Promise((r) => setTimeout(r, 15));
  assert.equal(modalHealthHits, 0, "SLICE-HIG17B-09: Opening modal fires 0 passive GET /health probes");
  await elements.get("supportContactDialogBody").trigger("click", { target: { id: "btnCheckRelayHealth" } });
  await new Promise((r) => setTimeout(r, 15));
  assert.equal(modalHealthHits, 1, "Explicit user click on Check relay triggers 1 lazy /health probe");
  assert.equal(elements.get("supportRelayHealthStatus").attrs["data-relay-reachable"], "true");
});

test("SLICE_MA_B04: Zero passive /health probes in R3-R5, stp NT elicitation skips GEN.3.1, IDB vs PoW separation", async () => {
  const { probeInboxRelayHealthLazy, renderStorageAndRelayBoundaryHtml } = await import("../../web/mostrador/workshop_inbox_client.js");
  const { filterElicitationItemsByCorpus, renderElicitSessionCardHtml } = await import("../../web/mostrador/workshop_elicit_and_cldf.js");

  let r3Hits = 0;
  for (const reg of ["R3", "R4", "R5"]) {
    const res = await probeInboxRelayHealthLazy({
      endpoint: "https://ekovoz-inbox.example.workers.dev",
      regime: reg,
      fetchImpl: async () => { r3Hits += 1; return { ok: true, status: 200 }; },
    });
    assert.equal(res.skippedByRegime, true);
    assert.equal(res.reachable, false);
  }
  assert.equal(r3Hits, 0, "R3-R5 regimes must trigger 0 GET /health probes");

  const filteredStp = filterElicitationItemsByCorpus([
    { verse_id: "GEN.3.1", rung: "R1" },
    { verse_id: "MAT.5.3", rung: "R1" },
  ], { lang: "stp" });
  assert.deepEqual(filteredStp.map((x) => x.verse_id), ["MAT.5.3"]);
  const stpHtml = renderElicitSessionCardHtml([{ verse_id: "GEN.3.1" }], "es", { lang: "stp", activeBook: "MAT" });
  assert.doesNotMatch(stpHtml, /GEN\.3\.1/);
  assert.match(stpHtml, /MAT\.5\.3/);

  const boundaryHtml = renderStorageAndRelayBoundaryHtml({ uiLocale: "es", empiricalRegime: "R4" });
  assert.match(boundaryHtml, /en tu dispositivo/i);
  assert.match(boundaryHtml, /data-storage-mode="idb-local-vs-pow-relay"/);
  assert.match(boundaryHtml, /R3–R5/);
});
