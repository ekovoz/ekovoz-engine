import assert from "node:assert/strict";
import test from "node:test";
import {
  REGIONAL_PACK_MOUNT_BASES,
  computeRegionalPackMount,
  normalizePackMountBase,
  resolveCandidatePackUrls,
  resolvePackRoute,
} from "../../web/mostrador/pack_route_resolver.js";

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
