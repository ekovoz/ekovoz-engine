// ============================================================================
// workers/inbox-relay/src/sinks.js — Doble Sumidero Tolerante a Fallos
// Resend REST API (text/plain puro, 0 deps) <-> GitHub Issues Privado
// ============================================================================

import {
  formatBatchAlertEmailText,
  formatContactEmailText,
  formatContactGithubIssuePayload,
  formatGithubIssuePayload,
} from "./payload_contract.js";

const DEFAULT_RESEND_FROM = "Ekovoz Relay <onboarding@resend.dev>";

export async function sendResendPlainEmail({
  apiKey,
  to,
  from = DEFAULT_RESEND_FROM,
  subject,
  text,
  fetchImpl = fetch,
}) {
  const cleanKey = String(apiKey || "").trim();
  const cleanTo = String(to || "").trim();
  if (!cleanKey || !cleanTo) {
    return { ok: false, configured: false, status: 0, quotaExceeded: false };
  }
  let resp = null;
  try {
    resp = await fetchImpl("https://api.resend.com/emails", {
      method: "POST",
      headers: {
        Authorization: `Bearer ${cleanKey}`,
        "Content-Type": "application/json",
      },
      // Regla estricta (Composition Kills USENIX '20 + D4-INB): text/plain puro y 0 reply_to.
      body: JSON.stringify({
        from: String(from || DEFAULT_RESEND_FROM).trim(),
        to: [cleanTo],
        subject,
        text,
      }),
    });
  } catch {
    return { ok: false, configured: true, status: 0, quotaExceeded: false };
  }

  const status = Number(resp?.status || 0);
  if (!resp || !resp.ok) {
    return {
      ok: false,
      configured: true,
      status,
      quotaExceeded: status === 429,
    };
  }
  let data = null;
  try {
    data = await resp.json();
  } catch {
    data = null;
  }
  return {
    ok: true,
    configured: true,
    status,
    quotaExceeded: false,
    id: data?.id ?? null,
  };
}

export async function createGithubInboxIssue({
  token,
  owner = "ekovoz",
  repo = "ekovoz-inbox",
  issuePayload,
  fetchImpl = fetch,
}) {
  const cleanToken = String(token || "").trim();
  const cleanOwner = String(owner || "ekovoz").trim();
  const cleanRepo = String(repo || "ekovoz-inbox").trim();
  if (!cleanToken || !cleanOwner || !cleanRepo) {
    return { ok: false, configured: false, status: 0, issueNumber: null };
  }
  let resp = null;
  try {
    resp = await fetchImpl(
      `https://api.github.com/repos/${encodeURIComponent(cleanOwner)}/${encodeURIComponent(cleanRepo)}/issues`,
      {
        method: "POST",
        headers: {
          Authorization: `Bearer ${cleanToken}`,
          Accept: "application/vnd.github+json",
          "X-GitHub-Api-Version": "2022-11-28",
          "User-Agent": "ekovoz-inbox-relay/2.0",
          "Content-Type": "application/json",
        },
        body: JSON.stringify(issuePayload),
      },
    );
  } catch {
    return { ok: false, configured: true, status: 0, issueNumber: null };
  }
  const status = Number(resp?.status || 0);
  if (!resp || !resp.ok) {
    return { ok: false, configured: true, status, issueNumber: null };
  }
  let data = null;
  try {
    data = await resp.json();
  } catch {
    data = null;
  }
  return {
    ok: true,
    configured: true,
    status,
    issueNumber: data?.number ?? null,
  };
}

export async function deliverContactToSinks(contact, env = {}, fetchImpl = fetch) {
  const apiKey = String(env?.RESEND_API_KEY || "").trim();
  const operatorEmail = String(env?.OPERATOR_EMAIL || "").trim();
  const resendFrom = String(env?.RESEND_FROM || DEFAULT_RESEND_FROM).trim();
  const ghToken = String(env?.GITHUB_TOKEN || "").trim();
  const owner = String(env?.GITHUB_OWNER || "ekovoz").trim();
  const repo = String(env?.GITHUB_REPO || "ekovoz-inbox").trim();

  const hasEmail = Boolean(apiKey && operatorEmail);
  const hasGithub = Boolean(ghToken && owner && repo);
  if (!hasEmail && !hasGithub) {
    return { ok: false, status: 503, error: "RELAY_NOT_CONFIGURED" };
  }

  let emailRes = { ok: false, quotaExceeded: false, id: null };
  if (hasEmail) {
    const { subject, text } = formatContactEmailText(contact);
    emailRes = await sendResendPlainEmail({
      apiKey,
      to: operatorEmail,
      from: resendFrom,
      subject,
      text,
      fetchImpl,
    });
  }

  let ghRes = { ok: false, issueNumber: null };
  const archiveOptional = String(env?.ARCHIVE_CONTACT_TO_GITHUB || "").trim() === "true";
  if (hasGithub && (!emailRes.ok || archiveOptional)) {
    const fallbackReason = emailRes.quotaExceeded
      ? "FALLBACK-EMAIL-QUOTA"
      : !emailRes.ok && hasEmail
        ? "FALLBACK-EMAIL-DOWN"
        : "";
    ghRes = await createGithubInboxIssue({
      token: ghToken,
      owner,
      repo,
      issuePayload: formatContactGithubIssuePayload(contact, { fallbackReason }),
      fetchImpl,
    });
  }

  if (emailRes.ok || ghRes.ok) {
    return {
      ok: true,
      status: 201,
      channel: emailRes.ok ? (ghRes.ok ? "email+github" : "email") : "github-fallback",
      email_id: emailRes.id ?? null,
      issue_number: ghRes.issueNumber ?? null,
    };
  }
  return { ok: false, status: 502, error: "UPSTREAM_INBOX_FAILED" };
}

export async function deliverBatchToSinks(batch, env = {}, fetchImpl = fetch) {
  const apiKey = String(env?.RESEND_API_KEY || "").trim();
  const operatorEmail = String(env?.OPERATOR_EMAIL || "").trim();
  const resendFrom = String(env?.RESEND_FROM || DEFAULT_RESEND_FROM).trim();
  const ghToken = String(env?.GITHUB_TOKEN || "").trim();
  const owner = String(env?.GITHUB_OWNER || "ekovoz").trim();
  const repo = String(env?.GITHUB_REPO || "ekovoz-inbox").trim();

  const hasEmail = Boolean(apiKey && operatorEmail);
  const hasGithub = Boolean(ghToken && owner && repo);
  if (!hasGithub && !hasEmail) {
    return { ok: false, status: 503, error: "RELAY_NOT_CONFIGURED" };
  }

  let ghRes = { ok: false, issueNumber: null };
  if (hasGithub) {
    ghRes = await createGithubInboxIssue({
      token: ghToken,
      owner,
      repo,
      issuePayload: formatGithubIssuePayload(batch),
      fetchImpl,
    });
  }

  if (ghRes.ok) {
    let alertSent = false;
    if (hasEmail) {
      const { subject, text } = formatBatchAlertEmailText(batch, { issueNumber: ghRes.issueNumber });
      const alertRes = await sendResendPlainEmail({
        apiKey,
        to: operatorEmail,
        from: resendFrom,
        subject,
        text,
        fetchImpl,
      });
      alertSent = alertRes.ok;
    }
    return {
      ok: true,
      status: 201,
      channel: alertSent ? "github+email-alert" : "github",
      issue_number: ghRes.issueNumber ?? null,
    };
  }

  if (hasEmail) {
    const { subject, text } = formatBatchAlertEmailText(batch, {
      fallbackReason: hasGithub ? "FALLBACK-GITHUB-DOWN" : "EMAIL-PRIMARY",
    });
    const emailRes = await sendResendPlainEmail({
      apiKey,
      to: operatorEmail,
      from: resendFrom,
      subject,
      text,
      fetchImpl,
    });
    if (emailRes.ok) {
      return {
        ok: true,
        status: 201,
        channel: "email-fallback",
        email_id: emailRes.id ?? null,
        issue_number: null,
      };
    }
  }

  return { ok: false, status: 502, error: "UPSTREAM_INBOX_FAILED" };
}

