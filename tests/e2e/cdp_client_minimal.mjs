// tests/e2e/cdp_client_minimal.mjs — Cliente CDP RFC 6455 Nativo Node 20 (0 npm, $0/mo, SLICE-EKO-V2LEB-10)
import { spawn } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import net from "node:net";
import os from "node:os";
import path from "node:path";

function findChromeBinary() {
  const candidates = [
    process.env.CHROME_BIN,
    "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
    "C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe",
    "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
    "C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe",
    "/usr/bin/google-chrome",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
  ].filter(Boolean);
  for (const bin of candidates) {
    if (fs.existsSync(bin)) return bin;
  }
  throw new Error("No Chrome/Edge headless binary found on system");
}

function httpGetJson(url) {
  return new Promise((resolve, reject) => {
    http
      .get(url, (res) => {
        const chunks = [];
        res.on("data", (c) => chunks.push(c));
        res.on("end", () => {
          try {
            resolve(JSON.parse(Buffer.concat(chunks).toString("utf8")));
          } catch (e) {
            reject(e);
          }
        });
      })
      .on("error", reject);
  });
}

function encodeWsFrame(opcode, payloadBuf) {
  const mask = crypto.randomBytes(4);
  const len = payloadBuf.length;
  let header;
  if (len < 126) {
    header = Buffer.allocUnsafe(6);
    header[0] = 0x80 | opcode;
    header[1] = 0x80 | len;
    mask.copy(header, 2);
  } else if (len < 65536) {
    header = Buffer.allocUnsafe(8);
    header[0] = 0x80 | opcode;
    header[1] = 0x80 | 126;
    header.writeUInt16BE(len, 2);
    mask.copy(header, 4);
  } else {
    header = Buffer.allocUnsafe(14);
    header[0] = 0x80 | opcode;
    header[1] = 0x80 | 127;
    header.writeBigUInt64BE(BigInt(len), 2);
    mask.copy(header, 10);
  }
  const masked = Buffer.allocUnsafe(len);
  for (let i = 0; i < len; i += 1) {
    masked[i] = payloadBuf[i] ^ mask[i & 3];
  }
  return Buffer.concat([header, masked]);
}

function connectCdpWebSocket(wsUrl) {
  const u = new URL(wsUrl);
  return new Promise((resolve, reject) => {
    const key = crypto.randomBytes(16).toString("base64");
    const socket = net.createConnection({ host: u.hostname, port: Number(u.port) });
    let handshakeDone = false;
    let rawBuf = Buffer.alloc(0);
    let fragChunks = [];
    let nextId = 1;
    const pending = new Map();
    const listeners = new Set();

    const failAll = (err) => {
      for (const [, p] of pending) p.reject(err);
      pending.clear();
    };

    const handleFrame = (opcode, payload) => {
      if (opcode === 0x8) {
        socket.end();
        return;
      }
      if (opcode === 0x9) {
        socket.write(encodeWsFrame(0xA, payload));
        return;
      }
      let msg;
      try {
        msg = JSON.parse(payload.toString("utf8"));
      } catch {
        return;
      }
      if (typeof msg.id === "number" && pending.has(msg.id)) {
        const entry = pending.get(msg.id);
        pending.delete(msg.id);
        if (msg.error) {
          entry.reject(new Error(`CDP ${entry.method}: ${JSON.stringify(msg.error)}`));
        } else {
          entry.resolve(msg.result || {});
        }
      } else if (msg.method) {
        for (const fn of listeners) fn(msg);
      }
    };

    const drainFrames = () => {
      while (rawBuf.length >= 2) {
        const b0 = rawBuf[0];
        const b1 = rawBuf[1];
        const fin = (b0 & 0x80) !== 0;
        const opcode = b0 & 0x0f;
        let offset = 2;
        let len = b1 & 0x7f;
        if (len === 126) {
          if (rawBuf.length < 4) return;
          len = rawBuf.readUInt16BE(2);
          offset = 4;
        } else if (len === 127) {
          if (rawBuf.length < 10) return;
          len = Number(rawBuf.readBigUInt64BE(2));
          offset = 10;
        }
        const masked = (b1 & 0x80) !== 0;
        const need = offset + (masked ? 4 : 0) + len;
        if (rawBuf.length < need) return;
        let payload = rawBuf.subarray(offset + (masked ? 4 : 0), need);
        if (masked) {
          const m = rawBuf.subarray(offset, offset + 4);
          const unmasked = Buffer.allocUnsafe(len);
          for (let i = 0; i < len; i += 1) unmasked[i] = payload[i] ^ m[i & 3];
          payload = unmasked;
        }
        rawBuf = rawBuf.subarray(need);
        if (opcode >= 0x8) {
          handleFrame(opcode, payload);
        } else if (fin) {
          const full = fragChunks.length > 0 ? Buffer.concat([...fragChunks, payload]) : payload;
          const op = fragChunks.length > 0 ? 0x1 : opcode;
          fragChunks = [];
          handleFrame(op, full);
        } else {
          fragChunks.push(payload);
        }
      }
    };

    socket.on("error", (err) => {
      failAll(err);
      if (!handshakeDone) reject(err);
    });
    socket.on("close", () => failAll(new Error("CDP WebSocket closed")));

    socket.on("data", (chunk) => {
      rawBuf = Buffer.concat([rawBuf, chunk]);
      if (!handshakeDone) {
        const endIdx = rawBuf.indexOf("\r\n\r\n");
        if (endIdx === -1) return;
        const head = rawBuf.subarray(0, endIdx).toString("latin1");
        if (!head.startsWith("HTTP/1.1 101")) {
          reject(new Error(`CDP WS handshake failed: ${head.split("\r\n")[0]}`));
          socket.destroy();
          return;
        }
        handshakeDone = true;
        rawBuf = rawBuf.subarray(endIdx + 4);
        const send = (method, params = {}) =>
          new Promise((res, rej) => {
            const id = nextId++;
            pending.set(id, { resolve: res, reject: rej, method });
            socket.write(encodeWsFrame(0x1, Buffer.from(JSON.stringify({ id, method, params }), "utf8")));
          });
        const evaluate = async (expression) => {
          const res = await send("Runtime.evaluate", {
            expression,
            awaitPromise: true,
            returnByValue: true,
          });
          if (res.exceptionDetails) {
            const detail =
              res.exceptionDetails.exception?.description ||
              res.exceptionDetails.text ||
              JSON.stringify(res.exceptionDetails);
            throw new Error(`CDP eval error: ${detail}`);
          }
          return res.result?.value;
        };
        const waitForEvent = (method, predicate = () => true, timeoutMs = 15000) =>
          new Promise((res, rej) => {
            const timer = setTimeout(() => {
              listeners.delete(fn);
              rej(new Error(`CDP timeout waiting for ${method}`));
            }, timeoutMs);
            const fn = (ev) => {
              if (ev.method === method && predicate(ev.params)) {
                clearTimeout(timer);
                listeners.delete(fn);
                res(ev.params);
              }
            };
            listeners.add(fn);
          });
        resolve({
          send,
          evaluate,
          waitForEvent,
          close: () => socket.destroy(),
        });
      }
      if (handshakeDone && rawBuf.length > 0) drainFrames();
    });

    socket.on("connect", () => {
      const reqHead =
        `GET ${u.pathname}${u.search} HTTP/1.1\r\n` +
        `Host: ${u.host}\r\n` +
        `Upgrade: websocket\r\n` +
        `Connection: Upgrade\r\n` +
        `Sec-WebSocket-Key: ${key}\r\n` +
        `Sec-WebSocket-Version: 13\r\n\r\n`;
      socket.write(reqHead);
    });
  });
}

export async function launchHeadlessChromeCdp({ timeoutMs = 25000 } = {}) {
  const bin = findChromeBinary();
  const tmpProfile = fs.mkdtempSync(path.join(os.tmpdir(), "ekovoz-cdp-"));
  const proc = spawn(
    bin,
    [
      "--headless=new",
      "--remote-debugging-port=0",
      "--no-first-run",
      "--no-default-browser-check",
      "--disable-gpu",
      "--disable-extensions",
      "--disable-background-networking",
      `--user-data-dir=${tmpProfile}`,
      "about:blank",
    ],
    { stdio: ["ignore", "ignore", "pipe"] },
  );

  const cdpEndpoint = await new Promise((resolve, reject) => {
    let stderr = "";
    const timer = setTimeout(() => {
      reject(new Error(`Timed out launching Chrome CDP:\n${stderr}`));
    }, timeoutMs);
    proc.stderr.on("data", (chunk) => {
      stderr += chunk.toString("utf8");
      const m = /DevTools listening on (ws:\/\/127\.0\.0\.1:(\d+)\/[^\s]+)/.exec(stderr);
      if (m) {
        clearTimeout(timer);
        resolve({ browserWs: m[1], cdpPort: Number(m[2]) });
      }
    });
    proc.once("exit", (code) => {
      clearTimeout(timer);
      reject(new Error(`Chrome exited prematurely (${code}):\n${stderr}`));
    });
  });

  let pageTarget = null;
  for (let i = 0; i < 20; i += 1) {
    const targets = await httpGetJson(`http://127.0.0.1:${cdpEndpoint.cdpPort}/json/list`);
    pageTarget = targets.find((t) => t.type === "page" && t.webSocketDebuggerUrl);
    if (pageTarget) break;
    await new Promise((r) => setTimeout(r, 100));
  }
  if (!pageTarget) {
    throw new Error("No Chrome page target found via /json/list");
  }

  const cdp = await connectCdpWebSocket(pageTarget.webSocketDebuggerUrl);
  await cdp.send("Page.enable");
  await cdp.send("Runtime.enable");
  await cdp.send("DOM.enable");

  const close = async () => {
    cdp.close();
    try {
      proc.kill("SIGKILL");
    } catch {
      // ignore if already exited
    }
    await new Promise((r) => setTimeout(r, 250));
    try {
      fs.rmSync(tmpProfile, { recursive: true, force: true });
    } catch {
      // ignore transient Windows handle release
    }
  };

  return { proc, cdp, cdpPort: cdpEndpoint.cdpPort, close };
}
