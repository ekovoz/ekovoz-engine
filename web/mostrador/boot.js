// ============================================================================
// web/mostrador/boot.js — Arranque soberano del Mostrador y registro SW (SLICE-HRV-EKO-07)
// Extraído desde la costura L928-L1188 de web/mostrador.js manteniendo controlador C1 acíclico.
// ============================================================================

import { setActivePlateIndex } from "../i18n_ui.js";
import { projectCrossWorkCoordinate } from "./bridge_and_chapter.js";
import { resolveCapabilityIntentLayer } from "./dom_projection_contracts.js";
import { SINGLE_OWNER_CAPABILITY_MAP } from "./projection_contract.js";
import { negotiate, requestedUiLocales } from "./i18n.js";
import { ensureVaultHydrated } from "./offline_mesh.js";
import { parseBiblicalCoordinateReference } from "./reference.js";
import { applyInitialSurfaceModeFromUrl } from "./surface_compositor.js";
import { parseInitialRouteAndLocale, resolveDefaultCorpusLangForUi } from "./url_route_lens.js";
import { createLazyStudioOpener } from "./work_shell_router.js";

export function createMostradorBootstrap({ createMostradorController }) {
  function registerSovereignServiceWorker(win = typeof window !== "undefined" ? window : null) {
    try {
      const swApi = win?.navigator?.serviceWorker;
      const proto = String(win?.location?.protocol || "").toLowerCase();
      if (
        swApi &&
        typeof swApi.register === "function" &&
        (proto === "https:" || proto === "http:")
      ) {
        return swApi.register("/sw.js", { scope: "/" }).catch(() => null);
      }
    } catch {
      // Registro SW omitido en entornos sin origen HTTP(S)
    }
    return Promise.resolve(null);
  }

  /**
   * Browser bootstrap when running in a real window environment.
   */
  async function bootBrowserMostrador(
    win = typeof window !== "undefined" ? window : null,
    options = {},
  ) {
    if (!win || !win.document) return null;
    registerSovereignServiceWorker(win);
    ensureVaultHydrated().catch(() => { });
    try {
      const EPOCH = "ekovoz-r41";
      if (win.localStorage && win.localStorage.getItem("ekovoz_cache_epoch") !== EPOCH) {
        win.localStorage.setItem("ekovoz_cache_epoch", EPOCH);
        if (win.caches && typeof win.caches.keys === "function") {
          win.caches.keys().then((ks) => ks.forEach((k) => win.caches.delete(k))).catch(() => { });
        }
      }
    } catch {
      // Ignore storage/cache access restrictions in private contexts
    }
    const doc = win.document;
    doc.documentElement?.setAttribute?.("data-ekovoz-ready", "false");
    doc.body?.setAttribute?.("data-ekovoz-ready", "false");
    let savedUi = null;
    try { savedUi = win.localStorage?.getItem?.("ekovoz_ui_locale") || null; } catch { savedUi = null; }
    const navLangs = Array.isArray(win.navigator?.languages) && win.navigator.languages.length
      ? win.navigator.languages
      : (win.navigator?.language ? [win.navigator.language] : []);
    const INITIAL_UI_LOCALES = ["en", "es", "fr", "pt", "it", "id", "tr", "ru", "zh-Hans", "ja", "ko", "hi", "bn", "bn-BD", "bn-IN", "ar", "ur", "fa", "vie", "mya", "npi", "lao", "sw", "hau"];
    const negotiatedUi = negotiate(
      requestedUiLocales({ search: win.location?.search || "", savedPreference: savedUi, navigatorLanguages: navLangs }),
      INITIAL_UI_LOCALES,
      doc.documentElement.getAttribute("lang") || "en",
    );
    const route = parseInitialRouteAndLocale({
      search: win.location?.search || "",
      pathname: win.location?.pathname || "",
      defaultUi: negotiatedUi,
    });
    const initialCompassTab = String(new URLSearchParams(String(win.location?.search || "").replace(/^\?/, "")).get("compass") || "").trim().toLowerCase();
    let effectiveRefStr = route.ref;
    if (!route.refExplicit && (route.work === "evangelios" || route.blockedDraftWork === "evangelios")) {
      const bridgeWeek = route.week || route.degradedWeek;
      if (bridgeWeek) {
        const projected = projectCrossWorkCoordinate({
          fromWork: "evangelios",
          toWork: "biblia",
          weekId: bridgeWeek,
        });
        if (projected?.book) {
          effectiveRefStr = `${projected.book}.${projected.chapter || 1}.${projected.verse || 1}`;
        }
      }
    }
    const parsedRef = parseBiblicalCoordinateReference(effectiveRefStr) || {
      bookCode: "JHN",
      chapter: 1,
      verse: 1,
    };

    const controller = createMostradorController({
      doc,
      win,
      source: options.source || win.ekovozSource,
      uiLocale: route.ui,
      lang: route.lang,
      book: parsedRef.bookCode,
      chapter: parsedRef.chapter || 1,
      verse: parsedRef.verse || 1,
      edition: route.profile || "02_2col_pastoral",
      paperFormat: route.format || "a4",
      activeIntent: route.intent || options.activeIntent || "read",
      surfaceMode: options.surfaceMode || "reader",
    });
    if (route.layer) controller.state.activeLayer = route.layer;
    if (route.studioTab) controller.state.activeStudioTab = route.studioTab;
    controller.state.openStudioLayer = createLazyStudioOpener({
      state: controller.state,
      store: controller.store,
      dataLayer: controller.dataLayer,
      doc,
      transitionSheet: (...a) => controller.transitionSheet(...a),
    });

    controller.state.previewWorks = Array.isArray(route.previewWorks) ? route.previewWorks : [];
    controller.state.previewParam = String(route.previewParam || "");
    controller.state.activeWork = route.work || "biblia";
    if (route.reg) controller.state.register = route.reg;
    if (route.ortho) controller.state.orthographyProfile = route.ortho;
    if (route.format) controller.state.paperFormat = route.format;
    if (route.dose) {
      controller.state.activeDose = route.dose;
      controller.state.activeDoseScope = String(route.dose);
    }
    if (route.subtab && (route.sheet === "field" || route.sheet === "study" || route.sheet === "print")) {
      controller.state.activeSubtabBySheet = { ...(controller.state.activeSubtabBySheet || {}), [route.sheet]: route.subtab };
    }
    if (route.bridge) controller.state.bridgeLang = route.bridge;
    controller.state.explicitPlateRequested = route.plate !== null;
    if (route.plate !== null) {
      controller.state.activePlateIndex = route.plate;
      setActivePlateIndex(route.plate, doc);
    }
    if (route.dicha !== null) {
      controller.state.activeDichaIndex = route.dicha;
    }
    if (route.encounterId) controller.state.evangeliosEncounterId = route.encounterId;
    if (route.week !== null) {
      controller.state.evangeliosWeekId = route.week;
      const wkMatch = String(route.week).match(/^s?0*(\d{1,2})$/);
      const wkNum = wkMatch ? Number(wkMatch[1]) || 1 : 1;
      controller.state.evangeliosQuarter = wkNum <= 13 ? "T1" : wkNum <= 26 ? "T2" : wkNum <= 39 ? "T3" : "T4";
    }

    win.EkovozMostrador = controller;
    win.EkovozStore = {
      get activeSheet() { return controller.state.activeSheet; },
      get activeModal() { return controller.state.activeModal; },
      get activeIntent() { return controller.state.activeIntent; },
      get appearanceTheme() { return controller.state.appearanceTheme; },
      get fontFamily() { return controller.state.fontFamily; },
      get fontScale() { return controller.state.fontScale; },
      get stealthMode() { return controller.state.stealthMode; },
      ...controller.store,
      setActiveIntent: controller.setActiveIntent, setAppearanceTheme: controller.setAppearanceTheme, setStealthMode: controller.setStealthMode,
      transitionSheet: (s) => controller.transitionSheet(s, doc), countVisibleSheets: () => controller.countVisibleSheets(doc),
    };
    win.selectSovereignBibleLang = async function selectSovereignBibleLang(langCode) { await controller.navigate({ lang: langCode }, doc); };

    applyInitialSurfaceModeFromUrl({ store: controller.store, state: controller.state, search: win.location?.search || "", doc, getEl: (id, d) => (d || doc)?.getElementById?.(id) || null });
    controller.bindDomEvents(doc);
    doc.documentElement?.setAttribute?.("data-ekovoz-boot-listeners", "ready");
    if (!controller.state.userTouchedSheet && route.authRequested) {
      controller.hydrateShareAndAuditDrawer?.(doc);
      const earlyAboutBtn = doc?.getElementById?.("btnOpenAboutGuidesVerify");
      if (typeof controller.state.openAuthenticityAuditModal === "function") controller.state.openAuthenticityAuditModal(earlyAboutBtn);
    }
    try {
    controller.state._evangeliosBootDefer = route.work === "evangelios";
    await controller.setUiLocale(route.ui, doc);
    controller.state._evangeliosBootDefer = false;
    if (route.work === "evangelios" && typeof controller.state.switchWork === "function") {
      controller.state.lang = route.lang; controller.state.evangeliosLang = route.lang;
      if (route.reg) controller.state.register = route.reg;
      if (route.ortho) controller.state.orthographyProfile = route.ortho;
      if (route.format) controller.state.paperFormat = route.format;
      await controller.dataLayer?.loadCatalog?.().catch(() => null);
      controller.renderStateToDom(doc, { syncUrl: false, pushUrl: false });
      await controller.state.switchWork("evangelios", doc, { pushHistory: false });
    } else {
      const earlySheetHydration = (!controller.state.userTouchedSheet && route.sheet && route.layer !== "studio" && !route.authRequested && !initialCompassTab)
        ? controller.transitionSheet(route.sheet, doc, { mode: "open", source: "boot", expectedIntentSeq: Number(controller.state.intentSeq || 0) }).catch(() => { })
        : null;
      if (route.work && route.work !== "biblia" && typeof controller.state.switchWork === "function") await controller.state.switchWork(route.work, doc, { pushHistory: false });
      await controller.navigate({
        lang: route.lang, book: parsedRef.bookCode, chapter: parsedRef.chapter || 1, verse: parsedRef.verse || 1,
        register: route.reg || undefined, orthographyProfile: route.ortho || undefined, paperFormat: route.format || "a4",
      }, doc);
      if (earlySheetHydration) await earlySheetHydration;
      if (route.blockedDraftWork) controller.syncUrlFromState(doc, { push: false });
    }

    if (!controller.state.userTouchedSheet) {
      applyInitialSurfaceModeFromUrl({ store: controller.store, state: controller.state, search: win.location?.search || "", doc, getEl: (id, d) => (d || doc)?.getElementById?.(id) || null });
      const currentBootSeq = Number(controller.state.intentSeq || 0);
      const explicitReadIntent = new URLSearchParams(String(win.location?.search || "").replace(/^\?/, "")).get("intent") === "read";
      const bootTargetSheet = route.sheet || (controller.state.activeIntent !== "read" && !explicitReadIntent && route.layer !== "studio" ? controller.state.activeIntent : null);
      controller.state._capabilityOwners = SINGLE_OWNER_CAPABILITY_MAP;
      const intentLayer = resolveCapabilityIntentLayer(controller.state.activeIntent || "read");
      doc?.body?.setAttribute?.("data-capability-intent-hops", String(intentLayer.maxHops));
      if (route.layer === "studio" && typeof controller.state.openStudioLayer === "function") {
        await controller.state.openStudioLayer({ activeTab: route.studioTab || "observatory" });
      } else if (route.authRequested) {
        controller.hydrateShareAndAuditDrawer?.(doc);
        const aboutBtn = doc?.getElementById?.("btnOpenAboutGuidesVerify");
        if (!doc?.getElementById?.("authenticityAuditDialog")?.open) {
          if (typeof controller.state.openAuthenticityAuditModal === "function") {
            controller.state.openAuthenticityAuditModal(aboutBtn);
          } else {
            aboutBtn?.click?.();
          }
        }
      } else if (initialCompassTab) {
        if (!doc?.getElementById?.("bibleCoordinateCompassModal")?.open) {
          doc?.getElementById?.("btnOpenCompass")?.click?.();
        }
        if (initialCompassTab === "concordance") doc?.getElementById?.("btnCompassTabConcordance")?.click?.();
        else if (initialCompassTab === "trails") doc?.getElementById?.("btnCompassTabTrails")?.click?.();
      } else if (bootTargetSheet) {
        await controller.transitionSheet(bootTargetSheet, doc, {
          mode: "open",
          source: "boot",
          expectedIntentSeq: currentBootSeq,
        });
      }
    }

    if (typeof win.addEventListener === "function") {
      win.addEventListener("popstate", async () => {
        const popRoute = parseInitialRouteAndLocale({
          search: win.location?.search || "",
          pathname: win.location?.pathname || "",
          defaultUi: controller.state.uiLocale || "en",
          defaultLang: controller.state.lang || resolveDefaultCorpusLangForUi(controller.state.uiLocale || "en"),
        });
        controller.state.previewWorks = Array.isArray(popRoute.previewWorks) ? popRoute.previewWorks : [];
        controller.state.previewParam = String(popRoute.previewParam || "");
        const popRef = parseBiblicalCoordinateReference(popRoute.ref) || {
          bookCode: controller.state.book,
          chapter: controller.state.chapter,
          verse: controller.state.verse,
        };
        controller.state.explicitPlateRequested = popRoute.plate !== null;
        if (popRoute.plate !== null) controller.state.activePlateIndex = popRoute.plate;
        if (popRoute.dicha !== null) controller.state.activeDichaIndex = popRoute.dicha;
        controller.state.evangeliosEncounterId = popRoute.encounterId || "";
        controller.state.evangeliosWeekId = popRoute.week || "";
        if (popRoute.format) controller.state.paperFormat = popRoute.format;
        if (popRoute.work === "evangelios") {
          controller.state.lang = popRoute.lang;
          controller.state.evangeliosLang = popRoute.lang;
          if (popRoute.reg) controller.state.register = popRoute.reg;
          if (popRoute.ortho) controller.state.orthographyProfile = popRoute.ortho;
          controller.renderStateToDom(doc, { syncUrl: false, pushUrl: false });
          if (controller.state.activeWork === "evangelios" && typeof controller.state.hydrateEvangeliosSection === "function") {
            await controller.state.hydrateEvangeliosSection("", popRoute.encounterId || popRoute.week || "");
          } else if (typeof controller.state.switchWork === "function") {
            await controller.state.switchWork("evangelios", doc, { pushHistory: false });
          }
        } else {
          await controller.navigate(
            {
              lang: popRoute.lang,
              book: popRef.bookCode,
              chapter: popRef.chapter || 1,
              verse: popRef.verse || 1,
              register: popRoute.reg || undefined,
              orthographyProfile: popRoute.ortho || undefined,
              paperFormat: popRoute.format || "a4",
              pushHistory: false,
            },
            doc,
          );
          if (popRoute.work && typeof controller.state.switchWork === "function") {
            await controller.state.switchWork(popRoute.work, doc, { pushHistory: false });
          }
        }
      });
    }

    } finally {
      doc.documentElement?.setAttribute?.("data-ekovoz-ready", "true");
      doc.body?.setAttribute?.("data-ekovoz-ready", "true");
    }

    return controller;
  }

  return { registerSovereignServiceWorker, bootBrowserMostrador };
}
