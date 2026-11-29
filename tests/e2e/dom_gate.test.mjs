// tests/e2e/dom_gate.test.mjs — Suite E2E sobre Motor Real Chrome Headless

import assert from 'node:assert/strict';
import test from 'node:test';
import { dumpDomWithChrome, startEphemeralWebServer } from './dom_gate.mjs';
import { launchHeadlessChromeCdp } from './cdp_client_minimal.mjs';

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
  const { buildCssPagedMediaPrintHtml, resolveSameOriginFontAndPdfCascade } = await import(
    '../../web/mostrador/bimodal_tanda_print.js'
  );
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
    assert.match(
      readerDom,
      /<button[^>]*id="tabWorkEvangelios"[^>]*\bhidden\b/,
      'R11 intentional draft gate: #tabWorkEvangelios must stay hidden on default es view',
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

    const publicDegradedDom = await dumpDomWithChrome(`${srv.baseUrl}/?work=evangelios&week=s01&ui=es&lang=es`);
    assert.match(
      publicDegradedDom,
      /<button[^>]*id="tabWorkEvangelios"[^>]*\bhidden\b/,
      'R11 intentional draft gate: public chrome must keep #tabWorkEvangelios hidden',
    );
    assert.match(
      publicDegradedDom,
      /<body[^>]*data-active-work="biblia"/,
      'R11 intentional draft gate: ?work=evangelios without ?preview=1 must degrade cleanly to biblia',
    );

    const evangeliosDom = await dumpDomWithChrome(`${srv.baseUrl}/?work=evangelios&preview=1&ui=es&lang=es`);
    assert.ok(
      evangeliosDom.includes('id="sovereignCorpusLangBtn"') && !evangeliosDom.includes('id="evangeliosGlobalLangBadge"'),
      'Evangelios view must rely on unified #sovereignCorpusLangBtn without duplicate badge',
    );
    assert.ok(
      evangeliosDom.includes('id="evangeliosDraftPreviewBadge"') &&
        !/<span[^>]*id="evangeliosDraftPreviewBadge"[^>]*\bhidden\b/.test(evangeliosDom),
      'R11: preview=1 mode must display discrete #evangeliosDraftPreviewBadge',
    );
    assert.match(
      evangeliosDom,
      /<select[^>]*id="evangeliosLangSelect"[^>]*\bhidden\b/,
      'Legacy duplicate Evangelios <select> must stay hidden in favor of global corpus pill',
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
        const tabs = Array.from(document.querySelectorAll('#bibleProgressiveSheetDoors > button'));
        const tabTops = tabs.map((b) => Math.round(b.getBoundingClientRect().top));
        const maxTabDeltaY = tabTops.length ? Math.max(...tabTops) - Math.min(...tabTops) : 0;
        const rxPanel = document.getElementById('opticalReceiverRxPanel');
        const detailsLen = Array.from(document.querySelectorAll('details')).filter((d) => !d.closest('[hidden]')).length;
        return { maxTabDeltaY, rxHidden: rxPanel ? rxPanel.hidden : true, detailsLen };
      })()`);
      assert.ok(hig7Metrics.maxTabDeltaY <= 4, `Inspector 4 tabs must stay on 1 line at ${vp.width}px, deltaY=${hig7Metrics.maxTabDeltaY}`);
      assert.equal(hig7Metrics.rxHidden, true, `opticalReceiverRxPanel must stay hidden in TX at ${vp.width}px`);
      assert.ok(hig7Metrics.detailsLen <= 18, `Live <details> (${hig7Metrics.detailsLen}) must stay <= 18 at ${vp.width}px`);
    }
  } finally {
    await browser?.close();
    await srv.close();
  }
});
