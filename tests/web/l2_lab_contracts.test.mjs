import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

test("L2_LAB_01: authenticity_lab delegates local ekpack and Berne controls across suffixes and hides empty preimage when pending_seal", async () => {
  const { renderEditorialProvenanceCardHtml, bindProvenanceVerifierEvents } = await import(
    "../../web/datos/authenticity_lab.js"
  );
  const prov = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/editorial_provenance.json"), "utf8"));
  assert.match(String(prov.web_merkle_root || ""), /^[0-9a-f]{64}$/);
  assert.equal(prov.berne_article_15_3?.creator_commitment_hash, null);
  assert.equal(prov.berne_article_15_3?.status, "pending_seal");

  const cardHero = renderEditorialProvenanceCardHtml(prov, "es", { idSuffix: "Hero" });
  const cardPanel = renderEditorialProvenanceCardHtml(prov, "es", { idSuffix: "Panel" });
  assert.match(cardHero, /id="inputVerifyLocalEkpackHero"[^>]*data-verify-local-ekpack="true"/);
  assert.match(cardPanel, /id="inputVerifyLocalEkpackPanel"[^>]*data-verify-local-ekpack="true"/);
  assert.doesNotMatch(cardHero, /id="bernePreimageInputHero"/);

  const sealedProv = { ...prov, berne_article_15_3: { ...(prov.berne_article_15_3 || {}), status: "sealed", creator_commitment_hash: "a".repeat(64) } };
  const sealedCard = renderEditorialProvenanceCardHtml(sealedProv, "es", { idSuffix: "Sealed" });
  assert.match(sealedCard, /id="berneForensicDetailsSealed"[\s\S]*id="bernePreimageInputSealed"[\s\S]*id="btnVerifyBerneCommitmentSealed"/);

  for (const sfx of ["Hero", "Panel"]) {
    const inp = { id: `inputVerifyLocalEkpack${sfx}`, attrs: { "data-verify-local-ekpack": "true" }, files: [] };
    const status = {
      id: `localEkpackVerifyStatus${sfx}`,
      attrs: { "data-local-ekpack-status": "true" },
      textContent: "",
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
    };
    const listeners = {};
    const container = {
      addEventListener(ev, fn) { listeners[ev] = fn; },
      querySelector(sel) { return sel.includes("data-local-ekpack-status") ? status : null; },
      ownerDocument: {
        getElementById(id) {
          if (id === inp.id) return inp;
          if (id === status.id) return status;
          return null;
        },
      },
    };
    bindProvenanceVerifierEvents(container, prov, "es");
    inp.files = [{
      name: "test.ekpack",
      async arrayBuffer() { return new Uint8Array([1, 2, 3, 4]).buffer; },
    }];
    await listeners.change({
      target: {
        id: inp.id,
        matches: (s) => s === '[data-verify-local-ekpack="true"]',
        getAttribute: (k) => inp.attrs[k] || null,
        closest: () => null,
        files: inp.files,
      },
    });
    assert.match(status.attrs["data-local-ekpack-sha256"] || "", /^[0-9a-f]{64}$/i);
    assert.ok(status.textContent.length > 0);
  }
});

test("L2_LAB_02: web/datos modules have 0 ESM imports pointing back to L1 ../mostrador/", () => {
  const datosDir = path.join(WEB_DIR, "datos");
  const jsFiles = fs.readdirSync(datosDir).filter((f) => f.endsWith(".js"));
  for (const file of jsFiles) {
    const src = fs.readFileSync(path.join(datosDir, file), "utf8");
    const importMatches = [...src.matchAll(/^\s*(?:import|export)\s[\s\S]*?\bfrom\s*["']([^"']+)["']/gm)];
    for (const m of importMatches) {
      assert.equal(
        m[1].includes("mostrador/"),
        false,
        `web/datos/${file} must not import L1 module '${m[1]}' (use web/shared/* instead)`,
      );
    }
  }
});

test("L2_LAB_03: /datos/index.html exposes #estudio tab and hydrateEstudioLabSlot renders migrated L2 study panels", async () => {
  const datosHtml = fs.readFileSync(path.join(WEB_DIR, "datos/index.html"), "utf8");
  assert.match(datosHtml, /id="datosEstudioDetails"/);
  assert.match(datosHtml, /id="datosEstudioLabSlot"/);

  const { hydrateEstudioLabSlot, summarizeAnnotationIndexTotals, renderStudyBicanonicalAndDiachronicPanelHtml } = await import(
    "../../web/datos/validator_and_census_lab.js"
  );
  const rosInputListeners = {};
  const rosRowsEl = { innerHTML: "" };
  const rosInputEl = {
    value: "",
    addEventListener(ev, fn) { rosInputListeners[ev] = fn; },
  };
  const slotEl = {
    innerHTML: "",
    querySelector(sel) {
      if (sel === "#rosettaSearchInput") return rosInputEl;
      if (sel === "#rosettaExplorerResultsRows") return rosRowsEl;
      return null;
    },
  };
  const rosFixture = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "shards/philology_rosetta_index.json"), "utf8"));
  const res = await hydrateEstudioLabSlot({
    slotEl,
    lang: "es",
    book: "PSA",
    uiLocale: "es",
    fetchFn: async (url) => ({
      ok: true,
      json: async () => (String(url).includes("rosetta") ? rosFixture : {}),
    }),
  });
  assert.equal(res.loaded, true);
  assert.match(slotEl.innerHTML, /id="studyOnomasticonExplorerHost"[^>]*><div class="ek-card/);
  assert.match(slotEl.innerHTML, /id="studyUbsComparatorHost"[^>]*><div class="ek-card/);
  assert.match(slotEl.innerHTML, /id="bibleAnalyticalThermometerPanel"/);
  assert.match(slotEl.innerHTML, /id="diachronicRegisterAuditPanel"/);
  assert.match(slotEl.innerHTML, /id="rosettaSearchInput"/);
  assert.match(slotEl.innerHTML, /id="rosettaExplorerResultsRows"/);
  assert.equal(typeof rosInputListeners.input, "function", "#rosettaSearchInput must bind live input listener in L2");
  rosInputListeners.input({ target: { value: "H0430" } });
  assert.match(rosRowsEl.innerHTML, /H0430/);

  const ann = summarizeAnnotationIndexTotals(null, "es");
  assert.match(ann.html, /id="studyAnnotationTotalsBox"/);
  const bic = renderStudyBicanonicalAndDiachronicPanelHtml({ book: "PSA", chapter: 23, verse: 1, uiLocale: "es" });
  assert.match(bic, /id="studyBicanonicalDiachronicPanel"/);
});
