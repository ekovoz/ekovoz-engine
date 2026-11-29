// ============================================================================
// tests/web/dev_server_virtual_mount.test.mjs — SLICE-EKO-HIG11-02 (D2)
// Verifica montaje virtual Same-Origin (/ -> web/, /packs/, /dist/) y anti-traversal
// ============================================================================

import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createEkovozDevServer, resolveVirtualMountPath } from "../../scripts/dev_server.mjs";

const EKOVOZ_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE_EKO_HIG11_02: virtual mount serves web/, /packs/, /dist/ with strict MIME and 403 anti-traversal", async () => {
  const dev = createEkovozDevServer({ projectRoot: EKOVOZ_ROOT, port: 0 });
  const port = await dev.listen();
  const baseUrl = `http://127.0.0.1:${port}`;
  try {
    const homeRes = await fetch(`${baseUrl}/`);
    assert.equal(homeRes.status, 200);
    assert.match(homeRes.headers.get("content-type") || "", /^text\/html/);
    const homeHtml = await homeRes.text();
    assert.match(homeHtml, /<html/i);

    const wasmPath = path.join(EKOVOZ_ROOT, "web", "wasm");
    const firstWasm = fs.existsSync(wasmPath)
      ? fs.readdirSync(wasmPath).find((f) => f.endsWith(".wasm"))
      : null;
    if (firstWasm) {
      const wasmRes = await fetch(`${baseUrl}/wasm/${firstWasm}`, { method: "HEAD" });
      assert.equal(wasmRes.status, 200);
      assert.equal(wasmRes.headers.get("content-type"), "application/wasm");
    }

    const pdfCheck = path.join(EKOVOZ_ROOT, "dist", "es", "v1", "mostrador", "felices-es-v1-sheets.pdf");
    if (fs.existsSync(pdfCheck)) {
      const pdfRes = await fetch(`${baseUrl}/dist/es/v1/mostrador/felices-es-v1-sheets.pdf`, { method: "HEAD" });
      assert.equal(pdfRes.status, 200);
      assert.equal(pdfRes.headers.get("content-type"), "application/pdf");
    }

    const packsDir = path.join(EKOVOZ_ROOT, "packs");
    const firstPack = fs.existsSync(packsDir)
      ? fs.readdirSync(packsDir).find((f) => f.endsWith(".ekpack"))
      : null;
    if (firstPack) {
      const packRes = await fetch(`${baseUrl}/packs/${firstPack}`, { method: "HEAD" });
      assert.equal(packRes.status, 200);
      assert.equal(packRes.headers.get("content-type"), "application/octet-stream");
    }

    assert.equal(resolveVirtualMountPath(EKOVOZ_ROOT, "/../Cargo.toml").status, 403);
    assert.equal(resolveVirtualMountPath(EKOVOZ_ROOT, "/packs/../../Cargo.toml").status, 403);

    const missRes = await fetch(`${baseUrl}/no-existe-esta-ruta-999.txt`);
    assert.equal(missRes.status, 404);
  } finally {
    await dev.close();
  }
});

