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
  assert.equal(loadWorkshopTray(storage).length, 0);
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
