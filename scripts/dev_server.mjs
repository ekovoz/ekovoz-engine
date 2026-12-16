// ============================================================================
// scripts/dev_server.mjs — Servidor de Desarrollo Same-Origin con Montaje Virtual
// Sirve `web/` en `/`, y monta `/packs/`, `/dist/` y `/obras/` desde la raíz del
// repositorio sin duplicar bytes dentro de `web/` (`web/ < 30 MB`, GOLD-629).
// ============================================================================

import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const MIME_BY_EXT = Object.freeze({
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".mjs": "application/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".webmanifest": "application/manifest+json; charset=utf-8",
  ".wasm": "application/wasm",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".ico": "image/x-icon",
  ".pdf": "application/pdf",
  ".ttf": "font/ttf",
  ".woff2": "font/woff2",
  ".txt": "text/plain; charset=utf-8",
  ".toml": "text/plain; charset=utf-8",
  ".tsv": "text/tab-separated-values; charset=utf-8",
  ".xml": "application/xml; charset=utf-8",
  ".zst": "application/zstd",
  ".ekpack": "application/octet-stream",
});

/** Resuelve una ruta URL a un archivo seguro dentro del montaje virtual o raíz `web/`. */
export function resolveVirtualMountPath(projectRoot, rawUrlPath = "/") {
  const cleanUrl = String(rawUrlPath || "/").split("?")[0].split("#")[0];
  let decoded = "/";
  try {
    decoded = decodeURIComponent(cleanUrl);
  } catch {
    return { status: 400, filePath: null };
  }
  if (decoded.includes("\0")) return { status: 403, filePath: null };

  const rel = decoded.replace(/^\/+/, "");
  if (rel.split(/[\\/]+/).some((seg) => seg === "..")) {
    return { status: 403, filePath: null };
  }

  const rootResolved = path.resolve(projectRoot);
  const webRoot = path.join(rootResolved, "web");
  const candidates = [];

  if (!rel) {
    candidates.push(path.join(webRoot, "index.html"));
  } else if (/^(packs|dist|obras)\//i.test(rel)) {
    const webPrefixed = path.join(webRoot, rel);
    const rootMounted = path.join(rootResolved, rel);
    candidates.push(webPrefixed, rootMounted);
  } else {
    candidates.push(path.join(webRoot, rel));
    if (rel.startsWith("web/")) {
      candidates.push(path.join(webRoot, rel.slice(4)));
    }
  }

  for (const cand of candidates) {
    const resolved = path.resolve(cand);
    const insideWeb = resolved === webRoot || resolved.startsWith(webRoot + path.sep);
    const insideRoot = resolved === rootResolved || resolved.startsWith(rootResolved + path.sep);
    if (!insideWeb && !insideRoot) return { status: 403, filePath: null };
    try {
      const stat = fs.statSync(resolved);
      if (stat.isFile()) return { status: 200, filePath: resolved };
      if (stat.isDirectory()) {
        const idx = path.join(resolved, "index.html");
        if (fs.existsSync(idx) && fs.statSync(idx).isFile()) {
          return { status: 200, filePath: idx };
        }
      }
    } catch {
      // Continuar con el siguiente candidato del montaje
    }
  }
  return { status: 404, filePath: null };
}

/** Crea el servidor HTTP de desarrollo Same-Origin sin dependencias externas. */
export function createEkovozDevServer({ projectRoot, port = 8080 } = {}) {
  const rootDir = path.resolve(projectRoot || path.resolve(path.dirname(fileURLToPath(import.meta.url)), ".."));
  const server = http.createServer((req, res) => {
    const { status, filePath } = resolveVirtualMountPath(rootDir, req.url || "/");
    if (status !== 200 || !filePath) {
      res.writeHead(status, { "Content-Type": "text/plain; charset=utf-8", "Cache-Control": "no-store" });
      res.end(status === 403 ? "Forbidden" : status === 400 ? "Bad Request" : "Not Found");
      return;
    }
    const ext = path.extname(filePath).toLowerCase();
    const mime = MIME_BY_EXT[ext] || "application/octet-stream";
    const stat = fs.statSync(filePath);
    const total = stat.size;
    const baseHeaders = {
      "Content-Type": mime,
      "Accept-Ranges": "bytes",
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff",
    };
    const rangeHeader = typeof req.headers?.range === "string" ? req.headers.range.trim() : "";
    if (rangeHeader && total > 0) {
      const m = /^bytes=(\d*)-(\d*)$/i.exec(rangeHeader);
      if (!m || (!m[1] && !m[2])) {
        res.writeHead(416, { ...baseHeaders, "Content-Range": `bytes */${total}`, "Content-Length": 0 });
        res.end();
        return;
      }
      let start = m[1] ? Number.parseInt(m[1], 10) : Math.max(0, total - Number.parseInt(m[2], 10));
      let end = m[1] && m[2] ? Number.parseInt(m[2], 10) : total - 1;
      if (!Number.isFinite(start) || !Number.isFinite(end) || start < 0 || start >= total || end < start) {
        res.writeHead(416, { ...baseHeaders, "Content-Range": `bytes */${total}`, "Content-Length": 0 });
        res.end();
        return;
      }
      end = Math.min(end, total - 1);
      const chunkLen = end - start + 1;
      res.writeHead(206, {
        ...baseHeaders,
        "Content-Range": `bytes ${start}-${end}/${total}`,
        "Content-Length": chunkLen,
      });
      if (req.method === "HEAD") {
        res.end();
        return;
      }
      fs.createReadStream(filePath, { start, end }).pipe(res);
      return;
    }
    res.writeHead(200, {
      ...baseHeaders,
      "Content-Length": total,
    });
    if (req.method === "HEAD") {
      res.end();
      return;
    }
    fs.createReadStream(filePath).pipe(res);
  });
  return {
    server,
    listen: () =>
      new Promise((resolve, reject) => {
        server.once("error", reject);
        server.listen(port, "127.0.0.1", () => {
          const addr = server.address();
          resolve(typeof addr === "object" && addr ? addr.port : port);
        });
      }),
    close: () => new Promise((resolve) => server.close(() => resolve())),
  };
}

const isCli = process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isCli) {
  const portArgIdx = process.argv.indexOf("--port");
  const requestedPort = portArgIdx >= 0 ? Number(process.argv[portArgIdx + 1]) : Number(process.env.PORT || 8080);
  const projectRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
  const srv = createEkovozDevServer({ projectRoot, port: Number.isFinite(requestedPort) ? requestedPort : 8080 });
  srv.listen().then((boundPort) => {
    console.log(`[ekovoz dev_server] Same-Origin virtual mount ready at http://127.0.0.1:${boundPort}/`);
  });
}

