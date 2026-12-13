import assert from "node:assert/strict";
import test from "node:test";

import {
  MAX_BODY_BYTES,
  MAX_CONTACT_BODY_BYTES,
  handleInboxRequest,
  isOriginAllowed,
  validateIncomingBatch,
  validateIncomingContact,
} from "../src/index.js";
import { computePowPayloadDigest, solvePayloadPow } from "../src/pow_guard.js";

function makeValidBatch() {
  return {
    version: "ekovoz-batch-v1",
    lang: "es",
    ui_locale: "es",
    created_at_day: "2026-12-02",
    items: [
      {
        kind: "suggestion",
        ref: "JHN.1.1",
        strong_id: "G0746",
        old_text: "En el principio era el Verbo",
        new_text: "En el principio existía la Palabra",
        reason_tag: "naturalness",
        note: "Más comprensible en voz alta https://ekovoz.github.io/?work=biblia",
      },
    ],
    website: "",
  };
}

function makeValidContact(overrides = {}) {
  return {
    version: "ekovoz-contact-v1",
    topic: "translation",
    message: "Revisar Lucas 1:5 en https://scriptureearth.org/data/stp/",
    reply_contact: "@traductor_local",
    context: {
      work: "biblia",
      lang: "stp",
      ref: "LUK.1.5",
      ui_locale: "es",
      route: "?work=biblia&lang=stp",
      protocol: "https:",
    },
    dwell_ms: 4200,
    website_hp: "",
    ...overrides,
  };
}

async function attachPow(payload, nowMs = Date.now(), difficultyBits = 8) {
  const payloadDigest = await computePowPayloadDigest(payload);
  const pow = await solvePayloadPow({ payloadDigest, tsMs: nowMs, difficultyBits });
  return { ...payload, pow };
}

function makeEnv(overrides = {}) {
  return {
    GITHUB_TOKEN: "ghp_test_token_minimal_scope",
    GITHUB_OWNER: "ekovoz",
    GITHUB_REPO: "ekovoz-inbox",
    RESEND_API_KEY: "mock_resend_key_for_unit_test",
    OPERATOR_EMAIL: "operator-secret-placeholder@invalid.test",
    ALLOWED_ORIGINS: "https://ekovoz.github.io,http://localhost,http://127.0.0.1",
    ALLOW_NULL_ORIGIN: "true",
    POW_DIFFICULTY_BITS: "8",
    MIN_DWELL_MS: "1500",
    MAX_REQUESTS_PER_WINDOW: "10",
    RATE_WINDOW_MS: "60000",
    ...overrides,
  };
}

test("SLICE-EKO-INB1-01 GET /health reports sink readiness without exposing secrets", async () => {
  const okResp = await handleInboxRequest(new Request("https://relay.example/health"), makeEnv());
  assert.equal(okResp.status, 200);
  const okBody = await okResp.json();
  assert.equal(okBody.ok, true);
  assert.equal(okBody.email_configured, true);
  assert.equal(okBody.github_configured, true);
  assert.equal(JSON.stringify(okBody).includes("mock_resend_key"), false);
  assert.equal(JSON.stringify(okBody).includes("operator-secret-placeholder"), false);

  const downResp = await handleInboxRequest(
    new Request("https://relay.example/health"),
    makeEnv({ RESEND_API_KEY: "", OPERATOR_EMAIL: "", GITHUB_TOKEN: "" }),
  );
  assert.equal(downResp.status, 503);
});

test("SLICE-EKO-INB1-02 CORS allowlist permits Origin null ONLY without Access-Control-Allow-Credentials", async () => {
  const env = makeEnv();
  assert.equal(isOriginAllowed("https://ekovoz.github.io", env), true);
  assert.equal(isOriginAllowed("http://127.0.0.1:4173", env), true);
  assert.equal(isOriginAllowed("null", env), true);
  assert.equal(isOriginAllowed("null", makeEnv({ ALLOW_NULL_ORIGIN: "false" })), false);
  assert.equal(isOriginAllowed("https://evil.example", env), false);

  const optsReq = new Request("https://relay.example/", {
    method: "OPTIONS",
    headers: { Origin: "null" },
  });
  const resp = await handleInboxRequest(optsReq, env);
  assert.equal(resp.status, 204);
  assert.equal(resp.headers.get("Access-Control-Allow-Origin"), "null");
  assert.equal(resp.headers.get("Access-Control-Allow-Credentials"), null);
});

test("SLICE-EKO-INB1-03 silently drops honeypot bots and rejects missing/expired PoW or fast dwell_ms", async () => {
  let called = 0;
  const hpBody = { ...makeValidContact(), website_hp: "http://bot-spam.example" };
  const hpResp = await handleInboxRequest(
    new Request("https://relay.example/", {
      method: "POST",
      headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "203.0.113.5" },
      body: JSON.stringify(hpBody),
    }),
    makeEnv(),
    {
      nowMs: 1000000,
      fetchImpl: async () => {
        called += 1;
        return new Response("{}", { status: 201 });
      },
    },
  );
  assert.equal(hpResp.status, 202);
  assert.equal(called, 0);

  const nowMs = 1000000;
  const fastPayload = await attachPow(makeValidContact({ dwell_ms: 400 }), nowMs, 8);
  const fastResp = await handleInboxRequest(
    new Request("https://relay.example/", {
      method: "POST",
      headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "203.0.113.6" },
      body: JSON.stringify(fastPayload),
    }),
    makeEnv(),
    { nowMs },
  );
  assert.equal(fastResp.status, 422);

  const noPowResp = await handleInboxRequest(
    new Request("https://relay.example/", {
      method: "POST",
      headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "203.0.113.7" },
      body: JSON.stringify(makeValidContact()),
    }),
    makeEnv(),
    { nowMs },
  );
  assert.equal(noPowResp.status, 422);
});

test("SLICE-EKO-INB1-04 enforces body caps and URL ecosystem allowlist (blocks external phishing)", async () => {
  const bigStr = "a".repeat(MAX_BODY_BYTES + 128);
  const bigResp = await handleInboxRequest(
    new Request("https://relay.example/", {
      method: "POST",
      headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "198.51.100.1" },
      body: bigStr,
    }),
    makeEnv(),
    { nowMs: 2000000 },
  );
  assert.equal(bigResp.status, 413);

  const bigContact = makeValidContact({
    message: "a".repeat(MAX_CONTACT_BODY_BYTES),
  });
  const bigContactResp = await handleInboxRequest(
    new Request("https://relay.example/", {
      method: "POST",
      headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "198.51.100.2" },
      body: JSON.stringify(bigContact),
    }),
    makeEnv(),
    { nowMs: 2000000 },
  );
  assert.equal(bigContactResp.status, 413);

  const spamBatch = makeValidBatch();
  spamBatch.items[0].note = "visit https://phishing.example";
  assert.equal(validateIncomingBatch(spamBatch).ok, false);

  const spamContact = makeValidContact({ message: "Mira https://spam-casino.example" });
  assert.equal(validateIncomingContact(spamContact).ok, false);
});

test("SLICE-EKO-INB1-05 ekovoz-contact-v1 sends pure text/plain to Resend without reply_to or CRLF injection", async () => {
  const nowMs = 3000000;
  const contact = await attachPow(
    makeValidContact({ reply_contact: "user@test.org\r\nBcc: evil@attacker.test" }),
    nowMs,
    8,
  );
  let capturedUrl = "";
  let capturedBody = null;
  const resp = await handleInboxRequest(
    new Request("https://relay.example/", {
      method: "POST",
      headers: {
        Origin: "null",
        "CF-Connecting-IP": "198.51.100.99",
        "User-Agent": "SensitiveAgent",
      },
      body: JSON.stringify(contact),
    }),
    makeEnv(),
    {
      nowMs,
      fetchImpl: async (url, opts) => {
        capturedUrl = url;
        capturedBody = JSON.parse(opts.body);
        return new Response(JSON.stringify({ id: "email_123" }), { status: 200 });
      },
    },
  );
  assert.equal(resp.status, 201);
  assert.equal(capturedUrl, "https://api.resend.com/emails");
  assert.equal(capturedBody.html, undefined);
  assert.equal(capturedBody.reply_to, undefined);
  assert.equal(/[\r\n]/.test(capturedBody.subject), false);
  assert.ok(capturedBody.text.includes("AVISO DE PRIVACIDAD"));
  assert.equal(capturedBody.text.includes("198.51.100.99"), false);
  assert.equal(capturedBody.text.includes("SensitiveAgent"), false);
});

test("SLICE-EKO-INB1-06 dual sink fallback: Resend 429 falls back to GitHub Issue & GitHub down falls back to Resend", async () => {
  const nowMs = 4000000;
  const contactPayload = await attachPow(makeValidContact(), nowMs, 8);
  const calls1 = [];
  const respContactFallback = await handleInboxRequest(
    new Request("https://relay.example/", {
      method: "POST",
      headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "198.51.100.10" },
      body: JSON.stringify(contactPayload),
    }),
    makeEnv(),
    {
      nowMs,
      fetchImpl: async (url) => {
        calls1.push(url);
        if (url.includes("resend.com")) return new Response("{}", { status: 429 });
        return new Response(JSON.stringify({ number: 88 }), { status: 201 });
      },
    },
  );
  assert.equal(respContactFallback.status, 201);
  const body1 = await respContactFallback.json();
  assert.equal(body1.channel, "github-fallback");
  assert.equal(body1.issue_number, 88);

  const batchPayload = await attachPow(makeValidBatch(), nowMs, 8);
  const respBatchFallback = await handleInboxRequest(
    new Request("https://relay.example/", {
      method: "POST",
      headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "198.51.100.11" },
      body: JSON.stringify(batchPayload),
    }),
    makeEnv(),
    {
      nowMs,
      fetchImpl: async (url, opts) => {
        if (url.includes("api.github.com")) return new Response("{}", { status: 401 });
        const email = JSON.parse(opts.body);
        assert.match(email.subject, /^\[FALLBACK-GITHUB-DOWN\]/);
        return new Response(JSON.stringify({ id: "em_fallback_1" }), { status: 200 });
      },
    },
  );
  assert.equal(respBatchFallback.status, 201);
  const body2 = await respBatchFallback.json();
  assert.equal(body2.channel, "email-fallback");
});

test("SLICE-EKO-INB1-07 forwards clean batch to ekovoz-inbox + sends Resend alert + enforces rate limit (429)", async () => {
  const nowMs = 5000000;
  const batchPayload = await attachPow(makeValidBatch(), nowMs, 8);
  const seenUrls = [];
  const env = makeEnv({ MAX_REQUESTS_PER_WINDOW: "2", RATE_WINDOW_MS: "60000" });
  const makeReq = () =>
    new Request("https://relay.example/", {
      method: "POST",
      headers: {
        Origin: "https://ekovoz.github.io",
        "CF-Connecting-IP": "192.0.2.50",
        "User-Agent": "Mozilla/5.0 SecretPhone",
        Referer: "https://sensitive-network.local/page",
      },
      body: JSON.stringify(batchPayload),
    });

  const mockFetch = async (url, opts) => {
    seenUrls.push(url);
    if (url.includes("api.github.com")) {
      assert.equal(opts.headers["User-Agent"], "ekovoz-inbox-relay/2.0");
      assert.equal(opts.body.includes("192.0.2.50"), false);
      assert.equal(opts.body.includes("SecretPhone"), false);
      assert.equal(opts.body.includes("sensitive-network.local"), false);
      assert.ok(opts.body.includes("[EKOVOZ-BATCH] [es] (1 items)"));
      return new Response(JSON.stringify({ number: 77 }), { status: 201 });
    }
    return new Response(JSON.stringify({ id: "em_alert" }), { status: 200 });
  };

  const r1 = await handleInboxRequest(makeReq(), env, { nowMs, fetchImpl: mockFetch });
  const r2 = await handleInboxRequest(makeReq(), env, { nowMs: nowMs + 100, fetchImpl: mockFetch });
  const r3 = await handleInboxRequest(makeReq(), env, { nowMs: nowMs + 200, fetchImpl: mockFetch });
  assert.equal(r1.status, 201);
  assert.ok(seenUrls.some((u) => u.includes("api.github.com")));
  assert.ok(seenUrls.some((u) => u.includes("api.resend.com")));
  assert.equal(r2.status, 201);
  assert.equal(r3.status, 429);
});

test("SLICE-EKO-INB1-08 uses native Workers INBOX_RATE_LIMITER binding when provided", async () => {
  const nowMs = 6000000;
  const payload = await attachPow(makeValidContact(), nowMs, 8);
  let limiterCalls = 0;
  const env = makeEnv({
    INBOX_RATE_LIMITER: {
      async limit({ key }) {
        limiterCalls += 1;
        assert.match(key, /^rl:/);
        return { success: false };
      },
    },
  });
  const resp = await handleInboxRequest(
    new Request("https://relay.example/", {
      method: "POST",
      headers: { Origin: "https://ekovoz.github.io", "CF-Connecting-IP": "192.0.2.77" },
      body: JSON.stringify(payload),
    }),
    env,
    { nowMs },
  );
  assert.equal(resp.status, 429);
  assert.equal(limiterCalls, 1);
});
