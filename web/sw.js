// Ekovoz Service Worker clásico (ekovoz-mostrador-v84-220c2153 · generado determinísticamente desde web/mostrador/sw_routing_core.js).
// Cero sentencias ESM `export`/`import` para registro clásico universal; editar `sw_routing_core.js` y correr `node scripts/build_evangelios_v2_web.mjs`.
// Opt-in persistido en CacheStorage para sobrevivir la suspensión efímera de 30s; fallback HTML restringido a `mode === "navigate"`.
const CACHE_NAME = "ekovoz-mostrador-v84-220c2153";
const OPT_IN_META_KEY = "/__ekovoz_meta/offline-opt-in";

function deriveDeterministicCacheName(basePrefix, assets = []) {
  let hash = 0x811c9dc5;
  const payload = [...assets].sort().join("|");
  for (let i = 0; i < payload.length; i += 1) {
    hash ^= payload.charCodeAt(i);
    hash = Math.imul(hash, 0x01000193) >>> 0;
  }
  return `${basePrefix}-${hash.toString(16).padStart(8, "0")}`;
}

const SUPPORTED_BOOK_NAMES_LANGS = new Set([
  "ar",
  "bn",
  "en",
  "es-1909",
  "es",
  "fa",
  "fr",
  "grc",
  "he",
  "hi",
  "id",
  "ja",
  "pt",
  "ru",
  "stp",
  "ur",
  "zh-Hans",
]);

const SHELL_CORE_ASSETS = [
  "/",
  "/index.html",
  "/datos/",
  "/datos/index.html",
  "/datos/authenticity_lab.js",
  "/datos/census_geo_explorer.js",
  "/datos/datos.js",
  "/datos/validator_and_census_lab.js",
  "/mostrador.css",
  "/bible_constants.js",
  "/mostrador.js",
  "/sw.js",
  "/i18n_ui.js",
  "/mostrador/bridge_and_chapter.js",
  "/mostrador/canonical_versification.js",
  "/mostrador/chrome_and_plane_bindings.js",
  "/mostrador/concordance_search.js",
  "/mostrador/chrome_static_i18n.js",
  "/mostrador/diglossic_chapter_renderer.js",
  "/mostrador/drawer_hydrators.js",
  "/mostrador/drawer_study.js",
  "/mostrador/drawer_print.js",
  "/mostrador/drawer_workshop.js",
  "/mostrador/workshop_live_overlay.js",
  "/mostrador/docx_client_reader.js",
  "/mostrador/print_funnel_view.js",
  "/mostrador/workshop_elicit_and_cldf.js",
  "/mostrador/inbox_relay_transport.js",
  "/mostrador/workshop_inbox_client.js",
  "/mostrador/support_contact_modal.js",
  "/mostrador/authenticity_sheet.js",
  "/mostrador/share_card_panel.js",
  "/mostrador/offline_library_panel.js",
  "/mostrador/drawer_share.js",
  "/mostrador/i18n.js",
  "/mostrador/human_labels.js",
  "/mostrador/data_layer_editorial.js",
  "/mostrador/data_layer.js",
  "/mostrador/data_layer_wasm_codecs.js",
  "/mostrador/dom_patch.js",
  "/mostrador/dialog_a11y_manager.js",
  "/mostrador/dom_projection_contracts.js",
  "/mostrador/distribution_and_ooni_client.js",
  "/mostrador/ed25519_field_math.js",
  "/mostrador/pdf_pages.js",
  "/mostrador/dosis.js",
  "/mostrador/dosis_editions_catalog.js",
  "/mostrador/dosis_profiles_schema.js",
  "/mostrador/ekovoz_typeset_worker.wasm",
  "/mostrador/evangelios.js",
  "/mostrador/evangelios_v2_boot.js",
  "/mostrador/evangelios_v2_route_tiny.js",
  "/mostrador/evangelios_v2_core.js",
  "/mostrador/evangelios_v2_print_sheet.js",
  "/mostrador/evangelios_v2_render.js",
  "/mostrador/evangelios_v2_stage.js",
  "/mostrador/evangelios_v2_wasm_export.js",
  "/mostrador/print_imposition_and_duplex_svg.js",
  "/mostrador/uax24_script_core.js",
  "/mostrador/orthography_wfst.js",
  "/mostrador/diachronic_register.js",
  "/mostrador/reference.js",
  "/mostrador/lang_funnel.js",
  "/mostrador/language_capability_core.js",
  "/mostrador/se_bridge_core.js",
  "/mostrador/language_selector_view.js",
  "/mostrador/mejorar.js",
  "/mostrador/mejorar_locks_pda.js",
  "/mostrador/mejorar_renderers.js",
  "/mostrador/mobile_dock_and_overlay_guard.js",
  "/mostrador/mostrador_viewport_dose1.js",
  "/mostrador/ekpack_binary_codec.js",
  "/mostrador/offline_font_bundle.js",
  "/mostrador/offline_mesh.js",
  "/mostrador/pack_route_resolver.js",
  "/mostrador/print_contour_worker_bridge.js",
  "/mostrador/print_page_contour_preview.js",
  "/mostrador/register_control_view.js",
  "/mostrador/reading_register_controls.js",
  "/mostrador/svg_icons.js",
  "/mostrador/work_plugin_host.js",
  "/mostrador/work_plugins.js",
  "/mostrador/plugins/bible_plugin.js",
  "/mostrador/plugins/evangelios_plugin.js",
  "/mostrador/plugins/felices_plugin.js",
  "/mostrador/surface_contract_l1.js",
  "/mostrador/lab_and_cli_contract.js",
  "/mostrador/study_bicanonical_and_diachronic.js",
  "/mostrador/estudio.js",
  "/mostrador/estudio_rosetta_and_realia.js",
  "/mostrador/estudio_schemas.js",
  "/mostrador/quine_and_sneakernet.js",
  "/mostrador/recycled_list_window.js",
  "/mostrador/cross_work_bridge.js",
  "/mostrador/projection_contract.js",
  "/mostrador/sauvola_canvas_oracle.js",
  "/mostrador/felices_stage_controller.js",
  "/mostrador/sister_works_controller.js",
  "/mostrador/social_and_photocopy_cards.js",
  "/mostrador/print_config_projector.js",
  "/mostrador/polyglot_picker_view.js",
  "/mostrador/print_guide_and_progress.js",
  "/mostrador/print_stage_ribbon.js",
  "/mostrador/print_unified_options.js",
  "/mostrador/print_work_and_photocopy.js",
  "/mostrador/print_catalog_actions.js",
  "/mostrador/stage_bindings_schema.js",
  "/mostrador/stage_dom_bindings.js",
  "/mostrador/work_shell_router.js",
  "/mostrador/state_store.js",
  "/mostrador/stealth_filename.js",
  "/mostrador/study_onomasticon_and_ubs.js",
  "/mostrador/study_verse_viewmodel.js",
  "/mostrador/study_word_pager.js",
  "/mostrador/surface_compositor.js",
  "/mostrador/sw_routing_core.js",
  "/mostrador/url_route_lens.js",
  "/mostrador/tanda_font_loader.js",
  "/mostrador/tanda_print_worker.js",
  "/mostrador/tanda_worker_wasm_exec.js",
  "/mostrador/bimodal_tanda_print.js",
  "/mostrador/catalog_counts_ssot.js",
  "/mostrador/roving_and_master_detail.js",
  "/mostrador/vault_indexeddb.js",
  "/mostrador/vault_manager_panel.js",
  "/mostrador/boot.js",
  "/wasm/ekovoz_player_wasm.wasm",
  "/wasm/wasm_manifest.json",
  "/i18n/index.json",
  "/i18n/en.json",
  "/i18n/es.json",
  "/assets/fonts/CharisSIL-Regular.ttf",
  "/assets/fonts/CharisSIL-Bold-Subset.ttf",
  "/assets/fonts/Cardo-Hebrew-Biblical.ttf",
  "/assets/fonts/EBGaramond-Greek-Biblical.ttf",
  "/canon_lexicon.json",
  "/downloads_manifest.json",
  "/manifest.webmanifest",
  "/data/annotation_index_report.json",
  "/data/blind_calibration_report.json",
  "/data/catalog.json",
  "/data/diachronic_register_es.json",
  "/data/editorial_profiles.json",
  "/data/elicitation_ladder_250.json",
  "/data/fonts_zst_manifest.json",
  "/data/formulaic_index.json",
  "/data/master_census_summary.json",
  "/data/offline_packs_catalog.json",
  "/data/onomasticon_3657.json.zst",
  "/data/pericopes_and_glosses.json",
  "/data/archive_evangelios_v2.json",
  "/data/evangelios/guarda_3_v2.json",
  "/data/evangelios/ot_titles_v2.json",
  "/data/evangelios/plan_evangelios_v2.json",
  "/data/evangelios/profiles_shelf_v2.json",
  "/data/evangelios/symbols_defs_v2.svg",
  "/data/book_names/ar.json",
  "/data/book_names/bn.json",
  "/data/book_names/en.json",
  "/data/book_names/es-1909.json",
  "/data/book_names/es.json",
  "/data/book_names/fa.json",
  "/data/book_names/fr.json",
  "/data/book_names/grc.json",
  "/data/book_names/he.json",
  "/data/book_names/hi.json",
  "/data/book_names/id.json",
  "/data/book_names/ja.json",
  "/data/book_names/pt.json",
  "/data/book_names/ru.json",
  "/data/book_names/stp.json",
  "/data/book_names/ur.json",
  "/data/book_names/zh-Hans.json",
];

const KNOWN_I18N_CATALOG_FILES = Object.freeze({
  ar: "ar.json",
  bn: "bn.json",
  "bn-bd": "bn-BD.json",
  "bn-in": "bn-IN.json",
  en: "en.json",
  es: "es.json",
  fa: "fa.json",
  fr: "fr.json",
  hau: "hau.json",
  hi: "hi.json",
  id: "id.json",
  it: "it.json",
  ja: "ja.json",
  ko: "ko.json",
  lao: "lao.json",
  mya: "mya.json",
  npi: "npi.json",
  pt: "pt.json",
  ru: "ru.json",
  sw: "sw.json",
  tr: "tr.json",
  ur: "ur.json",
  vie: "vie.json",
  "zh-hans": "zh-Hans.json",
});

let _offlineOptInEnabled = null;

function setOfflineOptInState(enabled) {
  _offlineOptInEnabled = Boolean(enabled);
  return _offlineOptInEnabled;
}

function serializeFieldFeedbackPatchL1L5({
  langCode = "es",
  cascadeLevel = "L1",
  targetRefOrLemma = "GEN.1.1",
  oldSurface = "",
  newSurface = "",
  notePureText = "",
} = {}) {
  return {
    lang_code: String(langCode || "es"),
    cascade_level: String(cascadeLevel || "L1"),
    target: String(targetRefOrLemma || "GEN.1.1"),
    old_surface: String(oldSurface || ""),
    new_surface: String(newSurface || ""),
    note_pure_text: String(notePureText || ""),
    audio_bytes: 0,
    jpg_bytes: 0,
  };
}

function isFullBibleOrWorkPdfUrl(rawUrl) {
  const path = String(rawUrl || "").split("?")[0].toLowerCase();
  if (!path.endsWith(".pdf")) return false;
  if (path.includes("/data/blocks/")) return false;
  return true;
}

function isCacheableResponse(resp) {
  return Boolean(resp && resp.status === 200 && resp.type !== "opaque");
}

function shouldFallbackToIndexHtml(request) {
  return Boolean(request && request.mode === "navigate");
}

function classifyRequestRoute(rawUrl, options = {}) {
  const optIn = Boolean(options.offlineOptIn ?? _offlineOptInEnabled);
  const hasRangeHeader = Boolean(options.hasRangeHeader);
  const path = String(rawUrl || "").split("?")[0];

  if (path === OPT_IN_META_KEY) {
    return "network-only";
  }

  if (isFullBibleOrWorkPdfUrl(path)) {
    return "bypass-full-pdf";
  }

  if (hasRangeHeader) {
    return "network-only";
  }

  if (path.startsWith("/data/evangelios/") || path === "/data/archive_evangelios_v2.json") {
    return "cache-first";
  }

  // App Shell autónomo y recursos livianos visitados sin exigir opt-in de Biblia completa (`D-L10`, `D-M03` / `ARB-EVA-58`).
  if (
    path === "/mostrador/ekovoz_typeset_worker.wasm" ||
    path === "/wasm/ekovoz_player_wasm.wasm" ||
    path === "/data/fonts_zst_manifest.json" ||
    path === "/assets/fonts/CharisSIL-Regular.ttf" ||
    (path.startsWith("/packs/fonts/") && (path.endsWith(".ttf.zst") || path.endsWith(".ekfonts")))
  ) {
    return "cache-first";
  }
  if (
    path === "/" ||
    path === "/index.html" ||
    path === "/manifest.webmanifest" ||
    path === "/mostrador.css" ||
    path === "/mostrador.js" ||
    path === "/i18n_ui.js" ||
    path === "/bible_constants.js" ||
    (path.startsWith("/mostrador/") && path.endsWith(".js")) ||
    path.startsWith("/i18n/") ||
    path.startsWith("/data/book_names/") ||
    path === "/data/offline_packs_catalog.json" ||
    path === "/data/catalog.json" ||
    path === "/wasm/wasm_manifest.json"
  ) {
    return "network-first";
  }

  if (!optIn) {
    return "network-only";
  }

  if (
    path === "/" ||
    path.endsWith("/index.html") ||
    path.endsWith(".js") ||
    path.endsWith(".css") ||
    path.includes("/i18n/") ||
    path === "/wasm/wasm_manifest.json" ||
    path === "/data/offline_packs_catalog.json" ||
    path === "/data/catalog.json" ||
    path === "/downloads_manifest.json" ||
    /^\/[a-z]{2,3}(?:-[a-z0-9]+)?\/$/i.test(path)
  ) {
    return "network-first";
  }

  if (path.startsWith("/packs/fonts/") && (path.endsWith(".ttf.zst") || path.endsWith(".ekfonts"))) {
    return "cache-first";
  }

  if (
    path.startsWith("/data/") ||
    path.includes("/wasm/") ||
    path.endsWith(".wasm") ||
    path.includes("/assets/fonts/") ||
    path.startsWith("/packs/") ||
    path.endsWith(".json")
  ) {
    return "cache-first";
  }

  return "network-first";
}

const EVANGELIOS_LITE_SHELL_ASSETS = [
  "/",
  "/index.html",
  "/manifest.webmanifest",
  "/mostrador.css",
  "/mostrador.js",
  "/i18n_ui.js",
  "/bible_constants.js",
  "/mostrador/evangelios_v2_boot.js",
  "/data/evangelios/plan_evangelios_v2.json",
  "/data/evangelios/guarda_3_v2.json",
  "/data/evangelios/profiles_shelf_v2.json",
  "/data/evangelios/symbols_defs_v2.svg",
];

const ACTIVE_LANG_FONT_ZST_MAP = {
  ar: "NotoSansArabic-Regular.ttf.zst",
  arb: "NotoSansArabic-Regular.ttf.zst",
  fa: "NotoSansArabic-Regular.ttf.zst",
  ur: "NotoSansArabic-Regular.ttf.zst",
  syr: "NotoSansSyriac-Regular.ttf.zst",
  he: "NotoSansHebrew-Regular.ttf.zst",
  grc: "Cardo-Regular.ttf.zst",
  el: "Cardo-Regular.ttf.zst",
  ru: "CharisSIL-Regular.ttf.zst",
  hi: "NotoSansDevanagari-Regular.ttf.zst",
  bn: "NotoSansBengali-Regular.ttf.zst",
  ta: "NotoSansTamil-Regular.ttf.zst",
  te: "NotoSansTelugu-Regular.ttf.zst",
  ja: "NotoSansJP-Regular.ttf.zst",
  ko: "NotoSansKR-Regular.ttf.zst",
  "zh-hans": "NotoSansSC-Regular.ttf.zst",
  "zh-hant": "NotoSansTC-Regular.ttf.zst",
  "zh-tw": "NotoSansTC-Regular.ttf.zst",
  th: "NotoSansThai-Regular.ttf.zst",
  am: "NotoSansEthiopic-Regular.ttf.zst",
  my: "NotoSansMyanmar-Regular.ttf.zst",
  km: "NotoSansKhmer-Regular.ttf.zst",
};

function buildOptInAssetList({
  uiLocale = "en",
  lang = "es",
  fontZstFiles = [],
} = {}) {
  const urls = new Set(SHELL_CORE_ASSETS);
  const cleanUi = String(uiLocale || "en").trim().toLowerCase();
  const exactI18nFile = KNOWN_I18N_CATALOG_FILES[cleanUi];
  if (exactI18nFile && exactI18nFile !== "en.json") {
    urls.add(`/i18n/${exactI18nFile}`);
  }
  const cleanLang = String(lang || "es").trim();
  const lowerLang = cleanLang.toLowerCase();
  const matchedBookLang = Array.from(SUPPORTED_BOOK_NAMES_LANGS).find(
    (code) => code.toLowerCase() === lowerLang,
  );
  if (matchedBookLang) {
    urls.add(`/data/book_names/${matchedBookLang}.json`);
  }
  const activeZst =
    ACTIVE_LANG_FONT_ZST_MAP[lowerLang] ||
    ACTIVE_LANG_FONT_ZST_MAP[lowerLang.split("-")[0]] ||
    "";
  if (activeZst) {
    urls.add(`/packs/fonts/${activeZst}`);
  }
  for (const extraFile of Array.isArray(fontZstFiles) ? fontZstFiles : []) {
    const cleanFile = String(extraFile || "").trim().replace(/^\/+/, "");
    if (cleanFile) {
      urls.add(cleanFile.startsWith("packs/") ? `/${cleanFile}` : `/packs/fonts/${cleanFile}`);
    }
  }
  return Array.from(urls);
}

async function persistOptInFlagToCacheStorage(enabled) {
  setOfflineOptInState(enabled);
  if (typeof caches === "undefined") return;
  try {
    const cache = await caches.open(CACHE_NAME);
    if (enabled) {
      await cache.put(
        OPT_IN_META_KEY,
        new Response("1", { status: 200, headers: { "Content-Type": "text/plain" } }),
      );
    } else {
      await cache.delete(OPT_IN_META_KEY);
    }
  } catch {
    // CacheStorage no disponible
  }
}

async function resolvePersistentOptInState() {
  if (_offlineOptInEnabled !== null) return _offlineOptInEnabled;
  if (typeof caches === "undefined") return false;
  try {
    const cache = await caches.open(CACHE_NAME);
    const marker = await cache.match(OPT_IN_META_KEY);
    const active = Boolean(marker && marker.status === 200);
    _offlineOptInEnabled = active;
    return active;
  } catch {
    return false;
  }
}

if (typeof self !== "undefined" && typeof self.addEventListener === "function") {
  self.addEventListener("install", (event) => {
    const preUrls = [...new Set([
      ...EVANGELIOS_LITE_SHELL_ASSETS,
      ...SHELL_CORE_ASSETS.filter((u) => u.startsWith("/mostrador/") && u.endsWith(".js") && !u.includes("worker")),
    ])];
    event.waitUntil(
      caches.open(CACHE_NAME).then((cache) =>
        Promise.all(
          preUrls.map(async (u) => {
            try {
              const res = await fetch(u);
              if (isCacheableResponse(res)) await cache.put(u, res);
            } catch {
              // No abortar instalacion ante fallo puntual de red
            }
          }),
        ),
      ).then(() => (typeof self.skipWaiting === "function" ? self.skipWaiting() : undefined)),
    );
  });

  self.addEventListener("activate", (event) => {
    event.waitUntil(
      caches
        .keys()
        .then((names) =>
          Promise.all(names.filter((n) => n !== CACHE_NAME).map((n) => caches.delete(n))),
        )
        .then(() => (self.clients && self.clients.claim ? self.clients.claim() : undefined)),
    );
  });

  self.addEventListener("message", (event) => {
    const data = event?.data || {};
    if (data.type === "SKIP_WAITING" && typeof self.skipWaiting === "function") {
      self.skipWaiting();
    } else if (data.type === "EKOVOZ_OFFLINE_OPT_IN") {
      const assets = buildOptInAssetList({
        uiLocale: data.uiLocale || "en",
        lang: data.lang || "es",
      });
      event.waitUntil(
        persistOptInFlagToCacheStorage(true).then(() =>
          caches.open(CACHE_NAME).then(async (cache) => {
            await Promise.all(
              assets.map(async (assetUrl) => {
                try {
                  const res = await fetch(assetUrl, { cache: "no-cache" });
                  if (isCacheableResponse(res)) {
                    await cache.put(assetUrl, res);
                  }
                } catch {
                  // No abortar precache completo ante fallo individual
                }
              }),
            );
          }),
        ),
      );
    } else if (data.type === "EKOVOZ_OFFLINE_CLEAR") {
      setOfflineOptInState(false);
      event.waitUntil(caches.delete(CACHE_NAME));
    } else if (data.type === "EKOVOZ_SERIALIZE_FIELD_PATCH_L1_L5") {
      const serialized = serializeFieldFeedbackPatchL1L5(data.payload || {});
      if (event.source && typeof event.source.postMessage === "function") {
        event.source.postMessage({
          type: "EKOVOZ_FIELD_PATCH_SERIALIZED",
          payload: serialized,
        });
      }
    }
  });

  self.addEventListener("fetch", (event) => {
    if (event.request.method !== "GET") return;
    const urlObj = new URL(event.request.url);
    if (typeof self.location !== "undefined" && urlObj.origin !== self.location.origin) {
      return;
    }
    const hasRangeHeader = Boolean(event.request.headers && event.request.headers.get("Range"));
    if (hasRangeHeader || isFullBibleOrWorkPdfUrl(urlObj.pathname)) {
      return;
    }

    event.respondWith(
      (async () => {
        const optInActive = await resolvePersistentOptInState();
        const route = classifyRequestRoute(urlObj.pathname, {
          offlineOptIn: optInActive,
          hasRangeHeader,
        });
        if (route === "bypass-full-pdf" || route === "network-only") {
          return fetch(event.request);
        }
        if (route === "cache-first") {
          const cached = await caches.match(event.request);
          if (cached) return cached;
          try {
            const resp = await fetch(event.request);
            if (isCacheableResponse(resp)) {
              const clone = resp.clone();
              caches.open(CACHE_NAME).then((c) => c.put(event.request, clone)).catch(() => { });
            }
            return resp;
          } catch {
            return new Response("Offline", { status: 503, headers: { "Content-Type": "text/plain" } });
          }
        }
        try {
          const resp = await fetch(event.request);
          if (isCacheableResponse(resp)) {
            const clone = resp.clone();
            caches.open(CACHE_NAME).then((c) => c.put(event.request, clone)).catch(() => { });
          }
          return resp;
        } catch {
          const cached = await caches.match(event.request);
          if (cached) return cached;
          if (shouldFallbackToIndexHtml(event.request)) {
            const shellFallback =
              (await caches.match("/index.html", { ignoreSearch: true })) ||
              (await caches.match("/", { ignoreSearch: true }));
            if (shellFallback) return shellFallback;
          }
          return new Response("Offline", { status: 503, headers: { "Content-Type": "text/plain" } });
        }
      })(),
    );
  });
}
