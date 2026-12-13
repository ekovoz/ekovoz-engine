// tests/e2e/cdp_real_browser.test.mjs — Suite Interactiva Chrome Headless vía CDP Nativo (0 npm, SLICE-EKO-V2LEB-10)
import assert from "node:assert/strict";
import test from "node:test";
import { launchHeadlessChromeCdp } from "./cdp_client_minimal.mjs";
import { startEphemeralWebServer } from "./dom_gate.mjs";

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
      const ws = await import("/mostrador/drawer_workshop.js");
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
      const cleanOverlayPass = ws.resolveVerseWithOverlay(ctrl.state, "es", "ROM.1.16", oldText);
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

    const contourClick = await cdp.evaluate(`(async () => {
      document.getElementById("btnOpenPrintEditionsSheet")?.click();
      await new Promise((r) => setTimeout(r, 350));
      document.getElementById("btnPrintSubtabImposition")?.click();
      await new Promise((r) => setTimeout(r, 350));
      const det = document.getElementById("printTypologyDetails");
      if (det) det.open = true;
      const btn = document.getElementById("btnRenderPrintContourPreview");
      if (!btn) return { hasBtn: false, hasVectorOutput: false };
      btn.click();
      const deadline = Date.now() + 8000;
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
    assert.equal(contourClick.hasBtn, true, "#btnRenderPrintContourPreview must exist in Print Paso 2");
    assert.equal(contourClick.hasVectorOutput, true, "Clicking #btnRenderPrintContourPreview must render vector contour preview: " + JSON.stringify(contourClick));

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
      if (subPath !== "/pdf/ar/") {
        assert.ok(metrics.cowan <= 6.5, `${subPath} initial visible Cowan ${metrics.cowan} exceeded <= 6.5 (${JSON.stringify(metrics)})`);
      } else {
        assert.equal(metrics.dir, "rtl", "/pdf/ar/ must maintain dir=rtl");
      }
      if (subPath === "/datos/") {
        assert.equal(metrics.datosSelfLinks, 0, "/datos/ must have 0 self-links toward datos/");
      }
      assert.ok(metrics.sw <= metrics.iw + 1, `${subPath} overflowed horizontally: ${metrics.sw} > ${metrics.iw}`);
    }
  } finally {
    await browser?.close();
    await srv.close();
  }
});
