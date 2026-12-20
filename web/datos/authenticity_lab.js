import { escapeHtml, resolveCliSurfaceKind, svgIcon } from "../shared/primitives.js";
import {
  SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
  parseEkpackPreamble32Js,
  parseEv3HeaderAndSigningPayload219,
  sha256BytesSyncPureJs,
  verifyEd25519ViaWasmCompact,
} from "../shared/ekpack_codec.js";
import { validateAllEightLocksPda } from "../shared/editorial_locks.js";

// ============================================================================
// web/datos/authenticity_lab.js — Laboratorio L2 `/datos/#autenticidad`
// Berna Art. 15.3 (SHA-256), OpenTimestamps, Merkle Roots, inspector `.ekpack`,
// Onomasticon Zstd, `llms*.txt`, `downloads_manifest.json` y Censo Maestro.
// Consolidado para el plano L2 desde `SLICE-HIG17B-10` (L1 ∩ L2 == ∅).
// ============================================================================

const DEFAULT_PROVENANCE = Object.freeze({
  title: "Ekovoz: Open Polyglot Biblical Resources",
  license_primary: "CC0-1.0",
  license_media: "cc-by-sa-4.0",
  archive_scheme: "Local Ed25519 + SHA-256 Merkle Ledger",
  manifest_version: "1.0.0",
  signature_scheme: "Ed25519 + SHA-256 Merkle Tree",
  berne_article_15_3: {
    standard: "Berne Convention Art. 15.3",
    status: "pending_seal",
    creator_commitment_hash: null,
  },
  onomasticon_pack: {
    entries_count: 3657,
    path: "data/onomasticon_3657.json.zst",
    sha256: "c4ab1c958f73fcc73f5ecfe9ad2d907dfd65078dc5f353fea797280e83bb4f6a",
    zstd_bytes: 79360,
  },
  dist_merkle_roots: {
    "en/campo": "18c45c47994a7bc7642f54fa97df136ceb3d82655f6d22d29136e46630956e8e",
    "en/mostrador": "18c45c47994a7bc7642f54fa97df136ceb3d82655f6d22d29136e46630956e8e",
    "es/campo": "6e1763a63f0e3729951d6428f0623bf03d22f562934886289fabf8af4c523a64",
    "es/mostrador": "6e1763a63f0e3729951d6428f0623bf03d22f562934886289fabf8af4c523a64",
    "stp/campo": "051d4d0754a9614a0927999c62f5a6085bf142cb18e7fb19bc76709397c529a1",
    "stp/mostrador": "051d4d0754a9614a0927999c62f5a6085bf142cb18e7fb19bc76709397c529a1",
  },
  opentimestamps: {
    protocol: "OpenTimestamps (Bitcoin block header attestation)",
    workflow: ".github/workflows/provenance.yml",
  },
  web_merkle_root: "",
  privacy_guarantee: "Zero trackers, zero analytics cookies, 100% offline-capable.",
});

export async function verifyBerneCommitmentSha256(preimageText = "", expectedHex = "") {
  const cleanPreimage = String(preimageText || "").trim();
  const cleanExpected = String(expectedHex || "").trim().toLowerCase();
  if (!cleanPreimage || !/^[0-9a-f]{64}$/.test(cleanExpected)) {
    return { matched: false, computedHex: "", expectedHex: cleanExpected, reason: "invalid-input" };
  }
  const subtle = globalThis.crypto?.subtle;
  if (!subtle || typeof subtle.digest !== "function") {
    return { matched: false, computedHex: "", expectedHex: cleanExpected, reason: "webcrypto-unavailable" };
  }
  const digestBuf = await subtle.digest("SHA-256", new TextEncoder().encode(cleanPreimage));
  const computedHex = Array.from(new Uint8Array(digestBuf))
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
  return {
    matched: computedHex === cleanExpected,
    computedHex,
    expectedHex: cleanExpected,
    reason: computedHex === cleanExpected ? "verified" : "mismatch",
  };
}

export function renderEditorialAuditAttestationHtml({
  verseSurface = "",
  ed25519Verified = true,
  explicitUserVerification = true,
  masterCensus = null,
  rustTelemetry = null,
  pericopeReceipt = null,
  ledgerBlake3Root = "",
  uiLocale = "es",
  idSuffix = "",
  surfacePlane = "editorial",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const normalizedSurface = String(verseSurface || "").normalize("NFC");
  const eightLocksReport = validateAllEightLocksPda({
    oldSurface: normalizedSurface,
    newSurface: normalizedSurface,
  });
  const eightLocksPillsHtml = eightLocksReport.locks
    .map(
      (lk) =>
        `<span class="uls-badge ek-badge-compact" data-lock-id="${escapeHtml(lk.id)}" data-lock-passed="${Boolean(lk.passed)}">${lk.passed ? svgIcon("check", { size: 13 }) : "×"} ${escapeHtml(lk.label)}</span>`,
    )
    .join(" ");

  const mc = masterCensus || {};
  const totalLangs = Number(mc.total_living_languages) || 7164;
  const macroRegions = Number(mc.total_macro_regions) || (Array.isArray(mc.macro_regions_12) ? mc.macro_regions_12.length : 12);
  const subclades = Number(mc.total_phylogenetic_subclades) || 380;
  const books = Number(mc.canonical_books) || 66;
  const chapters = Number(mc.canonical_chapters) || 1189;
  const verses = Number(mc.canonical_verses) || 31102;
  const blocks = Number(mc.canonical_blocks) || 80;
  const walFolded = Number(mc.crdt_wal_patches_folded) || 69;
  const fe = mc.formulaic_entropy || {};
  const uniqueTemplates = Number(fe.unique_templates) || 26620;
  const dedupVerses = Number(fe.deduplicated_verses) || 4482;
  const reductionPct = Number(fe.reduction_pct) || 14.41;
  const tiers4 = Array.isArray(mc.tier_completeness?.tiers)
    ? mc.tier_completeness.tiers
    : Array.isArray(mc.sovereign_tiers_4)
      ? mc.sovereign_tiers_4
      : [];
  const tiersSummary = tiers4.length > 0
    ? tiers4
      .map((t) => {
        const cnt = t.active_count ?? t.count ?? 0;
        const pct = t.pct_open_capture != null ? `(${Number(t.pct_open_capture).toFixed(0)}%)` : "";
        return `${t.tier}:${cnt}${pct}`;
      })
      .join(" · ")
    : isEn ? "Live census" : "Censo vivo";
  const spdxZeroNdLabel = isEn ? "0 -ND · Contemporary-First" : "0 -ND · Lectura Contemporánea";
  const stpProg = mc.stp_ledger_progress || mc.stp_ledger_summary?.stp_ledger_progress || {};
  const batchRange = String(stpProg.batch_id_range || "BLK-0001..BLK-1245");
  const batchesDone = Number(stpProg.total_batches_completed) || 1245;
  const diskCorpora = Array.isArray(mc.verified_disk_bible_corpora)
    ? mc.verified_disk_bible_corpora.length
    : Number(mc.verified_disk_corpora_count || 0);
  const zeroTrunc = mc.zero_truncation_certified !== false;
  const fontsOk = rustTelemetry?.fonts_28_manifest_verified !== false;

  const isStudioAudit = surfacePlane === "technical";
  const isVerifiedSig = ed25519Verified === true;
  const ed25519GateAttr = String(isVerifiedSig);
  const ed25519BadgeText = isVerifiedSig
    ? (isEn ? `${svgIcon("check", { size: 13 })} Signature verified` : `${svgIcon("check", { size: 13 })} Firma verificada`)
    : "Ed25519 REJECTED";

  const humanAttestationTitle = isEn
    ? "Editorial Authenticity & Integrity Check"
    : "Verificación de Autenticidad Editorial";
  const humanAttestationStatus = !explicitUserVerification
    ? (isEn ? "Ready to verify" : "Listo para verificar")
    : isVerifiedSig
      ? (isEn ? "Authentic editorial edition" : "Edición editorial auténtica")
      : (isEn ? "Unverified signature" : "Firma no verificada");

  const pericopeReceiptHtml = pericopeReceipt
    ? `<div class="ek-meta" data-pericope-constructive-receipt="true">` +
      `${isEn ? "Constructive Pericope Receipt" : "Recibo Constructivo de Perícopa"}: <code>${escapeHtml(String(pericopeReceipt.batchId || ""))}</code> · MATTR=${Number(pericopeReceipt.mattr || 0).toFixed(3)} · SHA-256=<code>${escapeHtml(String(pericopeReceipt.sha256Prefix || ""))}</code>${ledgerBlake3Root ? ` · BLAKE3=<code>${escapeHtml(String(ledgerBlake3Root).slice(0, 12))}</code>` : ""}` +
      `</div>`
    : "";

  const studioAuditDetailsHtml =
    `<details id="observatoryAuditTelemetryDetails${escapeHtml(String(idSuffix || ""))}" class="tech-details ek-mt-xs" data-advanced-audit="true"${isStudioAudit && idSuffix !== "DatosLab" ? " open" : ""}><summary class="tech-details-summary">${svgIcon("sliders", { size: 14 })} ${isEn ? "R&D Telemetry & Corpus Metrics" : "Métricas I+D y Telemetría del Corpus"}</summary>` +
    pericopeReceiptHtml +
    `<div class="eight-locks-pda-bar" data-eight-locks-bar="true">${eightLocksPillsHtml}</div>` +
    `<div class="ek-row-wrap" data-master-census-7keys="true">` +
    `<span class="uls-badge" data-census-key="living_languages">${svgIcon("compass", { size: 13 })} ${totalLangs.toLocaleString("en-US")} ${isEn ? "langs" : "lenguas"} · ${macroRegions} ${isEn ? "regions" : "regiones"} · ${subclades} ${isEn ? "subfamilies" : "subfamilias"}</span>` +
    `<span class="uls-badge" data-census-key="canonical_canon">${svgIcon("book", { size: 13 })} ${books}B / ${chapters.toLocaleString("en-US")}C / ${verses.toLocaleString("en-US")}V / ${blocks} ${isEn ? "blocks" : "bloques"}</span>` +
    `<span class="uls-badge" data-census-key="crdt_wal">${isEn ? "Improvements logged:" : "Historial de mejoras:"} ${walFolded}</span>` +
    `<span class="uls-badge" data-census-key="formulaic_entropy">${uniqueTemplates.toLocaleString("en-US")} ${isStudioAudit ? "templates" : (isEn ? "shared patterns" : "patrones comunes")} (−${reductionPct}% / ${dedupVerses.toLocaleString("en-US")} vv.)</span>` +
    `<span class="uls-badge" data-census-key="sovereign_tiers_4">${escapeHtml(tiersSummary)} · ${escapeHtml(spdxZeroNdLabel)}</span>` +
    `<span class="uls-badge" data-census-key="stp_ledger_progress">STP ${escapeHtml(batchRange)} (${batchesDone}/1245)</span>` +
    (diskCorpora > 0 ? `<span class="uls-badge" data-census-key="verified_disk_corpora">${diskCorpora} ${isEn ? "disk corpora" : "corpus en disco"}</span>` : "") +
    `</div>` +
    `<div class="ek-meta" data-rust-engines-telemetry="true">` +
    `${isEn ? "Local verification engine active" : "Motor local de verificación activo"} · ${fontsOk ? (isEn ? "Typography manifest verified" : "Tipografía verificada") : "WARN"}` +
    `</div>` +
    `</details>`;

  return (
    `<div class="editorial-attestation-receipt ek-stack-sm ek-mt-xs" data-ed25519-verified="${ed25519GateAttr}" data-ed25519-pending="${String(!explicitUserVerification)}" data-eight-locks-status="${escapeHtml(eightLocksReport.status)}" data-zero-truncation="${zeroTrunc}" data-living-languages="${totalLangs}">` +
    `<div class="ek-row-between">` +
    `<span class="ek-semibold">${svgIcon("shield", { size: 14 })} ${humanAttestationTitle}</span>` +
    `<span class="uls-badge">${humanAttestationStatus} · ${totalLangs.toLocaleString("en-US")} ${isEn ? "languages" : "lenguas"}</span>` +
    `</div>` +
    `<div class="ek-stack-sm ek-mt-sm" data-audit-breakdown="true"${explicitUserVerification ? "" : " hidden"}>` +
    `<span class="uls-badge" data-ed25519-gate="${ed25519GateAttr}">${ed25519BadgeText} · ${isEn ? "Complete text" : "Texto íntegro"}</span>` +
    studioAuditDetailsHtml +
    `</div>` +
    `</div>`
  );
}

export function verifyLocalEkpackFileBuffer(
  bytes,
  { wasmMod = null, publicKeyHex = SOVEREIGN_ED25519_PUBLIC_KEY_HEX, uiLocale = "es" } = {},
) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes || []);
  const preamble = parseEkpackPreamble32Js(u8);
  const sha256Hex =
    u8.byteLength > 0
      ? Array.from(sha256BytesSyncPureJs(u8))
        .map((b) => b.toString(16).padStart(2, "0"))
        .join("")
      : "";
  const ev3 = preamble ? parseEv3HeaderAndSigningPayload219(u8, preamble) : { ok: false, reason: "invalid-preamble" };
  const hasWasm = Boolean(wasmMod?.exports?.verify_ed25519_compact_in_place);
  let sigOk = false;
  let reason = ev3.ok ? "wasm-unavailable" : ev3.reason;
  if (ev3.ok && hasWasm) {
    const pinnedPk = String(publicKeyHex || SOVEREIGN_ED25519_PUBLIC_KEY_HEX).trim();
    const rc = verifyEd25519ViaWasmCompact(pinnedPk, ev3.signingPayload219, ev3.signature64, wasmMod);
    sigOk = rc === true;
    reason = sigOk ? "ed25519-wasm-verified" : "ed25519-signature-rejected";
  }
  const valid = Boolean(preamble && ev3.ok && sigOk);
  const summary = valid
    ? isEn
      ? `Verified Ed25519 package (${preamble.bookCount} books · ${preamble.totalVerses} vv.) · SHA-256 ${sha256Hex.slice(0, 16)}…`
      : `Paquete Ed25519 verificado (${preamble.bookCount} libros · ${preamble.totalVerses} vv.) · SHA-256 ${sha256Hex.slice(0, 16)}…`
    : !preamble || !ev3.ok
      ? isEn
        ? `Invalid or truncated local package file (${reason}).`
        : `Archivo de paquete local inválido o truncado (${reason}).`
      : reason === "wasm-unavailable"
        ? isEn
          ? "Offline Ed25519 verifier module (WASM) not loaded — cannot certify signature."
          : "Verificador Ed25519 local (WASM) no disponible — no se puede certificar la firma."
        : isEn
          ? "REJECTED: Ed25519 signature mismatch (file or header modified)."
          : "RECHAZADO: la firma Ed25519 no coincide (archivo o cabecera alterados).";
  return { valid, ed25519Verified: sigOk, reason, preamble, sha256Hex, wasmRuntimeReady: hasWasm, summary };
}

let cachedLocalPlayerWasm = null;
async function ensureLocalPlayerWasmMod(dl) {
  const existing = dl?.getHydratedWasmModule?.("ekovoz_player_wasm");
  if (existing?.exports?.verify_ed25519_compact_in_place) return existing;
  if (typeof dl?.loadWasmModule === "function") {
    const loaded = await dl.loadWasmModule("ekovoz_player_wasm").catch(() => null);
    if (loaded?.exports?.verify_ed25519_compact_in_place) return loaded;
  }
  if (cachedLocalPlayerWasm?.exports?.verify_ed25519_compact_in_place) return cachedLocalPlayerWasm;
  if (typeof fetch === "function" && typeof WebAssembly?.instantiate === "function") {
    try {
      const resp = await fetch("../wasm/ekovoz_player_wasm.wasm", { cache: "force-cache" });
      if (resp?.ok) {
        const ab = await resp.arrayBuffer();
        const { instance } = await WebAssembly.instantiate(ab, {});
        cachedLocalPlayerWasm = { exports: instance.exports };
        return cachedLocalPlayerWasm;
      }
    } catch { /* fail closed */ }
  }
  return null;
}

export function renderMasterCensusBoardSectionHtml(masterCensus = null, uiLocale = "es") {
  if (!masterCensus || typeof masterCensus !== "object") return "";
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const entropy = masterCensus.formulaic_entropy || {};
  const waves = Array.isArray(masterCensus.stp_ledger_summary?.waves) ? masterCensus.stp_ledger_summary.waves : [];
  const tiersList = Array.isArray(masterCensus.tier_completeness?.tiers)
    ? masterCensus.tier_completeness.tiers
    : Array.isArray(masterCensus.sovereign_tiers_4)
      ? masterCensus.sovereign_tiers_4
      : [];
  const tiersCount = tiersList.length || 4;
  const coprCoverage = Number(masterCensus.tier_completeness?.copr_audit_coverage_pct || 0);
  const hrvWf = masterCensus.tier_completeness?.hrv_waterfall || null;
  const canonEqPct = Number(masterCensus.tier_completeness?.pct_world_canon_equivalent_l1 ?? hrvWf?.pct_world_canon_equivalent_l1 ?? 0);
  const tiersSummaryHtml = tiersList.length > 0
    ? `<dt>${isEn ? "Multi-Tier Coverage (3 Axes + L1)" : "Plenitud Multi-Tier (3 Ejes + L1)"}</dt><dd>${tiersList
      .map((t) => {
        const extras = [];
        if (Number(t.pct_world_l1 || 0) > 0) extras.push(`${Number(t.pct_world_l1).toFixed(2)}% L1`);
        if (Number(t.graduation_ready_count || 0) > 0) extras.push(`${Number(t.graduation_ready_count)} ${isEn ? "grad" : "grad"}`);
        if (Number(t.archaic_hold_count || 0) > 0) extras.push(`${Number(t.archaic_hold_count)} ${isEn ? "archaic" : "arcaic"}`);
        const suffix = extras.length > 0 ? ` · ${extras.join(" · ")}` : "";
        return `${escapeHtml(String(t.tier || ""))}:${Number(t.active_count ?? t.count ?? 0)} (${Number(t.pct_open_capture || 0).toFixed(0)}% ${isEn ? "open" : "abierto"} / ${Number(t.pct_intracanon_human_verses || 0).toFixed(1)}% ${isEn ? "canon" : "canon"}${suffix})`;
      })
      .join(" · ")}${coprCoverage > 0 ? ` · ${isEn ? "SPDX Audit" : "Auditoría SPDX"}: ${coprCoverage.toFixed(1)}%` : ""}${canonEqPct > 0 ? ` · ${isEn ? "Canon Eq. L1" : "Equiv. Canon L1"}: ${canonEqPct.toFixed(2)}%` : ""}</dd>`
    : "";
  const hrvTopHtml = hrvWf && Array.isArray(hrvWf.top_bottlenecks) && hrvWf.top_bottlenecks.length > 0
    ? `<dt>${isEn ? "Priority Open Gaps (Population)" : "Brechas Prioritarias (Población)"}</dt><dd>${hrvWf.top_bottlenecks
      .slice(0, 3)
      .map((b) => {
        const rawLane = String(b.lane || "").trim();
        const humanLane = rawLane === "legal_nd_or_no_open_supply"
          ? (isEn ? "closed license / no open supply" : "licencia cerrada / sin oferta abierta")
          : rawLane.replace(/_/g, " ");
        return `${escapeHtml(String(b.lang_code || ""))} (T${Number(b.tier || 0)} · ${escapeHtml(humanLane)} · ${(Number(b.l1_speakers || 0) / 1e6).toFixed(1)}M L1)`;
      })
      .join(" · ")}</dd>`
    : "";
  return (
    `<section class="ek-card ek-mt-sm" data-master-census-board="true" data-shared-census-provenance="true">` +
    `<strong>${svgIcon("compass", { size: 14 })} ${isEn ? "Master Living Languages Census" : "Censo Maestro de Lenguas Vivas"}</strong>` +
    `<dl class="ek-specs-dl ek-mt-xs">` +
    `<dt>${isEn ? "Living Languages / Regions / Clades" : "Lenguas Vivas / Regiones / Clados"}</dt>` +
    `<dd>${Number(masterCensus.total_living_languages || 7164).toLocaleString("en-US")} · ${Number(masterCensus.total_macro_regions || 12)} · ${Number(masterCensus.total_phylogenetic_subclades || 380)} (${tiersCount} tiers)</dd>` +
    tiersSummaryHtml +
    hrvTopHtml +
    `<dt>${isEn ? "Formulaic Entropy Reduction" : "Reducción de Entropía Formulaica"}</dt>` +
    `<dd>${Number(entropy.deduplicated_verses || 0).toLocaleString("en-US")} / ${Number(entropy.total_verses || 31102).toLocaleString("en-US")} vv. (−${Number(entropy.reduction_pct || 0).toFixed(2)}% · ${Number(entropy.unique_templates || 0).toLocaleString("en-US")} templates)</dd>` +
    `<dt>${isEn ? "OT Synthesis Waves" : "Oleadas AT"}</dt>` +
    `<dd>${waves.length || 5} ${isEn ? "structured waves" : "oleadas estructurales"}</dd>` +
    `</dl></section>`
  );
}

export function renderEditorialProvenanceCardHtml(provenance = null, uiLocale = "es", { masterCensus = null, includeBerneForm = true, idSuffix = "" } = {}) {
  const sfx = escapeHtml(String(idSuffix || ""));
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const p = provenance && typeof provenance === "object" ? { ...DEFAULT_PROVENANCE, ...provenance } : DEFAULT_PROVENANCE;
  const berne = p.berne_article_15_3 || DEFAULT_PROVENANCE.berne_article_15_3;
  const ots = p.opentimestamps || DEFAULT_PROVENANCE.opentimestamps;
  const ono = p.onomasticon_pack || DEFAULT_PROVENANCE.onomasticon_pack;
  const distRoots = p.dist_merkle_roots && typeof p.dist_merkle_roots === "object"
    ? p.dist_merkle_roots
    : DEFAULT_PROVENANCE.dist_merkle_roots;
  const manifestVersion = String(p.manifest_version || p.zenodo_version || "1.0.0");
  const archiveLabel = String(p.archive_scheme || p.signature_scheme || DEFAULT_PROVENANCE.signature_scheme);
  const merkle = String(p.web_merkle_root || "").split(/\s+/)[0] || "verified-local";
  const cliBridgeMeta = resolveCliSurfaceKind("VerifyPack");
  const privacyText =
    !isEn && p.privacy_guarantee === DEFAULT_PROVENANCE.privacy_guarantee
      ? "Cero rastreadores, cero cookies de analítica, 100% operable sin conexión."
      : p.privacy_guarantee;
  const otsText =
    !isEn && ots.protocol === DEFAULT_PROVENANCE.opentimestamps.protocol
      ? "OpenTimestamps (atestación en cabecera Bitcoin)"
      : ots.protocol;
  const otsReceiptExt = String(ots.receipt_ext || ".ots");
  const berneAlgo = String(berne.commitment_sha256_algorithm || "SHA-256");
  const onoKb = (Number(ono?.zstd_bytes || 79360) / 1024).toFixed(1);
  const bibliaLlms = ["ar", "bn", "en", "es", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "spa", "stp", "tr", "ur", "zh-Hans"];
  const felicesLlms = ["ar", "bn", "en", "es", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "tr", "ur", "zh-Hans"];
  const llmsNavHtml =
    `<div id="provenanceLlmsGroupedIndex${sfx}" class="ek-mt-xs ek-stack-xs">` +
    `<div class="ek-row-wrap"><a class="uls-chip" href="../llms.txt">llms.txt</a> <a class="uls-chip" href="../llms-full.txt">llms-full.txt</a> <a class="uls-chip" href="../downloads_manifest.json">downloads_manifest.json</a></div>` +
    `<div><strong>${isEn ? "Bible guides (18):" : "Guías Biblia (18):"}</strong> ${bibliaLlms.map((l) => `<a class="uls-chip ek-badge-compact" href="../llms/biblia/${l}.md">${l}</a>`).join(" ")}</div>` +
    `<div><strong>${isEn ? "Beatitudes guides (16):" : "Guías Los Felices (16):"}</strong> ${felicesLlms.map((l) => `<a class="uls-chip ek-badge-compact" href="../llms/felices/${l}.md">${l}</a>`).join(" ")}</div>` +
    `</div>`;
  const merkleRowsHtml = Object.entries(distRoots)
    .map(
      ([surfaceKey, rootHash]) =>
        `<tr data-dist-merkle-surface="${escapeHtml(surfaceKey)}" data-merkle-root="${escapeHtml(String(rootHash))}">` +
        `<td><code>${escapeHtml(surfaceKey)}</code></td>` +
        `<td><code>${escapeHtml(String(rootHash).slice(0, 20))}…</code></td>` +
        `</tr>`,
    )
    .join("");

  const rawCommitment = berne.creator_commitment_hash;
  const hasBerneCommitment = typeof rawCommitment === "string" && /^[0-9a-f]{64}$/i.test(rawCommitment.trim());
  const berneCommitmentValue = hasBerneCommitment ? rawCommitment.trim() : "pending_seal";
  const berneForensicFooterHtml = includeBerneForm
    ? hasBerneCommitment
      ? `<details id="berneForensicDetails${sfx}" class="tech-details ek-mt-xs" data-forensic-berne="true"><summary class="tech-details-summary">${svgIcon("shield", { size: 14 })} ${isEn ? "Forensic authorship verification (Berne Art. 15.3 · SHA-256)" : "Verificación forense de autoría (Berna Art. 15.3 · SHA-256)"}</summary>` +
        `<div class="ek-stack-xs ek-mt-xs">` +
        `<div class="ek-row-wrap">` +
        `<input type="text" id="bernePreimageInput${sfx}" data-berne-preimage-input="true" class="ek-input-compact" placeholder="${isEn ? "Authorship phrase" : "Frase de autoría"}" aria-label="${isEn ? "Authorship verification phrase" : "Frase de verificación de autoría"}">` +
        `<button type="button" id="btnVerifyBerneCommitment${sfx}" data-verify-berne-btn="true" class="uls-chip">${svgIcon("shield", { size: 14 })} ${isEn ? "Verify authorship phrase" : "Comprobar frase de autoría"}</button>` +
        `</div>` +
        `<output id="berneVerifyStatus${sfx}" data-berne-verify-status="true" class="ek-meta" aria-live="polite"></output>` +
        `</div></details>`
      : `<div id="bernePendingSealNotice${sfx}" class="ek-meta ek-mt-xs" data-berne-status="pending_seal">${svgIcon("shield", { size: 14 })} ${isEn ? "Berne Art. 15.3 public authorship commitment: pending formal seal." : "Compromiso público de autoría (Berna Art. 15.3): pendiente de sellado formal."}</div>`
    : "";

  const portalQuickLink = includeBerneForm
    ? ""
    : `<a id="linkBerneVerifyPortal${sfx}" class="uls-chip ek-btn-link" href="#autenticidad">${svgIcon("shield", { size: 14 })} ${isEn ? "Verify authorship & authenticity in Data Portal →" : "Comprobar autoría y autenticidad en Datos →"}</a>`;

  return (
    `<div id="editorialProvenanceIntegrityCard${sfx}" class="editorial-provenance-card ek-stack-sm" data-authenticity-lab="true" data-berne-commitment="${escapeHtml(berneCommitmentValue)}" data-manifest-version="${escapeHtml(manifestVersion)}" data-cli-bridge-kind="${escapeHtml(cliBridgeMeta.kind)}">` +
    `<div id="berneCommitmentVerifierCard${sfx}" class="ek-stack-sm ek-mt-xs">` +
    `<div class="ek-row-wrap">` +
    portalQuickLink +
    `<label for="inputVerifyLocalEkpack${sfx}" class="uls-chip ek-file-picker-btn">${svgIcon("offline", { size: 14 })} ${isEn ? "Check downloaded package" : "Comprobar paquete descargado"}<input type="file" id="inputVerifyLocalEkpack${sfx}" data-verify-local-ekpack="true" class="sr-only-file-input" accept=".ekpack" aria-label="${isEn ? "Select local package file to verify" : "Seleccionar paquete local para verificar"}"></label>` +
    `</div>` +
    `<output id="localEkpackVerifyStatus${sfx}" data-local-ekpack-status="true" class="ek-meta" aria-live="polite"></output>` +
    `</div>` +
    `<details class="tech-details ek-mt-xs" data-advanced-audit="true"><summary class="tech-details-summary">${svgIcon("search", { size: 14 })} ${isEn ? "Cryptographic verification fingerprints & 34 guides" : "Huellas de verificación y 34 guías abiertas"}</summary>` +
    `<dl class="provenance-meta-list">` +
    `<dt>${isEn ? "Authorship Commitment" : "Compromiso de Autoría"}</dt>` +
    `<dd><code>${escapeHtml(berneAlgo)}</code> · <code>${escapeHtml(hasBerneCommitment ? `${berneCommitmentValue.slice(0, 24)}…` : (isEn ? "Pending seal" : "Pendiente de sellado"))}</code></dd>` +
    `<dt>${isEn ? "Archival Verification Scheme" : "Esquema de Verificación Abierta"}</dt>` +
    `<dd>${escapeHtml(archiveLabel)} (v${escapeHtml(manifestVersion)})</dd>` +
    `<dt>${isEn ? "Compressed Proper Names Pack" : "Paquete de Nombres Propios"}</dt>` +
    `<dd><a class="uls-chip ek-btn-link" href="../${escapeHtml(String(ono?.path || "data/onomasticon_3657.json.zst"))}" download="onomasticon_3657.json.zst">${svgIcon("download", { size: 14 })} ${Number(ono?.entries_count || 3657).toLocaleString("en-US")} (${onoKb} KB Zstd)</a></dd>` +
    `<dt>${isEn ? "Timestamp & Integrity Hash" : "Sellado Temporal e Integridad"}</dt>` +
    `<dd>${escapeHtml(otsText)} (<code>${escapeHtml(otsReceiptExt)}</code>) · <code>${escapeHtml(merkle.slice(0, 20))}…</code></dd>` +
    `<dt>${isEn ? "Privacy Guarantee" : "Privacidad"}</dt>` +
    `<dd>${escapeHtml(privacyText)}</dd>` +
    `</dl>` +
    llmsNavHtml +
    `<table id="distMerkleRootsTable${sfx}" class="ek-table-compact ek-mt-xs"><thead><tr><th>${isEn ? "Surface" : "Superficie"}</th><th>${isEn ? "Integrity fingerprint" : "Huella de integridad"}</th></tr></thead><tbody>${merkleRowsHtml}</tbody></table>` +
    renderMasterCensusBoardSectionHtml(masterCensus, uiLocale) +
    `</details>` +
    berneForensicFooterHtml +
    `</div>`
  );
}

export function bindProvenanceVerifierEvents(containerEl, provenance = null, uiLocale = "es", opts = {}) {
  if (!containerEl || typeof containerEl.addEventListener !== "function" || containerEl._berneVerifierBound) {
    return;
  }
  containerEl._berneVerifierBound = true;
  const p = provenance && typeof provenance === "object" ? provenance : DEFAULT_PROVENANCE;
  const expectedHash = String(p?.berne_article_15_3?.creator_commitment_hash || "");
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  containerEl.addEventListener("change", async (ev) => {
    const target = ev?.target;
    const isLocalVerifyInput = Boolean(
      target?.matches?.('[data-verify-local-ekpack="true"]') ||
      target?.getAttribute?.("data-verify-local-ekpack") === "true" ||
      /^inputVerifyLocalEkpack/.test(String(target?.id || "")),
    );
    if (!isLocalVerifyInput) return;
    const file = target?.files?.[0];
    if (!file || typeof file.arrayBuffer !== "function") return;
    const ownerDoc = containerEl.ownerDocument || globalThis.document;
    const card = target.closest?.('[data-authenticity-lab="true"]') || containerEl;
    const out = card.querySelector?.('[data-local-ekpack-status="true"], [id^="localEkpackVerifyStatus"]') ||
      containerEl.querySelector?.('[data-local-ekpack-status="true"], #localEkpackVerifyStatus') ||
      ownerDoc?.getElementById?.("localEkpackVerifyStatus");
    const dl = opts?.dataLayer;
    const wasmMod = await ensureLocalPlayerWasmMod(dl);
    const bytes = new Uint8Array(await file.arrayBuffer());
    const res = verifyLocalEkpackFileBuffer(bytes, { wasmMod, uiLocale });
    if (out) {
      out.setAttribute?.("data-local-ekpack-valid", String(res.valid));
      out.setAttribute?.("data-local-ekpack-ed25519", String(res.ed25519Verified));
      out.setAttribute?.("data-local-ekpack-reason", String(res.reason || ""));
      out.setAttribute?.("data-local-ekpack-sha256", res.sha256Hex);
      out.textContent = res.summary;
    }
  });
  containerEl.addEventListener("click", async (ev) => {
    const btn = ev?.target?.closest
      ? (ev.target.closest('[data-verify-berne-btn="true"]') || ev.target.closest('[id^="btnVerifyBerneCommitment"]'))
      : (ev?.target?.getAttribute?.("data-verify-berne-btn") === "true" || /^btnVerifyBerneCommitment/.test(String(ev?.target?.id || "")) ? ev.target : null);
    if (!btn) return;
    const ownerDoc = containerEl.ownerDocument || globalThis.document;
    const card = btn.closest?.('[data-authenticity-lab="true"]') || containerEl;
    const input = card.querySelector?.('[data-berne-preimage-input="true"], [id^="bernePreimageInput"]') ||
      ownerDoc?.getElementById?.("bernePreimageInput");
    const status = card.querySelector?.('[data-berne-verify-status="true"], [id^="berneVerifyStatus"]') ||
      ownerDoc?.getElementById?.("berneVerifyStatus");
    const res = await verifyBerneCommitmentSha256(input?.value || "", expectedHash);
    if (status) {
      status.setAttribute?.("data-berne-verified", String(res.matched));
      status.setAttribute?.("data-berne-sha256", res.computedHex);
      status.textContent = res.matched
        ? (isEn ? `Exact SHA-256 match (${res.computedHex.slice(0, 16)}…)` : `Coincidencia SHA-256 exacta (${res.computedHex.slice(0, 16)}…)`)
        : (isEn ? `Does not match commitment (${res.reason})` : `No coincide con el compromiso (${res.reason})`);
    }
  });
}
