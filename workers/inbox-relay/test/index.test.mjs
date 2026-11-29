import assert from "node:assert/strict";
import test from "node:test";

import {
  MAX_BODY_BYTES,
  handleInboxRequest,
  isOriginAllowed,
  validateIncomingBatch,
} from "../src/index.js";

function makeValidBatch() {
  return {
    version: "ekovoz-batch-v1",
    lang: "es",
    ui_locale: "es",
    created_at_day: "2026-11-28",
    items: [
      {
        kind: "suggestion",
        ref: "JHN.1.1",
        strong_id: "G0746",
        old_text: "En el principio era el Verbo",
        new_text: "En el principio existía la Palabra",
        reason_tag: "naturalness",
        note: "Más comprensible en voz alta",
      },
    ],
    website: "",
  };
}

function makeEnv(overrides = {}) {
  return {
    GITHUB_TOKEN: "ghp_test_token_minimal_scope",
    GITHUB_OWNER: "ekovoz",
    GITHUB_REPO: "ekovoz-inbox",
    ALLOWED_ORIGINS: "https://ekovoz.github.io,http://localhost,http://127.0.0.1",
    MAX_REQUESTS_PER_WINDOW: "10",
    RATE_WINDOW_MS: "60000",
    ...overrides,
  };
}

test("SLICE-EKO-WSH1-03 CORS allowlist + OPTIONS preflight", async () => {
  const env = makeEnv();
  assert.equal(isOriginAllowed("https://ekovoz.github.io", env), true);
  assert.equal(isOriginAllowed("http://127.0.0.1:4173", env), true);
  assert.equal(isOriginAllowed("https://evil.example", env), false);

  const optsReq = new Request("https://relay.example/", {
    method: "OPTIONS",
    headers: { Origin: "https://ekovoz.github.io" },
  });
  const resp = await handleInboxRequest(optsReq, env);
  assert.equal(resp.status, 204);
  assert.equal(resp.headers.get("Access-Control-Allow-Origin"), "https://ekovoz.github.io");
});

test("SLICE-EKO-WSH1-03 silently drops honeypot bots with 0 upstream GitHub calls", async () => {
  let called = 0;
  const body = { ...makeValidBatch(), website: "http://bot-spam.example" };
  const req = new Request("https://relay.example/", {
    method: "POST",
    headers: {
      Origin: "https://ekovoz.github.io",
      "CF-Connecting-IP": "203.0.113.5",
      "User-Agent": "SensitiveClient/1.0",
    },
    body: JSON.stringify(body),
  });
  const resp = await handleInboxRequest(req, makeEnv(), {
    nowMs: 100000,
    fetchImpl: async () => {
      called += 1;
      return new Response("{}", { status: 201 });
    },
  });
  assert.equal(resp.status, 202);
  assert.equal(called, 0);
});

test("SLICE-EKO-WSH1-03 rejects oversized bodies (413) and URL spam (422)", async () => {
  const bigStr = "a".repeat(MAX_BODY_BYTES + 128);
  const bigReq = new Request("https://relay.example/", {
    method: "POST",
    headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "198.51.100.1" },
    body: bigStr,
  });
  const bigResp = await handleInboxRequest(bigReq, makeEnv(), { nowMs: 200000 });
  assert.equal(bigResp.status, 413);

  const spamBatch = makeValidBatch();
  spamBatch.items[0].note = "visit https://phishing.example";
  assert.equal(validateIncomingBatch(spamBatch).ok, false);

  const spamReq = new Request("https://relay.example/", {
    method: "POST",
    headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "198.51.100.2" },
    body: JSON.stringify(spamBatch),
  });
  const spamResp = await handleInboxRequest(spamReq, makeEnv(), { nowMs: 200000 });
  assert.equal(spamResp.status, 422);
});

test("SLICE-EKO-WSH1-03 forwards clean batch to ekovoz-inbox with ZERO IP, User-Agent, or Referer leakage", async () => {
  let capturedUrl = "";
  let capturedOpts = null;
  const req = new Request("https://relay.example/", {
    method: "POST",
    headers: {
      Origin: "https://ekovoz.github.io",
      "CF-Connecting-IP": "198.51.100.99",
      "User-Agent": "Mozilla/5.0 SecretPhone",
      Referer: "https://sensitive-network.local/page",
      "CF-IPCountry": "XX",
    },
    body: JSON.stringify(makeValidBatch()),
  });

  const resp = await handleInboxRequest(req, makeEnv(), {
    nowMs: 300000,
    fetchImpl: async (url, opts) => {
      capturedUrl = url;
      capturedOpts = opts;
      return new Response(JSON.stringify({ number: 77 }), { status: 201 });
    },
  });
  assert.equal(resp.status, 201);
  assert.equal(capturedUrl, "https://api.github.com/repos/ekovoz/ekovoz-inbox/issues");
  assert.equal(capturedOpts.headers["User-Agent"], "ekovoz-inbox-relay/1.0");
  const serializedBody = capturedOpts.body;
  assert.equal(serializedBody.includes("198.51.100.99"), false);
  assert.equal(serializedBody.includes("SecretPhone"), false);
  assert.equal(serializedBody.includes("sensitive-network.local"), false);
  assert.ok(serializedBody.includes("[EKOVOZ-BATCH] [es] (1 items)"));
});

test("SLICE-EKO-WSH1-03 enforces ephemeral sliding-window rate limit (429)", async () => {
  const env = makeEnv({ MAX_REQUESTS_PER_WINDOW: "2", RATE_WINDOW_MS: "60000" });
  const makeReq = () =>
    new Request("https://relay.example/", {
      method: "POST",
      headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "192.0.2.50" },
      body: JSON.stringify(makeValidBatch()),
    });
  const okFetch = async () => new Response(JSON.stringify({ number: 1 }), { status: 201 });
  const r1 = await handleInboxRequest(makeReq(), env, { nowMs: 400000, fetchImpl: okFetch });
  const r2 = await handleInboxRequest(makeReq(), env, { nowMs: 400100, fetchImpl: okFetch });
  const r3 = await handleInboxRequest(makeReq(), env, { nowMs: 400200, fetchImpl: okFetch });
  assert.equal(r1.status, 201);
  assert.equal(r2.status, 201);
  assert.equal(r3.status, 429);
});
