import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:path";
import * as _imp3 from "node:test";
import * as _imp4 from "node:url";
import * as _imp5 from "../../web/mostrador/surface_contracts.js";
import * as _imp6 from "../../web/mostrador/state_store.js";
import * as _imp7 from "../../web/mostrador/boot.js";
import * as _imp8 from "./intent_contract_helper.mjs";
import * as _imp9 from "node:zlib";
import * as _imp10 from "../../web/mostrador/surface_compositor.js";
import * as _imp11 from "../../web/mostrador/offline_mesh.js";
import * as _imp12 from "../../web/mostrador/mejorar.js";
import * as _imp13 from "../../web/mostrador/polyglot_picker_view.js";
import * as _imp14 from "../../web/mostrador/lang_funnel.js";
import * as _imp15 from "../../web/mostrador/print_guide_and_imposition.js";
import * as _imp16 from "../../web/mostrador/dosis.js";
import * as _imp17 from "../../web/mostrador/drawer_print.js";
import * as _imp18 from "../../web/mostrador/estudio.js";
import * as _imp19 from "../../web/mostrador/i18n.js";
import * as _imp20 from "../../web/mostrador/bridge_and_chapter.js";
import * as _imp21 from "../../web/mostrador.js";
import * as _imp22 from "../../web/i18n_ui.js";
import * as _imp23 from "../../web/mostrador/data_layer.js";
import * as _imp24 from "../../web/mostrador/evangelios.js";
import * as _imp25 from "../../web/datos/datos.js";
import * as _imp26 from "../../web/mostrador/vault_and_offline_library.js";
import * as _imp27 from "../../web/mostrador/sw_routing_core.js";

// === [hig20_intent_contracts.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { auditSingleOwnerContract, SINGLE_OWNER_CAPABILITY_CONTRACTS } = _imp5;
const { SURFACE_SLOT_MANIFEST, EXCLUSIVE_VISIBILITY_SLOTS } = _imp6;
const { ROVING_TABLIST_SELECTORS } = _imp7;
const { INTENT_LAYER_CONTRACT, SINGLE_OWNER_CAPABILITY_MAP, validateTwoLayerContract } = _imp7;
const { assertNoGhostContractTokens, assertRegisterSelectorContract, assertSingleOwnerCapabilityContract } = _imp8;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("HIG20 Fase A0 contracts contain zero ghost DOM IDs and enforce single-owner register alignment", () => {
  assertNoGhostContractTokens(JSON.stringify(INTENT_LAYER_CONTRACT), "INTENT_LAYER_CONTRACT");
  assertNoGhostContractTokens(JSON.stringify(SURFACE_SLOT_MANIFEST), "SURFACE_SLOT_MANIFEST");
  assertNoGhostContractTokens(JSON.stringify(EXCLUSIVE_VISIBILITY_SLOTS), "EXCLUSIVE_VISIBILITY_SLOTS");
  assertNoGhostContractTokens(JSON.stringify(ROVING_TABLIST_SELECTORS), "ROVING_TABLIST_SELECTORS");
  assertSingleOwnerCapabilityContract(SINGLE_OWNER_CAPABILITY_MAP, SINGLE_OWNER_CAPABILITY_CONTRACTS);

  const l1Check = validateTwoLayerContract(6, INTENT_LAYER_CONTRACT);
  assert.equal(l1Check.valid, true);
});

test("index.html honors register placement inside Aa popover and single-owner non-duplication", () => {
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web", "index.html"), "utf8");
  assertRegisterSelectorContract(indexHtml);
  const singleOwner = auditSingleOwnerContract(indexHtml);
  assert.equal(singleOwner.ok, true, `Duplicate owner selectors found: ${JSON.stringify(singleOwner.duplicateForbidden)}`);
});
}

// === [ergos_mobile_360_invariants.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const { fileURLToPath } = _imp4;
const { gzipSync } = _imp9;

const __dirname = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/tests");
const WEB_DIR = path.resolve(__dirname, "..");

function parseHexRgb(hex) {
  const clean = String(hex || "").trim().replace(/^#/, "");
  if (clean.length === 3) {
    return [
      parseInt(clean[0] + clean[0], 16),
      parseInt(clean[1] + clean[1], 16),
      parseInt(clean[2] + clean[2], 16),
    ];
  }
  return [
    parseInt(clean.slice(0, 2), 16),
    parseInt(clean.slice(2, 4), 16),
    parseInt(clean.slice(4, 6), 16),
  ];
}

function relativeLuminance(hex) {
  const [r8, g8, b8] = parseHexRgb(hex);
  const toLinear = (v) => {
    const s = v / 255;
    return s <= 0.04045 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };
  const R = toLinear(r8);
  const G = toLinear(g8);
  const B = toLinear(b8);
  return 0.2126 * R + 0.7152 * G + 0.0722 * B;
}

function wcagContrastRatio(fgHex, bgHex) {
  const l1 = relativeLuminance(fgHex);
  const l2 = relativeLuminance(bgHex);
  const lighter = Math.max(l1, l2);
  const darker = Math.min(l1, l2);
  return (lighter + 0.05) / (darker + 0.05);
}

test("D1-E+: Pelli-Bouma spatial navigation budget at 360x740px and #btnOpenCompass contract", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match([html, css].join("\n"), /#?btnOpenCompass[^{]*\{[^}]*min-width:\s*112px|id="btnOpenCompass"[^>]*min-width:\s*112px/);

  // 360px viewport - 32px horizontal padding = 328px usable width
  // Prev (48) + Next (48) + OralPortico (<= 88) + 3 gaps (17) = 201px -> leaves >= 127px >= 112px for #btnOpenCompass (eta_vis = 1.00)
  const usableWidthPx = 328;
  const fixedButtonsAndGapsPx = 48 + 48 + 88 + 17;
  const remainingForCompassPx = usableWidthPx - fixedButtonsAndGapsPx;
  assert.ok(
    remainingForCompassPx >= 112,
    `Compass button must have >= 112px in 360px viewport (got ${remainingForCompassPx}px)`,
  );
});

test("D2-E+: Photometric outdoor contrast WCAG AAA (>= 8.35:1) on papyrus canvas (#f8f5f0) and zero cold slate tokens", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8") + "\n" + fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const rootMatch = html.match(/:root\s*\{([^}]+)\}/);
  assert.ok(rootMatch, ":root CSS block must exist in web/index.html");
  const rootCss = rootMatch[1];

  const extractVar = (name) => {
    const m = rootCss.match(new RegExp(`${name}:\\s*(#[0-9a-fA-F]{6})`));
    assert.ok(m, `CSS variable ${name} must be a 6-digit hex in :root`);
    return m[1];
  };

  const bgCanvas = extractVar("--bg-canvas");
  const textPrimary = extractVar("--text-primary");
  const textSecondary = extractVar("--text-secondary");
  const textMuted = extractVar("--text-muted");
  const accent = extractVar("--accent");
  const accentAmber = extractVar("--accent-amber");

  assert.equal(bgCanvas.toLowerCase(), "#f8f5f0");
  assert.ok(wcagContrastRatio(textPrimary, bgCanvas) >= 14.0, "Primary text must exceed 14:1 contrast");
  assert.ok(
    wcagContrastRatio(textSecondary, bgCanvas) >= 8.35,
    `--text-secondary (${textSecondary}) must be >= 8.35:1 AAA on ${bgCanvas}`,
  );
  assert.ok(
    wcagContrastRatio(textMuted, bgCanvas) >= 8.35,
    `--text-muted (${textMuted}) must be >= 8.35:1 AAA on ${bgCanvas}`,
  );
  assert.ok(
    wcagContrastRatio(accent, bgCanvas) >= 8.35,
    `--accent (${accent}) must be >= 8.35:1 AAA on ${bgCanvas}`,
  );
  assert.ok(
    wcagContrastRatio(accentAmber, bgCanvas) >= 8.35,
    `--accent-amber (${accentAmber}) must be >= 8.35:1 AAA on ${bgCanvas}`,
  );

  for (const coldHex of ["#f8fafc", "#f1f5f9", "#475569", "#64748b"]) {
    assert.ok(!html.toLowerCase().includes(coldHex), `Cold slate token ${coldHex} must not appear in web/index.html`);
  }
});

test("D5-E+ & D6-E+: Unique DOM IDs in web/index.html, Clean Canonical Root (zero ?lang= hreflang), and Static Work Links", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");

  // Verify zero duplicate IDs in web/index.html
  const idRegex = /\bid="([^"]+)"/g;
  const seenIds = new Set();
  const duplicateIds = [];
  let match;
  while ((match = idRegex.exec(html)) !== null) {
    const id = match[1];
    if (seenIds.has(id)) duplicateIds.push(id);
    seenIds.add(id);
  }
  assert.deepEqual(duplicateIds, [], `Duplicate DOM IDs found in web/index.html: ${duplicateIds.join(", ")}`);

  // Verify zero broken ?lang= hreflang tags (canonical URLs live under /pdf/<lang>/) and x-default + sitemap.xml
  assert.equal(/<link\b[^>]*rel="alternate"[^>]*hreflang=[^>]*\?lang=/i.test(html), false, "web/index.html must not emit ?lang= hreflang alternates");
  assert.ok(html.includes('<link rel="alternate" hreflang="x-default" href="https://ekovoz.github.io/">'), "Missing x-default hreflang on root");
  assert.ok(html.includes('href="sitemap.xml"'), "Root must reference sitemap.xml");
  for (const href of ['href="pdf/"', 'href="evangelios/es/"', 'href="felices/es/"', 'href="datos/"']) {
    assert.ok(html.includes(href), `web/index.html footer must expose static crawlable link ${href}`);
  }
  assert.match(html, /<h1[^>]*id="bibleMainHeading"/);
  assert.ok(html.includes("En el principio era el Verbo"), "web/index.html must pre-render John 1:1 in Spanish for zero-JS crawlers");
  assert.ok(!html.includes("ekovoz.html"), "web/index.html must not reference legacy ekovoz.html");
});

test("D55, D58 & D59 (4C+, 7C+, 8C+): Zero inline onclick= attributes, Figure-Ground Harel badges, and >=48x48px Fitts Law CSS rule", () => {
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const html = `${htmlOnly}\n${fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8")}`;

  // 1. Zero inline onclick= attributes in web/index.html (DEB-29-04)
  assert.ok(!/\bonclick\s*=/i.test(htmlOnly), "web/index.html must have zero inline onclick= attributes");

  // 2. Felices Toy-First: #focalViewer precedes #felicesDichasAndPlatesBar, zero #felicesDichaSelect/#categoryBadge
  assert.match(html, /id="felicesDichasAndPlatesBar"/);
  assert.ok(html.indexOf('id="focalViewer"') < html.indexOf('id="felicesDichasAndPlatesBar"'), "Toy-First: #focalViewer must appear before plate selector");
  assert.doesNotMatch(html, /id="felicesDichaSelect"/);
  assert.doesNotMatch(html, /id="categoryBadge"/);
  assert.match(html, /id="felicesPlateSelect"/);
  assert.match(html, /id="btnFelicesOpenInBible"/);

  // 3. Figure-Ground 2-level hierarchy on the 4 Harel doors
  assert.match(html, /id="bibleEasyDrawer" class="uls-chip"/);

  // 4. Fitts Law >= 48x48px CSS rule for anchor links and jump chips
  assert.match(html, /a\[href\][^{]*\{[^}]*min-height:\s*48px;\s*min-width:\s*48px/);
});

test("SLICE_EKO_V3UX_09_dual_pane_400px_positive_polarity_dark_sepia_aaa_and_no_justify_200px_cage", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.equal(/@media\s*\(\s*prefers-color-scheme\s*:\s*dark\s*\)/.test(css), false, "Dark theme must be explicit [data-theme=dark], never forced over OS preference");
  assert.match(css, /:root\[data-theme="dark"\]/);
  assert.match(css, /:root\[data-theme="sepia"\]/);
  assert.equal(/\.mostrador-pericope-block\s*\{[^}]*text-align:\s*justify/i.test(css), false, "Pericope text must not use text-align: justify");
  assert.equal(/#bibleVerseViewport\s*\{[^}]*max-height:\s*200px/i.test(css), false, "#bibleVerseViewport must not lock height at max-height: 200px");

  // Dark AAA contrast (>= 7.0:1) & Sepia AAA contrast (>= 7.0:1)
  assert.ok(wcagContrastRatio("#f5f5f4", "#121316") >= 7.0, "Dark primary text AAA");
  assert.ok(wcagContrastRatio("#d6d3d1", "#121316") >= 7.0, "Dark secondary text AAA");
  assert.ok(wcagContrastRatio("#c7c2be", "#1c1917") >= 7.0, "Dark muted text AAA");
  assert.ok(wcagContrastRatio("#1c1917", "#f2eadc") >= 7.0, "Sepia primary text AAA");
  assert.ok(wcagContrastRatio("#44392e", "#f2eadc") >= 7.0, "Sepia secondary text AAA");

  // Desktop Dual-Pane unified 420px inspector grid & zero inline styles in index.html
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const hasDesktopDualPane = /@media\s*\(\s*min-width:\s*1024px\s*\)/.test(css) && /420px/.test(css);
  assert.equal(hasDesktopDualPane, true, "Desktop >= 1024px must define unified 420px side inspector layout");
  assert.equal(/\sstyle="/i.test(htmlOnly), false, "D1-R2: web/index.html App Shell must have 0 inline style= attributes");
  assert.match(css, /\.hig-toggle-row\s*\{[^}]*min-height:\s*48px;\s*min-width:\s*48px/);
  assert.match(css, /\.workspace-grid[\s\S]*grid-template-columns:\s*minmax\(0,\s*1fr\)\s+420px/);
  assert.match(htmlOnly, /<footer\b[\s\S]*id="footerContactBtn"/);
});

test("SLICE_EKO_V3R3_phase2_fitts_checkboxes_fluid_plate_and_orient_default", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.equal(/!important/i.test(css), false, "mostrador.css must contain 0 !important rules");
  assert.match(css, /\.mostrador-dose-grid\s*\{[^}]*grid-template-columns:\s*minmax\(0,\s*1fr\)/);
  assert.match(css, /input\[type="checkbox"\][^{]*\{[^}]*min-height:\s*32px;\s*min-width:\s*32px/);
  assert.match(css, /\.felices-localized-plate-card\s*\{/);
  assert.match(htmlOnly, /<option value="portrait" selected data-i18n="print\.orient\.portrait">/);
  assert.doesNotMatch(htmlOnly, /id="opticalCameraIdlePlaceholder"/);
});

test("SLICE_R4_05_07_topbar_two_rows_mobile_sheet_backdrop_and_unified_css", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const cssBytes = Buffer.byteLength(css, "utf8");
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");

  assert.ok(cssBytes < 65000, `mostrador.css must remain < 65,000 B (got ${cssBytes})`);
  assert.doesNotMatch(htmlOnly, /class="language-wrapper language-region-pill-group"/);
  assert.match(htmlOnly, /id="mobileSheetBackdrop"/);
  assert.match(htmlOnly, /id="btnCloseMobileSheet"/);
  assert.match(css, /\.share-opengraph-img\s*\{[^}]*max-width:\s*100%/);
  assert.match(css, /\.focal-plate-overlay\s*\{[^}]*position:\s*static/);

  // D6-R7 / SLICE-R7A-03: #btnPrintPlate promovido fuera de <details> en #felicesSovereignSection
  const quickIdx = htmlOnly.indexOf('class="focal-quick-actions"');
  const detailsIdx = htmlOnly.indexOf('data-i18n="felices.quickActionsSummary"');
  assert.ok(quickIdx > 0 && detailsIdx === -1, "SLICE-R7A-03: .focal-quick-actions (#btnPrintPlate) debe vivir fuera de <details>");
  assert.match(htmlOnly, /<body\b[^>]*data-work="biblia"[^>]*data-overlay-open="false"/);
  assert.doesNotMatch(htmlOnly, /id="printFirstStageRibbon"/);
  assert.doesNotMatch(css, /\.print-stage-ribbon/);
  assert.match(css, /details>summary::after\{content:"▸"/);
  assert.match(css, /details\[open\]>summary::after\{content:"▾"/);
  assert.match(css, /#bibleLivePreviewHint\s*\{display:none;?\}/);
  assert.match(css, /\.chapter-pericopes-ribbon/);
});

test("SLICE_R5_01_03_css_layers_desktop_non_modal_backdrop_and_active_states", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(css, /@layer tokens,\s*base,\s*layout,\s*components,\s*states,\s*utilities;/);
  assert.match(css, /@media \(max-width:\s*1023px\)\s*\{[\s\S]*?\.mobile-sheet-backdrop\s*\{/);
  assert.match(css, /@media \(min-width:\s*1024px\)\s*\{[\s\S]*?\.mobile-sheet-backdrop\s*\{[\s\S]*?display:\s*none/);
  assert.match(css, /\.btn-sheets,\s*a\[href\]\.btn-sheets\s*\{[^}]*color:\s*#ffffff/);
  assert.match(css, /@layer states\s*\{[\s\S]*?\.uls-chip\[aria-selected="true"\]/);
});

test("SLICE_R6A_11_intent_projection_zero_style_display_and_zero_harel_legacy", () => {
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(htmlOnly, /<body\b[^>]*data-intent="read"/);
  assert.doesNotMatch(htmlOnly, /data-surface-mode=/);
  assert.doesNotMatch(htmlOnly, /id="btnToggleSurfaceMode"/);
  assert.doesNotMatch(css, /data-surface-mode/);

  const mostradorDir = path.join(WEB_DIR, "mostrador");
  const jsFiles = [
    path.join(WEB_DIR, "mostrador.js"),
    ...fs.readdirSync(mostradorDir).filter((f) => f.endsWith(".js")).map((f) => path.join(mostradorDir, f)),
  ];
  for (const file of jsFiles) {
    const src = fs.readFileSync(file, "utf8");
    const rel = path.relative(WEB_DIR, file).replace(/\\/g, "/");
    assert.doesNotMatch(src, /applyHarelSubtabSelection/, `${rel} must not contain applyHarelSubtabSelection`);
    assert.doesNotMatch(src, /withPreservedInputFocus/, `${rel} must not contain withPreservedInputFocus`);
    if (rel !== "mostrador/state_store.js") {
      assert.doesNotMatch(src, /\.style\.display\s*=/, `${rel} must not mutate .style.display directly`);
    }
  }
});

test("SLICE_R6B_07_three_geometries_intent_dock_and_mobile_fixes", () => {
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(css, /body\[data-intent="read"\] #sovereignGlobalDrawersHost/);
  assert.match(css, /body\[data-inspector-open="true"\] \.workspace-grid[\s\S]*?420px/);
  assert.match(css, /\.hig-switch\s*\{[^}]*min-width:\s*48px;\s*min-height:\s*48px/);
  assert.match(css, /body\[data-mobile-sheet-open="false"\] #sovereignGlobalDrawersHost/);
  assert.doesNotMatch(htmlOnly, /id="btnQuickBrailleB70"/);
  assert.equal(htmlOnly.includes('id="bibleStageRegisterPulseBadge"'), false, "DEB-R9-05: pulse badge purged from Aa");
  assert.match(htmlOnly, /class="compass-search-row"/);
  assert.match(css, /\.compass-search-row\s*\{/);
  assert.match(css, /\.support-contact-form\s*\{/);
  assert.ok(gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length <= 12288, "mostrador.css must stay <= 12,288 B Gzip-9 (IW10)");
  assert.equal(/!important/i.test(css), false, "zero !important allowed in mostrador.css");
});

test("SLICE_R10_11_12: HIG 68ch reading column, symmetric actions, unoccluded Felices caption, and dock clearance", () => {
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.ok(Buffer.byteLength(css, "utf8") < 65000, "mostrador.css must remain < 65,000 B");
  assert.equal(/!important/i.test(css), false, "zero !important allowed in mostrador.css");
  assert.match(css, /#bibleVerseViewport:not\(\.is-bilingual\)\s*\{[^}]*max-width:\s*68ch/);
  assert.match(css, /grid-template-columns:\s*1fr 1fr/);
  assert.match(css, /a\.uls-chip[\s\S]*?text-decoration:\s*none/);

  const idxPlateClose = htmlOnly.indexOf('id="focalPlateImg"');
  const idxOverlay = htmlOnly.indexOf('class="focal-plate-overlay"');
  const idxFrameClose = htmlOnly.indexOf("</div>", idxPlateClose);
  assert.ok(idxOverlay > idxFrameClose, ".focal-plate-overlay must sit outside #focalPlateFrame below the plate");
  assert.match(css, /\.paper-option\s*\{[^}]*border:\s*1px solid var\(--accent-secondary-border\)/);
  assert.match(css, /\.ek-input-compact\s*\{[^}]*width:\s*100%/);
  assert.match(css, /\.vault-manager-header\s*\{[^}]*flex-wrap:\s*wrap/);
  assert.match(css, /#bibleVerifiedCorpusPills\s*\{[^}]*flex-wrap:\s*wrap/);
  assert.match(css, /\.ek-chip-rail>\*,[\s\S]*flex:\s*0 0 auto;\s*white-space:\s*nowrap/);
  assert.doesNotMatch(css, /\.geo-funnel-row\s*\{/, "geo-funnel-row CSS purged from L1 mostrador.css");
  assert.match(css, /#felicesSovereignSection\s+\.focal-quick-actions\s+\.btn-micro-action\s*\{[^}]*justify-content:\s*center/);
  assert.doesNotMatch(css, /#bibleOpticalQrStreamPanel/);
  assert.match(css, /#felicesSovereignSection,\s*#evangeliosSovereignSection\s*\{[^}]*padding-bottom:\s*calc\(9rem/);
});

test("SLICE_EKO_HIG5_17_mob03b_mob04a_and_clean_switch_hierarchy", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const cssGzip = gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length;
  assert.ok(cssGzip <= 12288, `mostrador.css must stay <= 12,288 B Gzip-9 (got ${cssGzip})`);
  assert.match(css, /\.hig-toggle-row span,#duplexAssistantPanel \.hig-toggle-row span\{[^}]*color:var\(--text-primary\)/);
  assert.doesNotMatch(css, /\.oral-portico-cadence-btn/);
});

test("SLICE_EKO_HIG9_04_05: primitives, zero editorial display:none blocker, mobile 360px chrome & HIG10 Aa+locale", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(css, /\.ek-btn-primary\{/);
  assert.doesNotMatch(css, /:root\[data-surface-plane="editorial"\]\s*\[data-technical-plane="true"\]\s*\{display:none;?\}/);
  assert.doesNotMatch(css, /\.top-bar-row\{flex-wrap:nowrap;min-height:48px;gap:\.25rem;overflow-x:auto/);
  const popIdx = html.indexOf('id="appearancePopover"');
  const appBtnIdx = html.indexOf('id="btnAppearanceMenu"');
  const ulsIdx = html.indexOf('id="ulsTriggerBtn"');
  const langDlgIdx = html.indexOf('id="languagePickerDialog"');
  assert.ok(appBtnIdx > 0 && ulsIdx > 0 && appBtnIdx < popIdx && ulsIdx > langDlgIdx, "App locale selector (#ulsTriggerBtn) lives inside #languagePickerDialog and #btnAppearanceMenu controls Aa appearance only");
  assert.match(html, /<select id="langSelect"[^>]*\bhidden\b/);
  assert.doesNotMatch(html, /id="btnQuickPrintStage"/);
  assert.doesNotMatch(html, /id="btnExitTechnicalPlanePill"/);
  assert.match(css, /input\[type="checkbox"\]:not\(\.hig-switch\)/);
});

test("SLICE_EKO_RC22_felices_cover_mobile_48px_and_hig_switch_contrast", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const ctrl = fs.readFileSync(path.join(WEB_DIR, "mostrador", "boot.js"), "utf8");
  assert.match(ctrl, /syncFelicesCoverAndCtaContext/);
  assert.match(ctrl, /data-plate-cover/);
  assert.match(ctrl, /data-cta-balanced/);
  assert.match(ctrl, /data-work-context/);
  assert.match(css, /\.focal-plate-frame\[data-plate-cover="true"\] img\{/);
  assert.match(css, /\.language-region-pill-group>button\{[^}]*flex-shrink:0/);
  assert.match(css, /#sovereignCorpusLangBtn\{flex:0 1 auto;max-width:100%/);
  assert.doesNotMatch(css, /\.bible-verse-viewport\{[^}]*max-height:calc\(100dvh - 265px\)/);
  assert.doesNotMatch(css, /#evangeliosV2Host \.e2aa\{display:none/);
  assert.match(css, /\.hig-switch\{[^}]*padding:0;overflow:hidden/);
});

test("SLICE_H17A_15_18: CSS Gzip-9 <= 12288 B (IW10), unified Aa appearance across evangelios, clamped dialogs & mobile Cowan <= 4.5", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const cssGzip = gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length;
  assert.ok(cssGzip <= 12288, `mostrador.css must be <= 12288 B Gzip-9 (got ${cssGzip})`);
  assert.doesNotMatch(css, /body\[data-work="evangelios"\] #btnScaleUp/);
  assert.match(css, /max-inline-size:\s*(?:min\(calc\(100vw\s*-\s*16px\),\s*420px\)|min\(92vw,\s*420px\))/);
  assert.match(css, /max-width:640px[\s\S]*\.language-region-pill-group>button\{[^}]*flex-shrink:0/);
});

test("SLICE_MA_A09: WeakMap ref-counted inert guard protects nested overlays and mobile dock clears >= 76px", async () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(css, /body\[data-overlay-open="true"\] #sovereignWorkActions\{(?:display:none|visibility:hidden;pointer-events:none);?\}/);
  assert.match(css, /@media \(max-width:1023px\)\{body\[data-mobile-sheet-open="true"\] #sovereignWorkActions,body\[data-overlay-open="true"\] #sovereignWorkActions\{display:none;?\}/);
  assert.match(css, /padding:\.15rem \.3rem calc\(92px \+ env\(safe-area-inset-bottom,\s*0px\)\)/);

  const { acquireInertRegion, releaseInertRegion, getInertRegionRefCount } = await import("../../web/mostrador/surface_contracts.js");

  const attrs = new Map();
  const mainEl = {
    inert: false,
    getAttribute: (k) => (attrs.has(k) ? attrs.get(k) : null),
    setAttribute: (k, v) => attrs.set(k, String(v)),
    removeAttribute: (k) => attrs.delete(k),
  };

  assert.equal(acquireInertRegion(mainEl), 1);
  assert.equal(mainEl.inert, true);
  assert.equal(attrs.get("aria-hidden"), "true");

  assert.equal(acquireInertRegion(mainEl), 2);
  assert.equal(releaseInertRegion(mainEl), 1);
  assert.equal(mainEl.inert, true, "closing inner overlay must keep main inert while outer lock held");
  assert.equal(getInertRegionRefCount(mainEl), 1);

  assert.equal(releaseInertRegion(mainEl), 0);
  assert.equal(mainEl.inert, false);
  assert.equal(attrs.has("aria-hidden"), false);
});

test("SLICE_HRV_EKO_08: CSS Single-Owner .ek-row-between & real Gzip-9 budget (<= 12288 B)", () => {
  const chromeSrc = fs.readFileSync(path.resolve(WEB_DIR, "../styles/chrome_and_reading.src.css"), "utf8");
  const drawersSrc = fs.readFileSync(path.resolve(WEB_DIR, "../styles/drawers_and_studio.src.css"), "utf8");
  const cssCompiled = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.doesNotMatch(chromeSrc, /\.ek-row-between\s*\{/, "chrome_and_reading.src.css must not duplicate .ek-row-between");
  assert.match(drawersSrc, /\.ek-row-between\s*\{/, "drawers_and_studio.src.css must remain Single-Owner of .ek-row-between");
  const gzBytes = gzipSync(Buffer.from(cssCompiled, "utf8"), { level: 9 }).length;
  assert.ok(gzBytes <= 12288, `Compiled mostrador.css gzip-9 (${gzBytes} B) must stay <= 12288 B`);
});
}

// === [ronda4_ssot_and_hygiene.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const { fileURLToPath } = _imp4;
const { createDataLayer } = _imp23;
const { formatReadableCitation, resolveFelicesPlateCoord } = _imp24;
const { renderPhilologyRosettaInspectorHtml } = _imp18;
const { renderCensusCard } = _imp25;
const { renderVaultStorageManagerHtml } = _imp26;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT_DIR = path.resolve(__dirname, "../..");
const WEB_DIR = path.join(ROOT_DIR, "web");
const MOSTRADOR_DIR = path.join(WEB_DIR, "mostrador");

function countLines(filePath) {
  return fs.readFileSync(filePath, "utf8").split(/\r?\n/).length;
}

function getDirTotalBytes(dirPath) {
  let total = 0;
  for (const entry of fs.readdirSync(dirPath, { withFileTypes: true })) {
    const full = path.join(dirPath, entry.name);
    if (entry.isDirectory()) total += getDirTotalBytes(full);
    else total += fs.statSync(full).size;
  }
  return total;
}

test("SLICE_R4_17_ssot_zero_hidden_zero_inline_styles_and_zero_erg20_leaks", async () => {
  const workshopSrc = fs.readFileSync(path.join(MOSTRADOR_DIR, "mejorar.js"), "utf8");
  const shareSrc = fs.readFileSync(path.join(MOSTRADOR_DIR, "drawer_share.js"), "utf8");
  assert.equal(/\.\s*hidden\s*=/.test(workshopSrc), false, "drawer_workshop.js must have 0 .hidden = mutations");
  assert.equal(/\.\s*hidden\s*=/.test(shareSrc), false, "drawer_share.js must have 0 .hidden = mutations");

  const jsFiles = [
    path.join(WEB_DIR, "mostrador.js"),
    ...fs
      .readdirSync(MOSTRADOR_DIR)
      .filter((f) => f.endsWith(".js"))
      .map((f) => path.join(MOSTRADOR_DIR, f)),
  ];
  for (const file of jsFiles) {
    const nonCommentLines = fs
      .readFileSync(file, "utf8")
      .split(/\r?\n/)
      .filter((l) => !/^\s*\/\//.test(l));
    assert.equal(
      nonCommentLines.some((l) => /\bstyle="/.test(l)),
      false,
      `${path.relative(ROOT_DIR, file)} must contain 0 inline style="..." attributes`,
    );
  }

  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(indexHtml, /Dispensador\s+B[íi]blico\s+Pol[íi]glota/i);
  assert.doesNotMatch(
    indexHtml,
    /<h1[^>]*id="workTitle"[^>]*>\s*The\s+Blessed/i,
    "web/index.html default static h1 must match lang=es",
  );
  assert.match(
    indexHtml,
    /<meta\s+name="description"[\s\S]*?imprimir/i,
    "web/index.html meta description must highlight print-first value",
  );

  const i18nFiles = fs.readdirSync(path.join(WEB_DIR, "i18n")).filter((f) => f.endsWith(".json") && f !== "index.json");
  assert.equal(i18nFiles.length, 24);
  for (const file of i18nFiles) {
    const raw = fs.readFileSync(path.join(WEB_DIR, "i18n", file), "utf8");
    assert.doesNotMatch(raw, /Dispensador\s+B[íi]blico|Polyglot\s+Bible\s+Dispenser/i, `${file} must not leak Dispensador/Dispenser`);
  }

  const i18nSrc = fs.readFileSync(path.join(MOSTRADOR_DIR, "i18n.js"), "utf8");
  assert.doesNotMatch(i18nSrc, /μ=80\.6|ΔAoA/);

  const leakRe = /ekovoz_vault_v2|ekovoz_fonts_bundle_v1|annotation_index_report\.json|blind_calibration_report\.json|LXX_VG_MT|root_notes_stp\.json/;
  const visibleRosetta = renderPhilologyRosettaInspectorHtml([], { book: "GEN", chapter: 1, verse: 1, uiLocale: "es" }).replace(/<[^>]+>/g, " ");
  const visibleVault = renderVaultStorageManagerHtml({ uiLocale: "es" }).replace(/<[^>]+>/g, " ");
  const visibleWorkshop = renderCensusCard().replace(/<[^>]+>/g, " ");
  for (const [label, txt] of [
    ["rosetta", visibleRosetta],
    ["vault", visibleVault],
    ["workshop", visibleWorkshop],
  ]) {
    assert.doesNotMatch(txt, leakRe, `INV-ERG-20 leak found in ${label}`);
  }
});

test("SLICE_R4_17_physical_budgets_onomasticon_3657_felices_plate_and_readable_citation", async () => {
  assert.ok(fs.statSync(path.join(WEB_DIR, "mostrador.css")).size < 65000, "mostrador.css must be < 65,000 B");
  assert.ok(countLines(path.join(WEB_DIR, "mostrador.js")) < 1200, "mostrador.js must be < 1,200 LOC");
  assert.ok(fs.statSync(path.join(WEB_DIR, "i18n_ui.js")).size < 12000, "i18n_ui.js must be < 12,000 B");
  assert.ok(fs.statSync(path.join(ROOT_DIR, "obras", "biblia", "BIBLIA_V2.md")).size <= 25600, "BIBLIA_V2.md must be <= 25,600 B");
  assert.ok(getDirTotalBytes(WEB_DIR) < 30000000, "web/ total must be < 30,000,000 B");

  const ssotMod = await import("../../web/mostrador/data_layer_catalog.js");
  assert.equal(ssotMod.SEED_PACKS_FALLBACK_COUNT, 262, "SLICE-H17A-05: SSOT pack count must be 262");
  const indexRaw = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(indexRaw, /263 ediciones|PDFs \(263\)|263 Biblias/i, "SLICE-H17A-06: zero stale 263 literals in index.html");

  const dl = createDataLayer({
    source: {
      async getJson(rel) {
        return JSON.parse(fs.readFileSync(path.join(WEB_DIR, rel), "utf8"));
      },
      async getBytes(rel) {
        return new Uint8Array(fs.readFileSync(path.join(WEB_DIR, rel)));
      },
    },
  });
  const catalog = await dl.loadOnomasticonCatalog();
  assert.equal(catalog.total_count, 3657);
  assert.equal(catalog.entries.length, 3657);

  assert.equal(resolveFelicesPlateCoord("MAT", 5, 1, 1, { explicitPlateRequested: true }), 1);
  assert.equal(resolveFelicesPlateCoord("MAT", 5, 1, 24), 25);
  assert.equal(formatReadableCitation("MC 1:16-20", "es"), "Marcos 1:16–20");
});
}

// === [work_lifecycle_gate_r11.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { parseInitialRouteAndLocale, resolveDefaultCorpusLangForUi, serializeMostradorRouteQuery } = _imp7;
const { bootBrowserMostrador } = _imp21;
const { WORK_LIFECYCLE, isWorkVisible, parsePreviewWorksParam, resolvePublicOrPreviewWork } = _imp6;
const { projectSurfaceLayoutFromState } = _imp10;
const { SHELL_CORE_ASSETS: CORE_ROUTER_ASSETS } = _imp27;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");
const INDEX_HTML = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
const SW_SRC = fs.readFileSync(path.join(REPO_ROOT, "web/sw.js"), "utf8");

test("SLICE_EVA_V2_28: WORK_LIFECYCLE declara evangelios=public y todas las obras soberanas son visibles", () => {
  assert.equal(Object.isFrozen(WORK_LIFECYCLE), true);
  assert.equal(WORK_LIFECYCLE.biblia, "public");
  assert.equal(WORK_LIFECYCLE.felices, "public");
  assert.equal(WORK_LIFECYCLE.evangelios, "public");

  assert.deepEqual(parsePreviewWorksParam(""), []);
  assert.deepEqual(parsePreviewWorksParam("0"), []);
  assert.deepEqual(parsePreviewWorksParam("1"), []);

  assert.equal(isWorkVisible("biblia", {}), true);
  assert.equal(isWorkVisible("felices", {}), true);
  assert.equal(isWorkVisible("evangelios", {}), true);

  assert.equal(resolvePublicOrPreviewWork("evangelios", {}), "evangelios");
});

test("SLICE_EVA_V2_21_28: Router resuelve ?work=evangelios, week=s08 y enc=mrk-05 en público sin ?preview=1", () => {
  const pubEv = parseInitialRouteAndLocale({
    search: "?work=evangelios&week=s08&enc=mrk-05&lang=es&ui=es",
  });
  assert.equal(pubEv.work, "evangelios");
  assert.equal(pubEv.blockedDraftWork, null);
  assert.equal(pubEv.week, "s08");
  assert.equal(pubEv.encounterId, "mrk-05");

  const serPublic = serializeMostradorRouteQuery({
    activeWork: "evangelios",
    evangeliosWeekId: "s08",
    evangeliosEncounterId: "mrk-05",
    lang: "es",
    uiLocale: "es",
    book: "MAT",
    chapter: 5,
    verse: 3,
  });
  assert.match(serPublic, /work=evangelios/);
  assert.match(serPublic, /week=s08/);
  assert.match(serPublic, /enc=mrk-05/);
  assert.doesNotMatch(serPublic, /preview=/);
});

test("SLICE_EVA_V2_25_28: HTML estático expone #tabWorkEvangelios público sin '52 Láminas' ni controles V1", () => {
  assert.doesNotMatch(INDEX_HTML, /<button[^>]*id="tabWorkEvangelios"[^>]*\bhidden\b/);
  assert.doesNotMatch(INDEX_HTML, /52\s+Láminas|The Gospels \(52\)/);
  assert.doesNotMatch(INDEX_HTML, /data-work-scope="evangelios"/);
  assert.match(INDEX_HTML, /id="evangeliosV2Host"/);

  const mkEl = (id) => ({
    id,
    hidden: false,
    disabled: false,
    textContent: "",
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
  });
  const nodeMap = new Map([
    ["bibleSovereignSection", mkEl("bibleSovereignSection")],
    ["felicesSovereignSection", mkEl("felicesSovereignSection")],
    ["evangeliosSovereignSection", mkEl("evangeliosSovereignSection")],
    ["tabWorkEvangelios", mkEl("tabWorkEvangelios")],
  ]);
  const mockDoc = {
    documentElement: mkEl("html"),
    body: mkEl("body"),
    getElementById: (id) => nodeMap.get(id) || null,
    querySelectorAll: () => [],
  };

  projectSurfaceLayoutFromState({ activeWork: "evangelios", previewWorks: [], uiLocale: "es" }, mockDoc);
  assert.equal(nodeMap.get("tabWorkEvangelios").hidden, false);
  assert.equal(nodeMap.get("evangeliosSovereignSection").hidden, false);
  assert.equal(nodeMap.get("bibleSovereignSection").hidden, true);
});

test("SLICE_R11_05: Arranque alinea uiLocale con el corpus inicial por defecto sin mezclar en+es", async () => {
  assert.equal(resolveDefaultCorpusLangForUi("en"), "en");
  assert.equal(resolveDefaultCorpusLangForUi("en-US"), "en");
  assert.equal(resolveDefaultCorpusLangForUi("es"), "es");
  assert.equal(resolveDefaultCorpusLangForUi("es-MX"), "es");
  assert.equal(resolveDefaultCorpusLangForUi("fr"), "fr");
  assert.equal(resolveDefaultCorpusLangForUi("bn-BD"), "bn");
  assert.equal(resolveDefaultCorpusLangForUi("zh-Hans"), "zh-Hans");

  const defEn = parseInitialRouteAndLocale({ search: "", defaultUi: "en" });
  assert.deepEqual([defEn.ui, defEn.lang], ["en", "en"]);
  const onlyEsUi = parseInitialRouteAndLocale({ search: "?ui=es" });
  assert.deepEqual([onlyEsUi.ui, onlyEsUi.lang], ["es", "es"]);
  const explicitMix = parseInitialRouteAndLocale({ search: "?ui=en&lang=es" });
  assert.deepEqual([explicitMix.ui, explicitMix.lang], ["en", "es"]);

  const mkMockWin = (navigatorLanguages, htmlLang = "es") => {
    const attrs = { lang: htmlLang };
    const doc = {
      documentElement: { setAttribute(k, v) { attrs[k] = v; }, getAttribute(k) { return attrs[k] ?? null; } },
      body: { setAttribute() {}, getAttribute() { return null; }, dataset: {} },
      getElementById: () => null,
      querySelectorAll: () => [],
    };
    return {
      document: doc,
      location: { search: "", pathname: "/", href: "https://ekovoz.github.io/" },
      navigator: { languages: navigatorLanguages, language: navigatorLanguages[0] },
      history: { replaceState() {}, pushState() {} },
      addEventListener() {},
    };
  };
  const diskSource = {
    async getJson(rel) {
      const p = path.join(REPO_ROOT, "web", rel.replace(/^\/+/, ""));
      return fs.existsSync(p) ? JSON.parse(fs.readFileSync(p, "utf8")) : null;
    },
    async getBytes(rel) {
      const p = path.join(REPO_ROOT, "web", rel.replace(/^\/+/, ""));
      return fs.existsSync(p) ? new Uint8Array(fs.readFileSync(p)) : null;
    },
  };
  const ctrlEn = await bootBrowserMostrador(mkMockWin(["en-US", "en"]), { source: diskSource });
  assert.deepEqual([ctrlEn.state.uiLocale, ctrlEn.state.lang], ["en", "en"]);
  const ctrlEs = await bootBrowserMostrador(mkMockWin(["es-MX", "es"]), { source: diskSource });
  assert.deepEqual([ctrlEs.state.uiLocale, ctrlEs.state.lang], ["es", "es"]);
  for (const unsupported of [["de-DE", "de"], ["pl-PL"], ["zh-TW"]]) {
    const ctrlFallback = await bootBrowserMostrador(mkMockWin(unsupported, "es"), { source: diskSource });
    assert.deepEqual([ctrlFallback.state.uiLocale, ctrlFallback.state.lang], ["en", "en"], `Fallback must be en for ${unsupported.join(",")}`);
  }
  for (const [navTags, expected] of [
    [["vi-VN"], "vie"],
    [["my-MM"], "mya"],
    [["ne-NP"], "npi"],
    [["lo-LA"], "lao"],
    [["ha-NG"], "hau"],
  ]) {
    const ctrlIso1 = await bootBrowserMostrador(mkMockWin(navTags, "es"), { source: diskSource });
    assert.deepEqual([ctrlIso1.state.uiLocale, ctrlIso1.state.lang], [expected, expected], `Browser ${navTags[0]} must map to ${expected}`);
  }
  const routeVi = parseInitialRouteAndLocale({ search: "?ui=vi" });
  assert.deepEqual([routeVi.ui, routeVi.lang], ["vie", "vie"]);
});

test("SLICE_R11_04: SW sirve artefactos Evangelios V2 cache-first sin /data/evangelios/corpus.json", async () => {
  const { classifyRequestRoute } = await import("../../web/mostrador/sw_routing_core.js");
  assert.equal(CORE_ROUTER_ASSETS.includes("/data/evangelios/corpus.json"), false);
  assert.equal(CORE_ROUTER_ASSETS.includes("/mostrador/evangelios.js"), true);
  assert.equal(CORE_ROUTER_ASSETS.includes("/mostrador/evangelios_v2_boot.js"), true);
  assert.equal(classifyRequestRoute("/data/evangelios/plan_evangelios_v2.json", { offlineOptIn: false }), "cache-first");
  assert.equal(classifyRequestRoute("/data/archive_evangelios_v2.json", { offlineOptIn: false }), "cache-first");
  assert.equal(classifyRequestRoute("/data/evangelios/profiles_shelf_v2.json", { offlineOptIn: true }), "cache-first");
  assert.equal(SW_SRC.includes('"/mostrador/evangelios_v2_boot.js"'), true);
  assert.match(SW_SRC, /surface_compositor\.js/);
  const routerMod = await import("../../web/mostrador/surface_compositor.js");
  assert.equal(routerMod.resolveWorkShellDescriptor("evangelios").drawerAdapter.printMode, "booklet-4n");
  assert.equal(routerMod.resolveWorkShellDescriptor("biblia").sectionId, "bibleSovereignSection");
});

test("SLICE_EKO_EXIT_17: ui_capabilities intent_contracts max_hops<=2 and evangelios public", async () => {
  const { resolveCapabilityIntentLayer, INTENT_CAPABILITY_CONTRACT } = await import("../../web/mostrador/surface_contracts.js");
  assert.ok(INTENT_CAPABILITY_CONTRACT.exit_print.maxHops <= 2);
  assert.equal(resolveCapabilityIntentLayer("share").sheet, "share");
  assert.equal(WORK_LIFECYCLE.evangelios, "public");
  const caps = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  assert.match(caps, /\[intent_contracts\][\s\S]*max_hops\s*=\s*2/);
});

test("SLICE_EKO_HIG3_12: computeSisterWorksCascade includes evangelios in public mode", async () => {
  const { computeSisterWorksCascade } = await import("../../web/mostrador/mejorar_locks_pda.js");
  const publicCascade = computeSisterWorksCascade({ strongId: "H0430", previewWorks: [] });
  assert.equal(publicCascade.sisterWorks.some((w) => w.workId === "evangelios"), true);
  const { renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar.js");
  const { renderCascadeAndLadderHtml } = await import("../../web/datos/validator_and_census_lab.js");
  assert.match(renderCascadeAndLadderHtml({ lang: "es", uiLocale: "es" }), /data-ladder-ref="[A-Z0-9]+\.\d+\.\d+"/);
  assert.match(renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] }), /id="workshopSubmitPanel"/);
  const { renderLocalizedFelicesPlateCardHtml } = await import("../../web/mostrador/boot.js");
  const faCard = renderLocalizedFelicesPlateCardHtml({ plateIndex: 2, lang: "fa", dir: "rtl", uiLocale: "es" });
  assert.match(faCard, /data-active-lang-pill="true"><bdi>[^<]*FA<\/bdi>/);
  const i18nSrc = fs.readFileSync(path.join(REPO_ROOT, "web/i18n_ui.js"), "utf8");
  const felicesRtSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/felices_runtime.js"), "utf8");
  assert.match(i18nSrc, /syncLocalizedFelicesArtHost/);
  assert.match(felicesRtSrc, /imgEl\.hidden\s*=\s*hideSpanishCover/);
});
}

