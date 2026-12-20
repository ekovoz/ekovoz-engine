import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import {
  encodeEkflBinaryPayload,
  projectFelicesPlatesFromMat5,
} from "../../web/mostrador/felices_runtime.js";
import { parseInitialRouteAndLocale } from "../../web/mostrador/boot.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

const SNIPER_DEEPLINKS = [
  ["salmo-23", "PSA", 23],
  ["salmo-91", "PSA", 91],
  ["mateo-5", "MAT", 5],
  ["mateo-6", "MAT", 6],
  ["juan-3", "JHN", 3],
  ["1-corintios-13", "1CO", 13],
  ["romanos-8", "ROM", 8],
  ["proverbios-31", "PRO", 31],
  ["salmo-121", "PSA", 121],
  ["isaias-41", "ISA", 41],
  ["filipenses-4", "PHP", 4],
  ["salmo-1", "PSA", 1],
];

test("SLICE-B06: stealth_zero sets EKFL bit 0x10 and leaves zero brand/URL markers", () => {
  const esStealth = projectFelicesPlatesFromMat5({ lang: "es", colophonMode: "stealth_zero" });
  assert.equal(esStealth.colophonMode, "stealth_zero");
  assert.equal(esStealth.colophonText, "");
  assert.equal(esStealth.plates[27], "");

  const arStealth = projectFelicesPlatesFromMat5({
    lang: "ar",
    colophonMode: "stealth_zero",
    matName: "متى",
  });
  assert.equal(arStealth.coverSubtitle, "");
  assert.equal(arStealth.colophonText, "");
  assert.equal(arStealth.plates[27], "");

  const ekflStealth = encodeEkflBinaryPayload({
    lang: "es",
    colophonMode: "stealth_zero",
    coverSubtitle: "ekovoz.github.io",
    colophonText: "https://archive.org/details/ekovoz",
    plates: [{ plateId: "0001", text: "", reference: "", jpegBytes: new Uint8Array(0) }],
  });
  assert.equal(ekflStealth[5] & 0x10, 0x10, "EKFL head[5] bit 0x10 must indicate StealthZero");
  const asAscii = Buffer.from(ekflStealth).toString("utf8").toLowerCase();
  assert.ok(!asAscii.includes("ekovoz"), "stealth_zero EKFL must not contain 'ekovoz'");
  assert.ok(!asAscii.includes("github.io"), "stealth_zero EKFL must not contain 'github.io'");
  assert.ok(!asAscii.includes("archive.org"), "stealth_zero EKFL must not contain 'archive.org'");

  const ekflPublic = encodeEkflBinaryPayload({
    lang: "es",
    colophonMode: "public_share",
    plates: [{ plateId: "0001", text: "", reference: "", jpegBytes: new Uint8Array(0) }],
  });
  assert.equal(ekflPublic[5] & 0x10, 0x00, "public_share must keep bit 0x10 clear");
});

test("SLICE-B06: index.html exposes #printStealthZeroToggle + footer imprimir/es/ link without storage persistence", () => {
  const html = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.ok(html.includes('id="printStealthZeroToggle"'), "missing stealth toggle checkbox");
  assert.ok(html.includes('id="printStealthZeroStatus"'), "missing live confirmation status span");
  assert.ok(html.includes('href="imprimir/es/"'), "missing depth-1 footer link to imprimir/es/");

  const bootSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/boot.js"), "utf8");
  const stealthBlockIdx = bootSrc.indexOf("printStealthZeroToggle");
  assert.ok(stealthBlockIdx > 0, "boot.js must bind printStealthZeroToggle");
  const stealthSlice = bootSrc.slice(stealthBlockIdx, stealthBlockIdx + 900);
  assert.ok(!stealthSlice.includes("localStorage"), "stealth toggle must not persist in localStorage");
  assert.ok(!stealthSlice.includes("document.cookie"), "stealth toggle must not write cookies");
});

test("SLICE-B06: parseInitialRouteAndLocale resolves all 12 Sniper Set ?lang=es&book=&ch=&action=print deep-links", () => {
  for (const [slug, book, ch] of SNIPER_DEEPLINKS) {
    const parsed = parseInitialRouteAndLocale({
      search: `?lang=es&book=${book}&ch=${ch}&action=print`,
      pathname: "/",
    });
    assert.equal(parsed.lang, "es", `${slug} lang`);
    assert.equal(parsed.ref, `${book}.${ch}.1`, `${slug} ref`);
    assert.equal(parsed.intent, "print", `${slug} intent`);
    assert.equal(parsed.sheet, "print", `${slug} sheet`);
  }
});
