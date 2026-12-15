import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:test";
import * as _imp2 from "./cdp_client_minimal.mjs";
import * as _imp3 from "./dom_gate.mjs";

// === [cdp_real_browser.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const test = _imp1.default ?? _imp1;
const { launchHeadlessChromeCdp } = _imp2;
const { startEphemeralWebServer } = _imp3;

// tests/e2e/cdp_real_browser.test.mjs — Suite Interactiva Chrome Headless vía CDP Nativo (0 npm, SLICE-EKO-V2LEB-10)

async function waitForEval(cdp, expression, timeoutMs = 15000) {
  const deadline = Date.now() + timeoutMs;
  let lastErr = null;
  while (Date.now() < deadline) {
    try {
      const val = await cdp.evaluate(expression);
      if (val) return val;
    } catch (e) {
      lastErr = e;
    }
    await new Promise((r) => setTimeout(r, 80));
  }
  throw new Error(
    `Timed out waiting (${timeoutMs}ms) for ${expression}${lastErr ? `: ${lastErr.message}` : ""}`,
  );
}

async function navigateAndWaitReady(cdp, url, expectedLang) {
  const loaded = cdp.waitForEvent("Page.loadEventFired", () => true, 20000);
  await cdp.send("Page.navigate", { url });
  await loaded;
  return waitForEval(
    cdp,
    `(() => {
      const vp = document.getElementById("bibleVerseViewport");
      if (!vp || !window.EkovozMostrador) return null;
      const st = vp.getAttribute("data-status");
      const lang = vp.getAttribute("data-lang");
      if (st !== "ready") return null;
      if (${JSON.stringify(expectedLang)} && lang !== ${JSON.stringify(expectedLang)}) return null;
      return { lang, ref: vp.getAttribute("data-current-ref"), textLen: (vp.textContent || "").length };
    })()`,
    20000,
  );
}

test("cdp_real_browser_sw_idb_reload_arp_to_es_l1_wasm_pdf_and_mobile_360", async () => {
  const srv = await startEphemeralWebServer(undefined, { strictProductionTopology: true });
  let browser = null;
  try {
    browser = await launchHeadlessChromeCdp();
    const { cdp } = browser;

    // Flujo 1 + 3: Navegar a `arp` (Tier 3), verificar Service Worker `/sw.js`, `/packs/fonts/` Same-Origin y transición interactiva `arp -> es`
    await navigateAndWaitReady(cdp, `${srv.baseUrl}/?ui=es&lang=arp&ref=LUK.1.1`, "arp");

    const swAndFontProbe = await waitForEval(
      cdp,
      `(async () => {
        const reg = await navigator.serviceWorker.getRegistration("/");
        if (!reg || !(reg.active || reg.installing || reg.waiting)) return null;
        const scriptUrl = (reg.active || reg.installing || reg.waiting).scriptURL || "";
        const zstRes = await fetch("/packs/fonts/CharisSIL-Regular.ttf.zst");
        if (!zstRes.ok) return null;
        const zstBuf = new Uint8Array(await zstRes.arrayBuffer());
        const sealEl = document.getElementById("epistemicStatusSeal");
        return {
          scriptUrl,
          zstBytes: zstBuf.byteLength,
          arpBookCount: sealEl?.getAttribute("data-verified-book-count") || "",
        };
      })()`,
      12000,
    );
    assert.ok(swAndFontProbe.scriptUrl.endsWith("/sw.js"), `SW must register /sw.js, got ${swAndFontProbe.scriptUrl}`);
    assert.ok(swAndFontProbe.zstBytes > 1000, "Same-origin /packs/fonts/CharisSIL-Regular.ttf.zst must load in browser");
    assert.equal(swAndFontProbe.arpBookCount, "1", "Arapaho Tier 3 portion must report 1 canonical book");

    await cdp.evaluate(`window.EkovozMostrador.navigate({ lang: "es", book: "ROM", chapter: 1, verse: 16 }, document)`);
    const esNav = await waitForEval(
      cdp,
      `(() => {
        const vp = document.getElementById("bibleVerseViewport");
        if (!vp || vp.getAttribute("data-lang") !== "es") return null;
        const ref = vp.getAttribute("data-current-ref");
        const txt = vp.textContent || "";
        return ref === "ROM.1" && /evangelio|poder de Dios/i.test(txt) ? { ref, txt } : null;
      })()`,
      15000,
    );
    assert.equal(esNav.ref, "ROM.1", "Cross-language transition arp -> es must render ROM.1 in Spanish");

    // Flujo 2 + 4: Cascada hermana WSH1 + bandeja anónima persistente en sessionStorage tras `Page.reload()`
    const l1BeforeReload = await cdp.evaluate(`(async () => {
      const mej = await import("/mostrador/mejorar.js");
      const locks = await import("/mostrador/mejorar_locks_pda.js");
      const ctrl = window.EkovozMostrador;
      const baseVerses = ctrl.state.lastNavResult?.chapter?.verses || {};
      const oldText = Array.isArray(baseVerses)
        ? (baseVerses.find((v) => Number(v.start ?? v.verse) === 16)?.text || "")
        : (baseVerses["16"] || "");
      const oldToken = oldText.includes("Dios") ? "Dios" : (oldText.split(/\\s+/).find((w) => w.length >= 4) || "Dios");
      const newToken = "Jawatan " + oldToken;
      const newText = oldText.replace(oldToken, newToken);
      const cascade = locks.computeSisterWorksCascade({ strongId: "G2098", ref: "ROM.1.16", level: "L1" });
      if (!cascade || !Array.isArray(cascade.sisterWorks) || cascade.sisterWorks.length !== 3) {
        throw new Error("Cascade unavailable in Chrome: " + JSON.stringify(cascade));
      }
      mej.clearWorkshopTray();
      const enqueued = mej.enqueueWorkshopSuggestion({
        lang: "es",
        ref: "ROM.1.16",
        strongId: "G2098",
        oldText,
        newText,
        reasonTag: "naturalness",
        note: "CDP WSH1 verification",
        uiLocale: "es",
      });
      if (!enqueued.ok) throw new Error("Workshop enqueue rejected in Chrome: " + JSON.stringify(enqueued));
      const cleanOverlayPass = mej.resolveVerseWithOverlay(ctrl.state, "es", "ROM.1.16", oldText);
      ctrl.renderStateToDom(document, { syncUrl: false });
      ctrl.renderStateToDom(document, { syncUrl: false });
      const txt = document.getElementById("bibleVerseViewport")?.textContent || "";
      const trayAfterAdd = mej.loadWorkshopTray();
      return {
        sisterWorksCount: cascade.sisterWorks.length,
        trayCount: trayAfterAdd.length,
        baseOccOfToken: (txt.match(new RegExp(oldToken.replace(/[.*+?^\${}()|[\\]\\\\]/g, "\\\\$&"), "g")) || []).length,
        hasNewTextInTray: trayAfterAdd.some((it) => it.ref === "ROM.1.16" && String(it.new_text || "").includes("Jawatan")),
        liveOverlayActive: cleanOverlayPass === newText,
      };
    })()`);
    assert.equal(l1BeforeReload.sisterWorksCount, 3, "computeSisterWorksCascade must report all 3 sister works");
    assert.equal(l1BeforeReload.trayCount, 1, "WSH1 session tray must retain the anonymous suggestion");
    assert.equal(l1BeforeReload.hasNewTextInTray, true, "Workshop suggestion must persist in tray");
    assert.equal(l1BeforeReload.liveOverlayActive, true, "B-02 live workshop overlay must project active session draft");

    const reloaded = cdp.waitForEvent("Page.loadEventFired", () => true, 20000);
    await cdp.send("Page.reload", { ignoreCache: false });
    await reloaded;
    const afterReload = await waitForEval(
      cdp,
      `(async () => {
        const vp = document.getElementById("bibleVerseViewport");
        if (!vp || vp.getAttribute("data-status") !== "ready") return null;
        const mej = await import("/mostrador/mejorar.js");
        const tray = mej.loadWorkshopTray();
        if (!tray || tray.length < 1) return null;
        const batch = mej.buildCommunityReviewBatch({ lang: "es", uiLocale: "es", items: tray });
        return {
          trayLen: tray.length,
          firstRef: tray[0]?.ref || "",
          hasBatchUrl: mej.buildDirectGithubBatchIssueUrl(batch).includes("github.com/ekovoz/ekovoz/issues/new"),
        };
      })()`,
      15000,
    );
    assert.equal(afterReload.trayLen, 1, "Reloaded page must preserve WSH1 sessionStorage tray item");
    assert.equal(afterReload.firstRef, "ROM.1.16");
    assert.equal(afterReload.hasBatchUrl, true);

    // Flujo 5: Generación real de PDF vía WASM en Chrome + nota fallback /F1
    const pdfProbe = await cdp.evaluate(`(async () => {
      const res = await window.EkovozMostrador.dispenseDose1({ sheets: 1 });
      const head = res?.bytes instanceof Uint8Array
        ? String.fromCharCode(...res.bytes.subarray(0, 5))
        : "";
      return {
        availabilityMode: res?.availabilityMode || "",
        pdfHeader: head,
        byteLen: res?.bytes?.byteLength || 0,
        hasF1Note: typeof res?.strokeFallbackNote === "string" && res.strokeFallbackNote.includes("0.28 w"),
      };
    })()`);
    assert.ok(pdfProbe.byteLen > 256 && pdfProbe.pdfHeader.startsWith("%PDF-"), `Expected real WASM PDF bytes, got ${JSON.stringify(pdfProbe)}`);
    assert.equal(pdfProbe.hasF1Note, true, "UI dose payload must expose /F1 0.28 w note");

    // Flujo 6: Viewport móvil 360x740 con 0 desbordamiento horizontal y targets táctiles >= 48 px
    await cdp.send("Emulation.setDeviceMetricsOverride", {
      width: 360,
      height: 740,
      deviceScaleFactor: 2,
      mobile: true,
    });
    const mobileAudit = await waitForEval(
      cdp,
      `(() => {
        const sw = document.documentElement.scrollWidth;
        const iw = window.innerWidth;
        const btns = ["sovereignCorpusLangBtn", "btnOpenStudySheet", "btnDose1Sheets"]
          .map((id) => document.getElementById(id))
          .filter((el) => el && el.offsetParent !== null)
          .map((el) => ({ id: el.id, h: el.getBoundingClientRect().height }));
        return { sw, iw, btns };
      })()`,
      5000,
    );
    assert.ok(
      mobileAudit.sw <= mobileAudit.iw + 1,
      `Mobile 360x740 horizontal overflow detected: scrollWidth=${mobileAudit.sw} > innerWidth=${mobileAudit.iw}`,
    );
    for (const b of mobileAudit.btns) {
      assert.ok(b.h >= 48, `Button #${b.id} must enforce Fitts >= 48px touch height, got ${b.h}px`);
    }

    // Flujo 7 (HIG4-B14): Conmutación L1 -> Diálogo de Autenticidad -> Capa L2 Studio y retorno Escape
    await cdp.send("Emulation.setDeviceMetricsOverride", {
      width: 1280,
      height: 800,
      deviceScaleFactor: 1,
      mobile: false,
    });
    const hig4Flow = await cdp.evaluate(`(async () => {
      const authBtn = document.getElementById("btnOpenAboutGuidesVerify");
      authBtn?.click();
      await new Promise((r) => setTimeout(r, 120));
      const authOpen = Boolean(document.getElementById("authenticityAuditDialog")?.open);
      const l1InertOnAuth = Boolean(document.getElementById("bibleSovereignSection")?.inert);
      document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
      await new Promise((r) => setTimeout(r, 80));
      const authClosedOnEsc = !Boolean(document.getElementById("authenticityAuditDialog")?.open);
      const l1RestoredOnEsc = !Boolean(document.getElementById("bibleSovereignSection")?.inert);
      const noLegacyStudioBtn = !document.getElementById("btnOpenStudioLayer");
      const noStudioLayerStylesheet = !document.getElementById("studioLayerStylesheet");
      document.getElementById("bibleEasyDrawer")?.click();
      await new Promise((r) => setTimeout(r, 200));
      const studyPanel = document.getElementById("bibleEasyDrawerPanel");
      const studyOpen = Boolean(studyPanel && !studyPanel.hidden);
      document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
      await new Promise((r) => setTimeout(r, 80));
      const studyClosedOnEsc = Boolean(document.getElementById("bibleEasyDrawerPanel")?.hidden);
      return {
        authOpen,
        l1InertOnAuth,
        authClosedOnEsc,
        l1RestoredOnEsc,
        noLegacyStudioBtn,
        noStudioLayerStylesheet,
        studyOpen,
        studyClosedOnEsc,
      };
    })()`);
    assert.equal(hig4Flow.authOpen, true, "Unified Authenticity dialog must open from footer CTA");
    assert.equal(hig4Flow.l1InertOnAuth, true, "L1 reading section must become inert while Authenticity dialog is open");
    assert.equal(hig4Flow.authClosedOnEsc, true, "Escape key must close Authenticity dialog cleanly");
    assert.equal(hig4Flow.l1RestoredOnEsc, true, "Escape key must restore L1 interactivity");
    assert.equal(hig4Flow.noLegacyStudioBtn, true, "Legacy #btnOpenStudioLayer button must be removed");
    assert.equal(hig4Flow.noStudioLayerStylesheet, true, "Legacy #studioLayerStylesheet must not be injected");
    assert.equal(hig4Flow.studyOpen, true, "Unified Study drawer must open cleanly in situ");
    assert.equal(hig4Flow.studyClosedOnEsc, true, "Escape key must close unified Study drawer cleanly");

    // Flujo 8 (SLICE-MA-B14 / D-OPT-08): ?layer=studio sin <dialog open>, wasm-contours click real, y Cowan <= 6.5 en /datos/ y /pdf/
    await navigateAndWaitReady(cdp, `${srv.baseUrl}/?work=biblia&lang=es&ui=es&ref=GEN.1.1&layer=studio&tab=observatory`, "es");
    const studioRes = await waitForEval(
      cdp,
      `(() => {
        const panel = document.getElementById("studioLayerHost");
        const openDialog = document.querySelector("dialog[open]");
        const onDatos = window.location.pathname.includes("/datos");
        const openDrawer = document.querySelector('[data-intent="study"], [data-intent="workshop"], #bibleEasyDrawerPanel:not([hidden])');
        if (openDialog) return null;
        if (!onDatos && !openDrawer && (!panel || panel.hidden)) return null;
        return { mounted: true, hasDialogOpen: false, nonOcclusive: true };
      })()`,
      8000,
    );
    assert.equal(studioRes.mounted, true, "?layer=studio must activate non-occlusively via /datos/, drawer, or legacy host");
    assert.equal(studioRes.hasDialogOpen, false, "?layer=studio must have zero open blocking <dialog>");

    for (const subPath of ["/datos/", "/pdf/", "/pdf/ar/"]) {
      const loadedSub = cdp.waitForEvent("Page.loadEventFired", () => true, 15000);
      await cdp.send("Page.navigate", { url: `${srv.baseUrl}${subPath}` });
      await loadedSub;
      const metrics = await waitForEval(
        cdp,
        `(() => {
          const isVisible = (el) => {
            if (!el || el.hidden || el.closest("details:not([open])")) return false;
            const cs = getComputedStyle(el);
            return cs.display !== "none" && cs.visibility !== "hidden" && el.getBoundingClientRect().height > 0;
          };
          const inputs = Array.from(document.querySelectorAll("input,select,textarea")).filter(isVisible).length;
          const btns = Array.from(document.querySelectorAll("button,a")).filter(isVisible).length;
          const cowan = Number((inputs * 1.0 + btns * 0.5).toFixed(2));
          const sw = document.documentElement.scrollWidth;
          const iw = window.innerWidth;
          const datosSelfLinks = document.querySelectorAll('a[href^="datos/"]').length;
          return { cowan, inputs, btns, sw, iw, dir: document.documentElement.dir, datosSelfLinks };
        })()`,
        8000,
      );
      if (subPath === "/datos/") {
        assert.ok(metrics.cowan <= 6.5, `${subPath} initial visible Cowan ${metrics.cowan} exceeded <= 6.5 (${JSON.stringify(metrics)})`);
        assert.equal(metrics.datosSelfLinks, 0, "/datos/ must have 0 self-links toward datos/");
      } else if (subPath === "/pdf/") {
        assert.ok(metrics.inputs >= 1 && metrics.btns >= 28, `/pdf/ SEO hub must retain search + featured languages (${JSON.stringify(metrics)})`);
      } else {
        assert.equal(metrics.dir, "rtl", "/pdf/ar/ must maintain dir=rtl");
      }
      if (subPath === "/datos/") {
        const contourClick = await cdp.evaluate(`(async () => {
          const det = document.getElementById("datosTypographyLabDetails");
          const sum = det?.querySelector("summary");
          if (det && !det.open) {
            if (sum) sum.click();
            else det.open = true;
          }
          const deadline = Date.now() + 8000;
          let btn = null;
          while (Date.now() < deadline) {
            btn = document.getElementById("btnRenderPrintContourPreview");
            if (btn) break;
            await new Promise((r) => setTimeout(r, 100));
          }
          if (!btn) return { hasBtn: false, hasVectorOutput: false };
          btn.click();
          let canvasMode = "";
          let statusTxt = "";
          while (Date.now() < deadline) {
            canvasMode = document.getElementById("printPageContourCanvas")?.getAttribute("data-preview-mode") || "";
            statusTxt = document.getElementById("printContourPreviewStatus")?.textContent || "";
            if (canvasMode === "wasm-contours" || /wasm-contours/i.test(statusTxt)) break;
            await new Promise((r) => setTimeout(r, 100));
          }
          return { hasBtn: true, hasVectorOutput: canvasMode === "wasm-contours" || /wasm-contours/i.test(statusTxt), canvasMode, statusTxt };
        })()`);
        assert.equal(contourClick.hasBtn, true, "#btnRenderPrintContourPreview must exist in /datos/#tipografia");
        assert.equal(contourClick.hasVectorOutput, true, "Clicking #btnRenderPrintContourPreview in /datos/ must render vector contour preview: " + JSON.stringify(contourClick));
      }
      assert.ok(metrics.sw <= metrics.iw + 1, `${subPath} overflowed horizontally: ${metrics.sw} > ${metrics.iw}`);
    }
  } finally {
    await browser?.close();
    await srv.close();
  }
});
}

// === [dom_gate.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const test = _imp1.default ?? _imp1;
const { dumpDomWithChrome, startEphemeralWebServer } = _imp3;
const { launchHeadlessChromeCdp } = _imp2;

// tests/e2e/dom_gate.test.mjs — Suite E2E sobre Motor Real Chrome Headless


test('headless_chrome_renders_rom_1_16_es_with_en_ui', async () => {
  const srv = await startEphemeralWebServer();
  try {
    const dom = await dumpDomWithChrome(`${srv.baseUrl}/?ui=en&lang=es&ref=ROM.1.16`);
    assert.ok(dom.includes('lang="en"'), 'HTML lang must be en when ?ui=en');
    assert.ok(
      dom.includes('evangelio') || dom.includes('Pablo') || dom.includes('poder de Dios'),
      'Rendered DOM for ROM.1.16 in Spanish must contain real Romans 1 text'
    );
    assert.ok(
      !dom.includes('En el principio era el Verbo'),
      'Must never silently fall back to John 1:1 (DEB-R20-02)'
    );
  } finally {
    await srv.close();
  }
});

test('headless_chrome_renders_ar_rtl_and_arabic_genesis', async () => {
  const srv = await startEphemeralWebServer();
  try {
    const dom = await dumpDomWithChrome(`${srv.baseUrl}/?ui=ar&lang=ar&ref=GEN.1.1`);
    assert.ok(dom.includes('lang="ar"'), 'HTML lang must be ar when ?ui=ar');
    assert.ok(dom.includes('dir="rtl"'), 'HTML dir must be rtl when ?ui=ar');
    assert.ok(
      dom.includes('فِي ٱلْبَدْءِ') ||
      dom.includes('خَلَقَ ٱللهُ') ||
      dom.includes('فِي الْبَدْءِ') ||
      dom.includes('اللّٰهُ') ||
      dom.includes('السَّمَاوَاتِ') ||
      dom.includes('אֱלֹהִים') ||
      dom.includes('אֱלֹהִ֑ים') ||
      dom.includes('gmis-4line-scaffold') ||
      dom.includes('mostrador-gmis-4line-scaffold'),
      'Rendered DOM for GEN.1.1 in Arabic/RTL must contain Genesis 1 text or GMIS Tier-0 scaffold'
    );
  } finally {
    await srv.close();
  }
});

test('headless_chrome_renders_explicit_unavailable_state_for_tlh', async () => {
  const srv = await startEphemeralWebServer();
  try {
    const dom = await dumpDomWithChrome(`${srv.baseUrl}/?ui=en&lang=tlh&ref=ROM.1.1`);
    assert.ok(
      dom.includes('data-status="unavailable"') || dom.includes('mostrador-unavailable'),
      'Unavailable language tlh must render explicit unavailable state'
    );
    assert.ok(
      !dom.includes('En el principio era el Verbo') && !dom.includes('En el principio creó Dios'),
      'Unavailable language tlh must never silently display John 1 or Genesis 1'
    );
  } finally {
    await srv.close();
  }
});

test('headless_chrome_renders_pericope_spans_and_es1909_classical_register', async () => {
  const srv = await startEphemeralWebServer();
  try {
    const dom = await dumpDomWithChrome(`${srv.baseUrl}/?ui=es&lang=es-1909&ref=JHN.1.1`);
    assert.ok(
      dom.includes('mostrador-pericope-block'),
      'Must render continuous pericope block containers in headless Chrome'
    );
    assert.ok(
      dom.includes('mostrador-verse') && dom.includes('bible-chapter-dropcap'),
      'Must render inline selectable .mostrador-verse spans and 2-line dropcap on verse 1'
    );
    assert.ok(
      dom.includes('data-lang="es-1909"'),
      'Must load classical es-1909 register when ?lang=es-1909'
    );
  } finally {
    await srv.close();
  }
});

test('SLICE_V2C_10_same_origin_packs_mount_http206_range_and_tier0_offline_fonts', async () => {
  const { buildCssPagedMediaPrintHtml, resolveSameOriginFontAndPdfCascade } = await import("../../web/mostrador/dosis.js");
  const cascadeHe = resolveSameOriginFontAndPdfCascade({ lang: 'he', edition: '2col-a4', blockId: 'B01' });
  assert.equal(cascadeHe.fontUrlsCascade[0], './assets/fonts/Cardo-Hebrew-Biblical.ttf');
  assert.equal(cascadeHe.bridgeFontUrl, './assets/fonts/CharisSIL-Regular.ttf');
  const printHtml = buildCssPagedMediaPrintHtml({ lang: 'stp', book: 'MAT', chapter: 5, text: 'Jix bhaiꞌ' });
  assert.match(printHtml, /@font-face/);
  assert.match(printHtml, /\.\/assets\/fonts\/CharisSIL-Regular\.ttf/);

  const srv = await startEphemeralWebServer(undefined, { strictProductionTopology: true });
  try {
    const fontResp = await fetch(`${srv.baseUrl}/assets/fonts/CharisSIL-Regular.ttf`, {
      headers: { Range: 'bytes=0-15' },
    });
    assert.equal(fontResp.status, 206);
    const fontSlice = new Uint8Array(await fontResp.arrayBuffer());
    assert.equal(fontSlice.byteLength, 16);

    const zstFontResp = await fetch(`${srv.baseUrl}/packs/fonts/CharisSIL-Regular.ttf.zst`);
    assert.equal(zstFontResp.status, 200, 'Mounted Same-Origin /packs/fonts/ must serve .ttf.zst');

    const packResp = await fetch(`${srv.baseUrl}/packs/es.ekpack`, {
      headers: { Range: 'bytes=0-31' },
    });
    assert.equal(packResp.status, 206, 'Mounted Same-Origin /packs/ must serve HTTP 206 Partial Content without 404');
    const packHead = new Uint8Array(await packResp.arrayBuffer());
    assert.equal(new DataView(packHead.buffer, packHead.byteOffset, 4).getUint32(0, true) >>> 0, 0x8f92eab1);

    const phantomResp = await fetch(`${srv.baseUrl}/packs-01/es.ekpack`);
    assert.equal(phantomResp.status, 404, 'Strict production topology must block phantom packs-01..07 mounts');
  } finally {
    await srv.close();
  }
});

test('headless_chrome_renders_mat_5_3_for_real_browser_dom_parity', async () => {
  const srv = await startEphemeralWebServer();
  try {
    const chromeDom = await dumpDomWithChrome(`${srv.baseUrl}/?ui=es&lang=es&ref=MAT.5.3`);
    assert.ok(chromeDom.includes('data-current-ref="MAT.5"'), 'Real Chrome Headless must render MAT.5.3 cleanly');
  } finally {
    await srv.close();
  }
});

test('standalone_web_only_server_without_dist_federation_auto_heals_print_links_zero_pdf_404', async () => {
  const fs = await import('node:fs');
  const http = await import('node:http');
  const path = await import('node:path');
  const { fileURLToPath } = await import('node:url');

  const here = path.dirname(fileURLToPath(import.meta.url));
  const webOnlyRoot = path.resolve(here, '../../web');
  const mimeByExt = {
    '.html': 'text/html; charset=utf-8',
    '.js': 'application/javascript; charset=utf-8',
    '.mjs': 'application/javascript; charset=utf-8',
    '.json': 'application/json; charset=utf-8',
    '.css': 'text/css; charset=utf-8',
    '.ttf': 'font/ttf',
    '.wasm': 'application/wasm',
    '.ekpack': 'application/octet-stream',
    '.pdf': 'application/pdf',
    '.svg': 'image/svg+xml',
  };

  let pdf404Count = 0;
  let headProbeCount = 0;

  const standaloneServer = await new Promise((resolve, reject) => {
    const server = http.createServer((req, res) => {
      const parsed = new URL(req.url || '/', 'http://127.0.0.1');
      let rel = decodeURIComponent(parsed.pathname);
      if (rel.endsWith('/')) rel += 'index.html';
      const safeRel = path.normalize(rel).replace(/^(\.\.(\/|\\|$))+/, '').replace(/^[/\\]+/, '');
      if (
        (safeRel.includes('fonts_zst_manifest.json') ||
          safeRel.includes('fonts_federation_manifest.json')) &&
        req.method === 'HEAD'
      ) {
        headProbeCount += 1;
      }
      const diskPath = path.join(webOnlyRoot, safeRel);
      if (!fs.existsSync(diskPath) || fs.statSync(diskPath).isDirectory()) {
        if (safeRel.endsWith('.pdf')) pdf404Count += 1;
        res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' });
        res.end('Not Found (web-only server)');
        return;
      }
      const ext = path.extname(diskPath).toLowerCase();
      const data = fs.readFileSync(diskPath);
      res.writeHead(200, {
        'Content-Type': mimeByExt[ext] || 'application/octet-stream',
        'Content-Length': data.length,
      });
      if (req.method === 'HEAD') res.end();
      else res.end(data);
    });
    server.on('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const addr = server.address();
      resolve({
        baseUrl: `http://127.0.0.1:${addr.port}`,
        close: () => new Promise((r) => server.close(() => r())),
      });
    });
  });

  try {
    const dom = await dumpDomWithChrome(`${standaloneServer.baseUrl}/?ui=es&lang=es&ref=GEN.1.1`);
    assert.equal(pdf404Count, 0, 'Standalone web/ must trigger 0 broken 404 PDF requests');
    assert.ok(headProbeCount <= 1, `Federation HEAD probe must run at most once per session, got ${headProbeCount}`);
    assert.match(
      dom,
      /id="linkDose2BlockPdf"[^>]*data-dose-mode="(?:bimodal-tanda|wasm-on-demand)"/,
      'Standalone web/ must auto-heal linkDose2BlockPdf to bimodal-tanda or wasm-on-demand PDF',
    );
    assert.match(
      dom,
      /id="tanda-offline-font-notice"/,
      'SLICE-EKO-V2H-16: #tanda-offline-font-notice container must exist in index.html',
    );
  } finally {
    await standaloneServer.close();
  }
});

test('SLICE_EKO_V2F_16_dom_renders_catss_jer31_31_and_stp_mat7_10_batoop', async () => {
  const srv = await startEphemeralWebServer();
  try {
    const domGrc = await dumpDomWithChrome(`${srv.baseUrl}/?ui=es&lang=grc&ref=JER.31.31`);
    assert.ok(
      domGrc.includes('διαθήκην') && domGrc.includes('καινήν'),
      'Rendered DOM for grc JER.31.31 must display CATSS-aligned New Covenant Greek text'
    );
    const domStp = await dumpDomWithChrome(`${srv.baseUrl}/?ui=es&lang=stp&ref=MAT.7.10`);
    assert.ok(
      domStp.includes('batoop') && !domStp.includes('[G') && !domStp.includes('[H'),
      'Rendered DOM for stp MAT.7.10 must display SIL 2016 human text with batoop and zero brackets'
    );
  } finally {
    await srv.close();
  }
});

test('SLICE_EKO_V3UX_20_headless_chrome_reader_default_vs_studio_mode_boot', async () => {
  const srv = await startEphemeralWebServer();
  try {
    const readerDom = await dumpDomWithChrome(`${srv.baseUrl}/?ui=es&lang=es&ref=JHN.1.1`);
    assert.ok(
      readerDom.includes('data-intent="read"'),
      'Read intent must be the default surface intent on boot',
    );
    assert.ok(
      readerDom.includes('data-theme="light"') && readerDom.includes('data-font-family="serif"'),
      'Default Reader theme and serif typography attributes must project to DOM',
    );
    assert.ok(
      readerDom.includes('mostrador.css'),
      'External stylesheet mostrador.css must be linked in document',
    );
    assert.ok(
      readerDom.includes('Verbo') || readerDom.includes('principio'),
      'Default Reader viewport for JHN.1.1 must render John 1 text',
    );
    assert.ok(
      !readerDom.includes('id="printFirstStageRibbon"') &&
        readerDom.includes('id="btnOpenPrintEditionsSheet"'),
      'SLICE-EKO-HIG8-04: retired #printFirstStageRibbon must stay absent and single-owner #btnOpenPrintEditionsSheet present',
    );
    assert.doesNotMatch(
      readerDom,
      /<button[^>]*id="tabWorkEvangelios"[^>]*(?<!aria-)\bhidden\b/,
      'Evangelios V2 is now public: #tabWorkEvangelios must be visible on default es view',
    );
    const stpStageDom = await dumpDomWithChrome(`${srv.baseUrl}/?ui=es&lang=stp&ref=MAT.5.1`);
    assert.ok(
      stpStageDom.includes('id="btnOpenPrintEditionsSheet"') && stpStageDom.includes('MAT'),
      'stp (Tier 2) stage must render cleanly with single-owner print CTA',
    );

    const studioDom = await dumpDomWithChrome(`${srv.baseUrl}/?ui=es&lang=es&mode=studio&ref=ROM.8.28`);
    assert.ok(
      studioDom.includes('data-intent="study"'),
      '?mode=studio URL alias must boot directly into study intent',
    );
    assert.ok(
      studioDom.includes('id="btnOpenFieldWorkshopSheet"'),
      'Studio mode DOM must expose Studio inspector triggers',
    );
  } finally {
    await srv.close();
  }
});

test('SLICE_EKO_V3UX_20_headless_chrome_felices_27_plates_and_evangelios_unified_badge', async () => {
  const srv = await startEphemeralWebServer();
  try {
    const felicesDom = await dumpDomWithChrome(`${srv.baseUrl}/?work=felices&ui=es&lang=es&plate=24`);
    assert.match(
      felicesDom,
      /24\s*\/\s*27/,
      'Felices plate indicator must display 24 / 27 plates in Headless Chrome',
    );
    assert.ok(
      !felicesDom.includes('NaN / 27'),
      'Felices indicator must never render NaN / 27',
    );

    const evangeliosDom = await dumpDomWithChrome(`${srv.baseUrl}/?work=evangelios&ui=es&lang=es`);
    assert.doesNotMatch(
      evangeliosDom,
      /<button[^>]*id="tabWorkEvangelios"[^>]*(?<!aria-)\bhidden\b/,
      'Evangelios V2 public: #tabWorkEvangelios must be visible',
    );
    assert.match(
      evangeliosDom,
      /<body[^>]*data-active-work="evangelios"/,
      'Evangelios V2 public: ?work=evangelios must boot directly into evangelios',
    );
    assert.ok(
      evangeliosDom.includes('id="sovereignCorpusLangBtn"') && evangeliosDom.includes('id="evangeliosV2Host"'),
      'Evangelios V2 view must mount #evangeliosV2Host cleanly',
    );
    assert.equal(
      evangeliosDom.includes('id="evangeliosLangSelect"') || evangeliosDom.includes('id="evangeliosMainHeading"'),
      false,
      'Dead duplicate #evangeliosLangSelect and #evangeliosMainHeading must stay pruned from Evangelios V2 section',
    );
  } finally {
    await srv.close();
  }
});

test('SLICE_EKO_HIG4_15_headless_chrome_mobile_ribbon_box_and_studio_anti_race', async () => {
  const srv = await startEphemeralWebServer();
  let browser = null;
  try {
    browser = await launchHeadlessChromeCdp();
    const { cdp } = browser;
    await cdp.send('Emulation.setDeviceMetricsOverride', {
      width: 360,
      height: 740,
      deviceScaleFactor: 2,
      mobile: true,
    });
    const load1 = cdp.waitForEvent('Page.loadEventFired', () => true, 15000);
    await cdp.send('Page.navigate', { url: `${srv.baseUrl}/?ui=es&lang=es&ref=GEN.1.1` });
    await load1;
    let metrics = null;
    for (let i = 0; i < 40; i += 1) {
      metrics = await cdp.evaluate(`(() => {
        const btn = document.getElementById('btnOpenPrintEditionsSheet');
        const vp = document.getElementById('bibleVerseViewport');
        const v1 = vp?.querySelector('.mostrador-verse');
        if (!btn || !vp) return null;
        return {
          btnHeight: Math.round(btn.getBoundingClientRect().height),
          verseTopY: Math.round((v1 || vp).getBoundingClientRect().top),
          display: getComputedStyle(btn).display,
          hasLegacyRibbon: Boolean(document.getElementById('printFirstStageRibbon')),
        };
      })()`);
      if (metrics && metrics.btnHeight >= 44) break;
      await new Promise((r) => setTimeout(r, 80));
    }
    assert.ok(metrics && metrics.btnHeight >= 44 && !metrics.hasLegacyRibbon, `Expected mobile 360px #btnOpenPrintEditionsSheet height >= 44px without legacy ribbon, got ${JSON.stringify(metrics)}`);
    assert.ok(metrics.verseTopY <= 340, `Expected mobile 360px Verse 1 y_top <= 340px (INV-ERG-37 / Lagun 2014), got ${metrics.verseTopY}px`);
    assert.notEqual(metrics.display, 'none');

    const load2 = cdp.waitForEvent('Page.loadEventFired', () => true, 15000);
    await cdp.send('Page.navigate', { url: `${srv.baseUrl}/?ui=es&lang=es&mode=studio&ref=ROM.8.28` });
    await load2;
    await cdp.evaluate(`(() => {
      document.getElementById('btnOpenShareAndAuditSheet')?.click();
    })()`);
    await new Promise((r) => setTimeout(r, 600));
    const intentAfter = await cdp.evaluate(`document.body.getAttribute('data-intent')`);
    assert.equal(intentAfter, 'share', 'User click on 4. Compartir must never revert to 1. Estudiar under ?mode=studio');
  } finally {
    await browser?.close();
    await srv.close();
  }
});

test('SLICE_EKO_HIG6_15_dual_viewport_1440_and_360_parity', async () => {
  const srv = await startEphemeralWebServer();
  let browser = null;
  try {
    browser = await launchHeadlessChromeCdp();
    const { cdp } = browser;
    for (const vp of [
      { width: 1440, height: 900, mobile: false, scale: 1 },
      { width: 360, height: 740, mobile: true, scale: 2 },
    ]) {
      await cdp.send('Emulation.setDeviceMetricsOverride', {
        width: vp.width,
        height: vp.height,
        deviceScaleFactor: vp.scale,
        mobile: vp.mobile,
      });
      const loaded = cdp.waitForEvent('Page.loadEventFired', () => true, 15000);
      await cdp.send('Page.navigate', { url: `${srv.baseUrl}/?ui=es&lang=es&mode=studio&ref=ROM.1.16` });
      await loaded;
      await new Promise((r) => setTimeout(r, 450));
      const checkRes = await cdp.evaluate(`(async () => {
        document.getElementById('sovereignCorpusLangBtn')?.click();
        await new Promise((r) => setTimeout(r, 250));
        const host = document.getElementById('polyglotRecycledListHost');
        const badge = document.getElementById('polyglotWindowCountBadge');
        const hostRect = host?.getBoundingClientRect?.();
        const visibleOpts = host ? Array.from(host.querySelectorAll('[data-polyglot-row]:not([hidden])')) : [];
        const hasDupSpa = visibleOpts.some((el) => /\\(spa\\)/i.test(el.textContent || '') || el.getAttribute('data-corpus-lang') === 'es');
        document.getElementById('sovereignCorpusLangBtn')?.click();

        document.getElementById('btnOpenFieldWorkshopSheet')?.click();
        await new Promise((r) => setTimeout(r, 350));
        const kindOpt = document.querySelector('#improveKindSelect option[value="verse"]')?.textContent || '';
        const falseBuilding = document.body.innerText.includes('Compilando PDF en WASM');
        return {
          badgeText: badge?.textContent || '',
          hostOverflowX: host ? host.scrollWidth > host.clientWidth + 2 : false,
          hostH: hostRect ? Math.round(hostRect.height) : 0,
          hasDupSpa,
          kindOpt,
          falseBuilding,
        };
      })()`);
      assert.equal(checkRes.hasDupSpa, false, `No duplicate es/spa pill at ${vp.width}px`);
      assert.equal(checkRes.hostOverflowX, false, `No horizontal overflow in #polyglotRecycledListHost at ${vp.width}px`);
      assert.equal(checkRes.falseBuilding, false, `Must never show passive building text at ${vp.width}px`);
      assert.doesNotMatch(checkRes.kindOpt, /ROM\.1\.16\s*·\s*H\d+/i, `ROM.1.16 target must not use H... at ${vp.width}px: ${checkRes.kindOpt}`);

      const hig7Metrics = await cdp.evaluate(`(() => {
        const tabs = Array.from(document.querySelectorAll('#sovereignWorkActions > button'));
        const tabTops = tabs.map((b) => Math.round(b.getBoundingClientRect().top));
        const maxTabDeltaY = tabTops.length ? Math.max(...tabTops) - Math.min(...tabTops) : 0;
        const headerRect = document.getElementById('sovereignTopBar')?.getBoundingClientRect?.();
        const headerH = headerRect ? Math.round(headerRect.height) : 0;
        const rxPanel = document.getElementById('opticalReceiverRxPanel');
        const detailsLen = Array.from(document.querySelectorAll('details')).filter((d) => !d.closest('[hidden]')).length;
        return { maxTabDeltaY, headerH, rxHidden: rxPanel ? rxPanel.hidden : true, detailsLen };
      })()`);
      assert.ok(hig7Metrics.maxTabDeltaY <= 4, `Header action buttons must stay on 1 line at ${vp.width}px, deltaY=${hig7Metrics.maxTabDeltaY}`);
      if (vp.width >= 1024) {
        assert.ok(hig7Metrics.headerH <= 64, `Desktop header height (${hig7Metrics.headerH}px) must stay compact <= 64px`);
      }
      assert.equal(hig7Metrics.rxHidden, true, `opticalReceiverRxPanel must stay hidden in TX at ${vp.width}px`);
      assert.ok(hig7Metrics.detailsLen <= 18, `Live <details> (${hig7Metrics.detailsLen}) must stay <= 18 at ${vp.width}px`);
    }
  } finally {
    await browser?.close();
    await srv.close();
  }
});
}
