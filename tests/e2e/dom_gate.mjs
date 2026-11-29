// tests/e2e/dom_gate.mjs — Compuerta E2E de Motor Real con Chrome Headless --dump-dom
// Sirve web/ sobre un servidor HTTP efímero en 127.0.0.1:0 y ejecuta Chrome Headless sin abrir navegador interactivo.

import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { launchHeadlessChromeCdp } from './cdp_client_minimal.mjs';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const WEB_ROOT = path.resolve(__dirname, '../../web');
const PACKS_ROOT = path.resolve(__dirname, '../../packs');
const PACKS_FONTS_ROOT = path.join(PACKS_ROOT, 'fonts');

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.mjs': 'application/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.ico': 'image/x-icon',
  '.pdf': 'application/pdf',
  '.ttf': 'font/ttf',
  '.otf': 'font/otf',
  '.zst': 'application/zstd',
  '.wasm': 'application/wasm',
  '.ekpack': 'application/octet-stream',
  '.webmanifest': 'application/manifest+json; charset=utf-8'
};

function findHeadlessBrowserBinary() {
  const candidates = [
    process.env.CHROME_BIN,
    'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
    'C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe',
    'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe',
    'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe',
    '/usr/bin/google-chrome',
    '/usr/bin/chromium',
    '/usr/bin/chromium-browser'
  ].filter(Boolean);

  for (const bin of candidates) {
    if (fs.existsSync(bin)) return bin;
  }
  throw new Error('No headless Chrome/Edge binary found on system');
}

export function startEphemeralWebServer(rootDir = WEB_ROOT, { strictProductionTopology = true } = {}) {
  const statusCounters = { total404: 0, paths404: [] };
  return new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      try {
        const parsed = new URL(req.url || '/', 'http://127.0.0.1');
        let relPath = decodeURIComponent(parsed.pathname);
        if (relPath.endsWith('/')) relPath += 'index.html';
        const safeRel = path.normalize(relPath).replace(/^(\.\.(\/|\\|$))+/, '').replace(/^[/\\]+/, '');
        let diskPath = path.join(rootDir, safeRel);
        // D1-V2G: Montaje único Same-Origin `/packs/` (github.com/ekovoz/packs -> https://ekovoz.github.io/packs/),
        // con CERO `dist_federation` fantasma (`packs-01..07` ni `editions-01` quedan deshabilitados bajo strictProductionTopology).
        if (!fs.existsSync(diskPath) && /^packs([/\\]|$)/.test(safeRel)) {
          const subRel = safeRel.replace(/^packs[/\\]?/, '');
          const packCandidate = /^fonts([/\\]|$)/.test(subRel)
            ? path.join(PACKS_FONTS_ROOT, subRel.replace(/^fonts[/\\]?/, ''))
            : path.join(PACKS_ROOT, subRel);
          if (fs.existsSync(packCandidate)) {
            diskPath = packCandidate;
          }
        }
        if (!fs.existsSync(diskPath) && safeRel === 'fonts_zst_manifest.json') {
          const zstManifest = path.join(PACKS_FONTS_ROOT, 'fonts_zst_manifest.json');
          if (fs.existsSync(zstManifest)) {
            diskPath = zstManifest;
          }
        }
        if (strictProductionTopology && /^(editions-0\d|packs-0\d)([/\\]|$)/.test(safeRel)) {
          statusCounters.total404 += 1;
          statusCounters.paths404.push(safeRel);
          res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
          res.end(req.method === 'HEAD' ? undefined : 'Strict Production Topology: Phantom Shard Disabled');
          return;
        }

        if (!fs.existsSync(diskPath) || fs.statSync(diskPath).isDirectory()) {
          const fallbackIdx = path.join(diskPath, 'index.html');
          if (fs.existsSync(fallbackIdx)) {
            diskPath = fallbackIdx;
          } else {
            statusCounters.total404 += 1;
            statusCounters.paths404.push(safeRel);
            res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
            res.end(req.method === 'HEAD' ? undefined : 'Not Found');
            return;
          }
        }

        const ext = path.extname(diskPath).toLowerCase();
        const contentType = MIME_TYPES[ext] || 'application/octet-stream';
        if (req.method === 'HEAD') {
          const stat = fs.statSync(diskPath);
          res.writeHead(200, {
            'Content-Type': contentType,
            'Content-Length': stat.size,
            'Accept-Ranges': 'bytes',
            'Cache-Control': 'no-store'
          });
          res.end();
          return;
        }
        const data = fs.readFileSync(diskPath);
        const rangeHeader = req.headers.range;
        if (typeof rangeHeader === 'string' && rangeHeader.startsWith('bytes=')) {
          const match = /^bytes=(\d+)-(\d*)$/.exec(rangeHeader.trim());
          if (match) {
            const start = Number(match[1]);
            const rawEnd = match[2] ? Number(match[2]) : data.length - 1;
            const end = Math.min(data.length - 1, rawEnd);
            if (start >= 0 && start <= end && start < data.length) {
              const slice = data.subarray(start, end + 1);
              res.writeHead(206, {
                'Content-Type': contentType,
                'Content-Length': slice.length,
                'Content-Range': `bytes ${start}-${end}/${data.length}`,
                'Accept-Ranges': 'bytes',
                'Cache-Control': 'no-store'
              });
              res.end(slice);
              return;
            }
          }
        }
        res.writeHead(200, {
          'Content-Type': contentType,
          'Content-Length': data.length,
          'Accept-Ranges': 'bytes',
          'Cache-Control': 'no-store'
        });
        res.end(data);
      } catch (err) {
        res.writeHead(500, { 'Content-Type': 'text/plain; charset=utf-8' });
        res.end(String(err));
      }
    });

    server.on('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const addr = server.address();
      resolve({
        port: addr.port,
        baseUrl: `http://127.0.0.1:${addr.port}`,
        statusCounters,
        close: () => new Promise((r) => server.close(() => r()))
      });
    });
  });
}

let chromeSerialQueue = Promise.resolve();

export async function dumpDomWithChrome(fullUrl, { virtualTimeBudgetMs = 20000 } = {}) {
  const run = async () => {
    const maxWaitMs = Math.max(30000, Number(virtualTimeBudgetMs) || 20000);
    const { cdp, close } = await launchHeadlessChromeCdp({ timeoutMs: 30000 });
    try {
      await cdp.send('Page.navigate', { url: fullUrl });
      const started = Date.now();
      const isSisterWork = /[?&]work=(felices|evangelios)\b/i.test(String(fullUrl));
      let lastHtml = '';
      while (Date.now() - started < maxWaitMs) {
        await new Promise((r) => setTimeout(r, 250));
        const elapsed = Date.now() - started;
        if (elapsed < 800) continue;
        const evalRes = await cdp.send('Runtime.evaluate', {
          returnByValue: true,
          expression: '({ ready: document.readyState, html: document.documentElement ? document.documentElement.outerHTML : "" })',
        });
        const snap = evalRes?.result?.value;
        const html = String(snap?.html || '');
        if (!html) continue;
        lastHtml = html;
        if (isSisterWork) {
          if (elapsed >= 2000 && snap?.ready === 'complete') {
            return `<!DOCTYPE html>\n${html}`;
          }
          continue;
        }
        const domLower = html.toLowerCase();
        const isHydrated =
          !domLower.includes('data-status="idle"') &&
          !domLower.includes('data-status="loading"') &&
          !html.includes('[Andamiaje ') &&
          (html.includes('data-verse=') ||
            domLower.includes('data-status="unavailable"') ||
            html.includes('mostrador-unavailable') ||
            html.includes('GMIS') ||
            html.includes('diglossic-bridge'));
        if (isHydrated) {
          return `<!DOCTYPE html>\n${html}`;
        }
      }
      return `<!DOCTYPE html>\n${lastHtml}`;
    } finally {
      await close();
    }
  };
  const task = chromeSerialQueue.then(run, run);
  chromeSerialQueue = task.catch(() => { });
  return task;
}

async function runHeadlessDomGate() {
  const srv = await startEphemeralWebServer(WEB_ROOT);
  try {
    const domRom = await dumpDomWithChrome(`${srv.baseUrl}/?ui=en&lang=es&ref=ROM.1.16`);
    const domAr = await dumpDomWithChrome(`${srv.baseUrl}/?ui=ar&lang=ar&ref=GEN.1.1`);
    const domTlh = await dumpDomWithChrome(`${srv.baseUrl}/?ui=en&lang=tlh&ref=ROM.1.1`);
    return { domRom, domAr, domTlh };
  } finally {
    await srv.close();
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const { domRom, domAr, domTlh } = await runHeadlessDomGate();
  console.log(JSON.stringify({
    romBytes: domRom.length,
    arBytes: domAr.length,
    tlhBytes: domTlh.length
  }));
}
