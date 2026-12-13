import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { classifyOoniBucket, OONI_SNAPSHOT_PATH, R3_TO_R5_TERRITORIES } from "../../scripts/probe_ooni_77.mjs";
import { MAPA_JSON_PATH, MAPA_MD_PATH, buildIso2ToRegimeMap } from "../../scripts/sync_mapa_77.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..", "..");

test("S_C77_01_classifyOoniBucket_determinism", () => {
  assert.equal(classifyOoniBucket({ ok_count: 0, anomaly_count: 0, confirmed_count: 0, failure_count: 0 }), "no_sample");
  assert.equal(classifyOoniBucket({ ok_count: 100, anomaly_count: 3, confirmed_count: 0, failure_count: 1 }), "ok");
  assert.equal(classifyOoniBucket({ ok_count: 20, anomaly_count: 15, confirmed_count: 0, failure_count: 5 }), "partial_isp");
  assert.equal(classifyOoniBucket({ ok_count: 2, anomaly_count: 25, confirmed_count: 10, failure_count: 0 }), "blocked");
  assert.equal(classifyOoniBucket({ ok_count: 5, anomaly_count: 50, confirmed_count: 0, failure_count: 2 }), "blocked");
});

test("S_C77_02_mapa_v2_bijection_zero_vanity_ui_and_63_olt_audit", () => {
  const mapa = JSON.parse(fs.readFileSync(MAPA_JSON_PATH, "utf8"));
  assert.equal(mapa.schema_version, "2.0.0");
  assert.equal(mapa.policy_zero_push_zero_vanity, true);
  assert.equal("outreach_status_counts" in mapa.summary, false);

  const reg = mapa.summary.empirical_regimes;
  assert.equal(reg.R1_abierto_movil.count, 19);
  assert.equal(reg.R2_abierto_rural.count, 16);
  assert.equal(reg.R3_restringido_activo.count, 32);
  assert.equal(reg.R4_demanda_domestica.count, 1);
  assert.equal(reg.R5_aislamiento_conflicto.count, 9);

  const regimeMap = buildIso2ToRegimeMap();
  assert.equal(mapa.territories.length, 77);
  assert.equal(regimeMap.size, 77);

  const byIso = new Map(mapa.territories.map((t) => [t.iso2, t]));
  assert.equal(byIso.size, 77);
  assert.equal(byIso.get("PK").ui_coverage_tier, "native_full");
  assert.equal(byIso.get("BD").ui_coverage_tier, "native_full");
  assert.equal(byIso.get("BJ").ui_locale_resolved, "fr");
  for (const bridgeIso of ["AF", "SO", "ER", "EG", "UZ", "RW"]) {
    assert.equal(byIso.get(bridgeIso).ui_coverage_tier, "bridge_official", `${bridgeIso} must be bridge_official`);
  }
  for (const t of mapa.territories) {
    assert.equal("field_tracking" in t, false, `${t.iso2} must not retain vanity field_tracking`);
    assert.ok(["not_applicable_open", "ok", "partial_isp", "blocked", "no_sample"].includes(t.ooni_github_io_status));
  }

  const audit = mapa.summary.readiness_summary.missing_heart_langs_audit;
  assert.equal(audit.total_unique, 62);
  assert.ok(audit.nd_legal_barrier_top10_count >= 8);
  assert.ok(mapa.summary.readiness_summary.diglossic_ready_count >= 41);
  assert.equal(mapa.summary.readiness_summary.direct_pdfs_24_count, 24);
  assert.equal(mapa.summary.readiness_summary.indexing_health.total_portals, 262);

  const md = fs.readFileSync(MAPA_MD_PATH, "utf8");
  assert.doesNotMatch(md, /sembrado_verificado|outreach_status/);
  assert.match(md, /schema 2\.0\.0/);
});

test("S_C77_04_ooni_snapshot_covers_all_42_r3_r5_territories", () => {
  const snap = JSON.parse(fs.readFileSync(OONI_SNAPSHOT_PATH, "utf8"));
  assert.equal(snap.domain, "github.io");
  assert.equal(snap.self_domain, "ekovoz.github.io");
  assert.equal(snap.territories_checked, 42);
  for (const cc of Object.keys(R3_TO_R5_TERRITORIES)) {
    assert.ok(snap.territories[cc], `OONI snapshot missing ${cc}`);
    assert.ok(["ok", "partial_isp", "blocked", "no_sample"].includes(snap.territories[cc].status));
    assert.ok(["direct_verified", "proxy_only", "no_sample_uncertain"].includes(snap.territories[cc].evidence_grade));
  }
  assert.ok(fs.existsSync(path.join(ROOT, "scripts", "probe_ooni_77.mjs")));
});

test("S_C77C_08_10_multi_channel_ooni_zips_freshness_and_top20_bridge_table", () => {
  const snap = JSON.parse(fs.readFileSync(OONI_SNAPSHOT_PATH, "utf8"));
  assert.ok(snap.channel_redundancy_counts, "OONI snapshot must record channel_redundancy_counts");
  for (const cc of Object.keys(R3_TO_R5_TERRITORIES)) {
    const row = snap.territories[cc];
    assert.ok(row.channels && "archive_org" in row.channels, `${cc} missing 3-channel breakdown`);
    assert.ok("scriptureearth_org" in row.channels, `${cc} missing 4th OONI channel scriptureearth_org`);
    assert.ok(
      ["both_reachable", "github_only", "archive_only", "both_blocked", "no_sample"].includes(row.channel_redundancy),
      `${cc} invalid channel_redundancy`
    );
  }

  const mapa = JSON.parse(fs.readFileSync(MAPA_JSON_PATH, "utf8"));
  const rs = mapa.summary.readiness_summary;
  assert.equal(rs.regional_zips_count, 7, "regional_zips_count must equal 7");
  assert.ok(rs.telemetry_freshness && rs.telemetry_freshness.window_days === 14);
  assert.ok(rs.next_wave_gate && rs.next_wave_gate.window_days === 28 && rs.next_wave_gate.freeze_speculative_features === true);
  assert.equal(rs.missing_heart_langs_audit.heart_langs_51_classification.total_classified, 51);
  assert.equal(rs.missing_heart_langs_audit.heart_langs_51_classification.with_active_bridge_count, 51);
  assert.ok(rs.scriptureearth_bridge_summary && rs.scriptureearth_bridge_summary.total_se_isos >= 3900);
  assert.equal(rs.scriptureearth_bridge_summary.scott_reciprocal_offer_lote1_count, 22);
  assert.ok(Array.isArray(rs.scriptureearth_bridge_summary.true_absolute_deserts));
  assert.equal(rs.scriptureearth_bridge_summary.true_absolute_deserts.includes("pus"), false);
  assert.equal(rs.scriptureearth_bridge_summary.true_absolute_deserts.includes("ful"), false);

  const zips = JSON.parse(fs.readFileSync(path.join(ROOT, "obras/biblia/campo/regional_zips_manifest.json"), "utf8"));
  assert.equal(zips.packs.length, 7);
  for (const z of zips.packs) {
    assert.ok(z.bytes <= 2621440, `${z.filename} exceeds 2.5 MiB (${z.bytes} B)`);
  }

  const md = fs.readFileSync(MAPA_MD_PATH, "utf8");
  assert.match(md, /Top-20 `Tier 1` Sin Suministro/);
  assert.match(md, /Ekovoz ↔ ScriptureEarth/);
});
