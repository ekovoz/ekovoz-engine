// --- [dom_projection_contracts.js] ---
// ============================================================================
// web/mostrador/dom_projection_contracts.js — VPL DOM Scope & Triple Closure
// Extracted from data_layer.js (SLICE-V2R-04 · D1-A+ · ∂(C)=0 · < 350 LOC)
// ============================================================================

/**
 * Contratos de alcance VPL (`scopeRoot`) para anclas estáticas del Mostrador (`D1-B++` / `GOLD-647`):
 * Cada selector debe existir físicamente en `web/index.html` y ser descendiente estricto de `scopeRoot`.
 */
export const MOSTRADOR_DOM_SCOPE_CONTRACTS = [
  { id: "rosettaSearchInput", intent: "study", selector: "#rosettaSearchInput", scopeRoot: "#bibleEasyDrawerPanel" },
  { id: "rosettaExplorerResultsRows", intent: "study", selector: "#rosettaExplorerResultsRows", scopeRoot: "#bibleEasyDrawerPanel" },
  { id: "socraticElicitorContainer", intent: "workshop", selector: "#socraticElicitorContainer", scopeRoot: "#bibleFieldWorkshopSheet" },
  { id: "cascadeImpactPreviewList", intent: "workshop", selector: "#cascadeImpactPreviewList", scopeRoot: "#bibleFieldWorkshopSheet" },
  { id: "tallerArtifactsCatalog", intent: "workshop", selector: "#tallerArtifactsCatalog", scopeRoot: "#bibleFieldWorkshopSheet" },
  { id: "uncertaintyQueue60Panel", intent: "workshop", selector: "#tallerArtifactsDynamicList", scopeRoot: "#bibleFieldWorkshopSheet" },
  { id: "tier3aDialectContinuumPanel", intent: "workshop", selector: "#tallerArtifactsDynamicList", scopeRoot: "#bibleFieldWorkshopSheet" },
];

/**
 * Esquema declarativo de Triple Clausura de Proveniencia (`D1-A+` / `D1-B++`..`D4-B++` / `ARB-EKOVOZ-61` / `GOLD-647`):
 * Asocia cada uno de los 8 artefactos compilados por `xtask build-web-data` con sus claves requeridas y los
 * selectores DOM donde deben proyectarse en la superficie activa (0 banderas `allowDynamicInCorpus`).
 */
export const ARTIFACT_PROJECTION_SCHEMA = [
  {
    intent: "study",
    artifact: "web/data/pericopes_and_glosses.json",
    requiredKeys: [
      "chapter_pericopes",
      "cultural_glosses",
      "felices_12_dichas",
      "felices_28_plates",
      "life_trails",
      "masoretic_and_gospel_pericopes",
    ],
    targetSelectors: ["#bibleEasyDrawer", "#bibleChapterPericopesRibbon"],
    domSlots: ["#bibleEasyDrawer", "#bibleChapterPericopesRibbon"],
  },
  {
    intent: "workshop",
    artifact: "web/data/elicitation_ladder_250.json",
    requiredKeys: [
      "estimated_native_speaker_hours",
      "floor_1_sentence_spec",
      "items",
      "reference_tier1",
      "single_sentence_unlocked_floor",
      "tier3a_continuums",
      "total_sentences",
    ],
    targetSelectors: ["#bibleFieldWorkshopSheet", "#tallerArtifactsDynamicList"],
    domSlots: ["#bibleFieldWorkshopSheet", "#tallerArtifactsDynamicList"],
  },
  {
    intent: "workshop",
    artifact: "web/data/field_workshop_stp.json",
    requiredKeys: [
      "canonical_5_ot_translation_waves",
      "external_audit_8_locks",
      "key_terms_glossary",
      "sister_works_cascade_sync",
      "stp_ot_lexicon_600",
      "stp_vso_classifier_phrase",
      "strong_concordance_counts",
      "taller_cc0_artifacts",
      "top_uncertainty_queue",
      "typology_rule",
    ],
    targetSelectors: [
      "#socraticElicitorContainer",
      "#cascadeImpactPreviewList",
      "#tallerArtifactsDynamicList",
      "#tallerArtifactsCatalog",
    ],
    domSlots: [
      "#socraticElicitorContainer",
      "#cascadeImpactPreviewList",
      "#tallerArtifactsDynamicList",
      "#tallerArtifactsCatalog",
    ],
  },
  {
    intent: "read",
    artifact: "web/data/book_names/es.json",
    requiredKeys: ["books", "lang", "name_source", "nsm_subtitle"],
    targetSelectors: ["#bibleSelectBook", "#btnOpenCompass", "#bibleCoordinateCompassGrid"],
    domSlots: ["#bibleSelectBook", "#btnOpenCompass", "#bibleCoordinateCompassGrid"],
  },
  {
    intent: "print",
    artifact: "web/data/editorial_profiles.json",
    requiredKeys: [
      "branch_profiles_12",
      "canonical_80_blocks_catalog",
      "canonical_9_plus_2_editions",
      "canonical_9_toml_profiles",
      "pocket_refuge_4_sheets_spec",
      "print_profiles_14",
      "typology_profiles_16",
    ],
    targetSelectors: ["#bibleOrthographyPills", "#biblePrintEditionsSheet"],
    domSlots: ["#bibleOrthographyPills", "#biblePrintEditionsSheet"],
  },
  {
    intent: "study",
    artifact: "web/shards/philology_rosetta_index.json",
    requiredKeys: [
      "canonical_metrology_units",
      "canonical_tsk_echoes",
      "consonantal_root_families",
      "empirical_hg_pairs_total",
      "ketiv_qere_residuals",
      "lxx_mt_cognate_bridge",
      "strong_lexicon_seed_total",
      "verse_specific_tsk_echoes",
      "versification_eng_org",
    ],
    targetSelectors: ["#rosettaSearchInput", "#rosettaExplorerResultsRows", "#bibleEasyDrawer"],
    domSlots: ["#rosettaSearchInput", "#rosettaExplorerResultsRows", "#bibleEasyDrawer"],
  },
  {
    intent: "study",
    artifact: "web/data/diachronic_register_es.json",
    requiredKeys: [
      "book_vectors_66",
      "corpus_summary",
      "intergenerational_core_rules",
      "register_audit_baseline",
      "tier1_archaic_lexicon",
      "tier2_morphological_rules",
      "tier3_postverbal_enclitics",
      "total_verses_audited",
    ],
    targetSelectors: ["#bibleAnalyticalThermometerPanel", "#diachronicSubstitutionsDetails"],
    domSlots: ["#bibleAnalyticalThermometerPanel", "#diachronicSubstitutionsDetails"],
  },
  {
    intent: "share",
    artifact: "web/wasm/wasm_manifest.json",
    requiredKeys: ["modules"],
    targetSelectors: ["#editorialAuditStatusPanel"],
    domSlots: ["#editorialAuditStatusPanel"],
  },
  {
    intent: "study",
    artifact: "web/data/annotation_index_report.json",
    requiredKeys: [
      "index_sha256",
      "ratios",
      "residuals_by_kind",
      "residuals_sha256",
      "sources",
      "thresholds",
      "totals",
    ],
    targetSelectors: ["#bibleAnalyticalThermometerPanel", "#wfstAndScriptioContinuaHost"],
    domSlots: ["#bibleAnalyticalThermometerPanel", "#wfstAndScriptioContinuaHost"],
  },
  {
    intent: "study",
    artifact: "web/data/blind_calibration_report.json",
    requiredKeys: [
      "book_usfm",
      "char_f2",
      "chrf_plus_plus",
      "lang_code",
      "length_ratio_gale_church",
      "macro_family",
      "mattr_50",
      "passes_release_gate",
      "word_f2",
    ],
    targetSelectors: ["#bibleAnalyticalThermometerPanel", "#wfstAndScriptioContinuaHost"],
    domSlots: ["#bibleAnalyticalThermometerPanel", "#wfstAndScriptioContinuaHost"],
  },
  {
    intent: "read",
    artifact: "web/data/catalog.json",
    requiredKeys: [
      "book_order",
      "languages",
      "verse_counts",
      "ekpack_languages_21",
      "workshop_langs",
      "tier3_portion_languages",
    ],
    targetSelectors: ["#bibleSelectBook", "#bibleVerifiedCorpusPills"],
    domSlots: ["#bibleSelectBook", "#bibleVerifiedCorpusPills"],
  },
  {
    intent: "share",
    artifact: "web/data/master_census_summary.json",
    requiredKeys: [
      "canonical_books",
      "canonical_chapters",
      "canonical_verses",
      "canonical_blocks",
      "macro_regions_12",
      "stp_ledger_summary",
      "total_living_languages",
    ],
    targetSelectors: ["#bibleShareAndAuditSheet", "#editorialAuditStatusPanel"],
    domSlots: ["#bibleShareAndAuditSheet", "#editorialAuditStatusPanel"],
  },
  {
    intent: "share",
    artifact: "web/data/offline_packs_catalog.json",
    requiredKeys: [
      "available_pack_langs",
      "pack_mounts",
      "packs",
    ],
    targetSelectors: ["#bibleShareAndAuditSheet", "#offlinePacksCatalogPanel"],
    domSlots: ["#bibleShareAndAuditSheet", "#offlinePacksCatalogPanel"],
  },
  {
    intent: "share",
    artifact: "web/data/fonts_zst_manifest.json",
    requiredKeys: [
      "bundleBytes",
      "codec",
      "fonts",
      "mount",
    ],
    targetSelectors: ["#bibleShareAndAuditSheet", "#tanda-offline-font-notice"],
    domSlots: ["#bibleShareAndAuditSheet", "#tanda-offline-font-notice"],
  },
];

/**
 * Verifica mediante autómata de pila VPL (Alur & Madhusudan, JACM 2009 · `D1-B++` · `GOLD-647`)
 * que cada selector en `bindings` exista físicamente en `indexHtmlContent` y esté contenido
 * jerárquicamente dentro de su `scopeRoot` (`forall b, b.scopeRoot in Anc(b.selector)`).
 */
export function verifyVplDomScopeContainment(
  indexHtmlContent = "",
  bindings = MOSTRADOR_DOM_SCOPE_CONTRACTS,
) {
  const html = String(indexHtmlContent || "");
  const stack = [];
  const ancestorMap = new Map();
  const tagRegex = /<\/?([a-zA-Z0-9-]+)([^>]*)>/g;
  const voidTags = new Set([
    "area", "base", "br", "col", "embed", "hr", "img", "input",
    "link", "meta", "param", "source", "track", "wbr",
  ]);

  let match;
  while ((match = tagRegex.exec(html)) !== null) {
    const fullMatch = match[0];
    const tagName = match[1].toLowerCase();
    const attrs = match[2] || "";
    const isClosing = fullMatch.startsWith("</");
    const isSelfClosing = fullMatch.endsWith("/>") || voidTags.has(tagName);

    if (isClosing) {
      for (let i = stack.length - 1; i >= 0; i -= 1) {
        if (stack[i].tag === tagName) {
          stack.length = i;
          break;
        }
      }
      continue;
    }

    const idMatch = attrs.match(/\bid\s*=\s*["']([^"']+)["']/i);
    const elemId = idMatch ? `#${idMatch[1].trim()}` : null;
    if (elemId) {
      const ancestors = stack.filter((s) => s.id).map((s) => s.id);
      ancestorMap.set(elemId, ancestors);
    }

    if (!isSelfClosing) {
      stack.push({ tag: tagName, id: elemId });
    }
  }

  const violations = [];
  for (const b of bindings || []) {
    const selector = String(b?.selector || "").trim();
    const scopeRoot = String(b?.scopeRoot || "document").trim();
    if (!selector.startsWith("#")) continue;
    if (!ancestorMap.has(selector)) {
      violations.push({ selector, scopeRoot, reason: "missing_in_html" });
      continue;
    }
    if (scopeRoot && scopeRoot !== "document" && scopeRoot.startsWith("#")) {
      const ancestors = ancestorMap.get(selector) || [];
      if (!ancestors.includes(scopeRoot)) {
        violations.push({
          selector,
          scopeRoot,
          ancestors,
          reason: "scope_root_not_ancestor",
        });
      }
    }
  }

  return {
    ok: violations.length === 0,
    violations,
    totalChecked: Array.isArray(bindings) ? bindings.length : 0,
  };
}

/**
 * Verifica algebraicamente la Triple Clausura de Proveniencia `N[X] \ {0}` (`D1-A+` / `D1-B++`):
 * 1. Todo selector `#id` en `domBindings`, `MOSTRADOR_DOM_SCOPE_CONTRACTS` y `ARTIFACT_PROJECTION_SCHEMA`
 *    existe físicamente en `htmlSource` (0 exenciones dinámicas).
 * 2. Toda clave en `requiredKeys` de `ARTIFACT_PROJECTION_SCHEMA` es consumida en `controllerCorpus`.
 */
export function verifyArtifactProjectionClosure({
  htmlSource = "",
  domBindings = [],
  controllerCorpus = "",
} = {}) {
  const html = String(htmlSource || "");
  const corpus = String(controllerCorpus || "");
  const missingDomIds = [];
  const checkedSelectors = new Set();

  const checkSelector = (sel) => {
    const clean = String(sel || "").trim();
    if (!clean.startsWith("#") || checkedSelectors.has(clean)) return;
    checkedSelectors.add(clean);
    const id = clean.slice(1);
    const inHtml = html.includes(`id="${id}"`) || html.includes(`id='${id}'`);
    if (!inHtml) {
      missingDomIds.push(clean);
    }
  };

  if (Array.isArray(domBindings)) {
    for (const b of domBindings) {
      if (typeof b === "string") checkSelector(b);
      else if (b && b.selector) checkSelector(b.selector);
    }
  } else if (domBindings && typeof domBindings === "object") {
    for (const sel of Object.keys(domBindings)) {
      checkSelector(sel);
    }
  }

  for (const sc of MOSTRADOR_DOM_SCOPE_CONTRACTS) {
    checkSelector(sc.selector);
  }

  for (const entry of ARTIFACT_PROJECTION_SCHEMA) {
    for (const sel of entry.targetSelectors || []) {
      checkSelector(sel);
    }
  }

  const vplScope = verifyVplDomScopeContainment(html, MOSTRADOR_DOM_SCOPE_CONTRACTS);

  const unprojectedKeys = [];
  for (const entry of ARTIFACT_PROJECTION_SCHEMA) {
    for (const key of entry.requiredKeys || []) {
      if (!corpus.includes(key)) {
        unprojectedKeys.push(`${entry.artifact}:${key}`);
      }
    }
  }

  return {
    ok: missingDomIds.length === 0 && unprojectedKeys.length === 0 && vplScope.ok,
    missingDomIds,
    unprojectedKeys,
    scopeViolations: vplScope.violations,
  };
}

export const SINGLE_OWNER_CAPABILITY_CONTRACTS = Object.freeze({
  print_action_ribbon: {
    canonicalOwner: "#btnOpenPrintEditionsSheet",
    forbiddenDuplicateSelectors: ["#btnStageRibbonShareOffline", "#printFirstStageRibbon"],
    maxPrimaryCtas: 1,
    zeroEmptyVisibleHosts: true,
  },
  authenticity_verification: {
    canonicalOwner: "#shareAuthenticityUnifiedCard",
    forbiddenDuplicateSelectors: ["#authenticityDuplicateBanner"],
    zeroEmptyVisibleHosts: true,
  },
  study_philology_roots: {
    canonicalOwner: "#bibleEasyDrawerPanel",
    forbiddenDuplicateSelectors: [],
    requiredSurfaceIds: ["#wfstAndScriptioContinuaHost", "#bibleAnalyticalThermometerPanel"],
  },
  share_portability_research: {
    canonicalOwner: "#vaultStorageManagerHost",
    forbiddenDuplicateSelectors: [],
    requiredArtifacts: ["llms-full.txt", "llms.txt", "downloads_manifest.json"],
  },
});

export function auditSingleOwnerContract(htmlSource = "") {
  const html = String(htmlSource || "");
  const duplicateForbidden = [];
  for (const [key, spec] of Object.entries(SINGLE_OWNER_CAPABILITY_CONTRACTS)) {
    for (const sel of spec.forbiddenDuplicateSelectors || []) {
      const id = String(sel).replace(/^#/, "");
      if (id && (html.includes(`id="${id}"`) || html.includes(`id='${id}'`))) {
        duplicateForbidden.push({ contract: key, selector: sel });
      }
    }
  }
  return { ok: duplicateForbidden.length === 0, duplicateForbidden };
}

export const INTENT_CAPABILITY_CONTRACT = Object.freeze({
  exit_print: { maxHops: 2, sheet: "print", capabilities: ["dose1_sheets_around_verse", "print_unified_options_v3"] },
  exit_offline: { maxHops: 2, sheet: "share", capabilities: ["offline_quine_usb"] },
  language_picker: { maxHops: 1, sheet: null, capabilities: ["reading_language_selector", "polyglot_picker_window_36"] },
  study_context: { maxHops: 2, sheet: "study", capabilities: ["study_14col_drawer", "rosetta_strata"] },
  workshop_collaborator: { maxHops: 2, sheet: "field", capabilities: ["workshop_cascade", "census_7164"] },
  authenticity_cc0: { maxHops: 2, sheet: "share", capabilities: ["ed25519_provenance", "berne_15_3"] },
});

export function resolveCapabilityIntentLayer(intentKey = "read") {
  const key = String(intentKey || "read").trim().toLowerCase();
  if (key === "print") return INTENT_CAPABILITY_CONTRACT.exit_print;
  if (key === "share" || key === "offline") return INTENT_CAPABILITY_CONTRACT.exit_offline;
  if (key === "study") return INTENT_CAPABILITY_CONTRACT.study_context;
  if (key === "field" || key === "workshop" || key === "improve") return INTENT_CAPABILITY_CONTRACT.workshop_collaborator;
  return { maxHops: 1, sheet: null, capabilities: ["async_chapter_viewport", "epistemic_seal_badge"] };
}

// --- [dom_patch.js] ---
// ============================================================================
// web/mostrador/dom_patch.js — Micro-motor L0 declarativo sin dependencias
// Decisiones D7-R6A (7A) + D8-R6A (8A) · LCOM4 = 1, out_deg = 0.
// Síntesis de node-delta (parcheo por clave sin destruir foco) + delegate.js
// (delegación [data-action] con AbortController, cero flags _*Bound en nodos).
// ============================================================================

const SURFACE_ACTION_CONTROLLERS = new WeakMap();

/**
 * Updates textContent and attributes on matched selectors inside rootEl without innerHTML.
 */
export function patchTextAndAttrs(rootEl, entries = []) {
  if (!rootEl || !Array.isArray(entries)) return 0;
  let updated = 0;
  for (const entry of entries) {
    if (!entry) continue;
    const target =
      entry.selector && typeof rootEl.querySelector === "function"
        ? rootEl.querySelector(entry.selector)
        : entry.id && typeof rootEl.getElementById === "function"
          ? rootEl.getElementById(entry.id)
          : entry.el || rootEl;
    if (!target) continue;
    if ("text" in entry && entry.text !== undefined) {
      const nextText = String(entry.text);
      if (target.textContent !== nextText) target.textContent = nextText;
    }
    if (entry.attrs && typeof entry.attrs === "object" && typeof target.setAttribute === "function") {
      for (const [k, v] of Object.entries(entry.attrs)) {
        if (v === null || v === undefined || v === false) {
          target.removeAttribute?.(k);
        } else {
          const valStr = v === true ? "true" : String(v);
          if (target.getAttribute?.(k) !== valStr) target.setAttribute(k, valStr);
        }
      }
    }
    if ("hidden" in entry && typeof entry.hidden === "boolean") {
      target.hidden = entry.hidden;
    }
    updated += 1;
  }
  return updated;
}

/**
 * Reconciles keyed child elements in-place inside containerEl, preserving node identity and focus.
 */
export function reconcileKeyedList(containerEl, items = [], getKey, createEl, patchEl) {
  if (!containerEl || typeof getKey !== "function") return [];
  const docRef = containerEl.ownerDocument || (typeof document !== "undefined" ? document : null);
  const supportsDomChildren =
    typeof containerEl.appendChild === "function" &&
    typeof containerEl.insertBefore === "function" &&
    (Array.isArray(containerEl.children) || typeof containerEl.childNodes?.length === "number") &&
    docRef &&
    typeof docRef.createElement === "function";

  if (!supportsDomChildren) {
    const out = [];
    for (let i = 0; i < items.length; i += 1) {
      const el = createEl(items[i], i, docRef);
      if (el && typeof patchEl === "function") patchEl(el, items[i], i);
      out.push(el);
    }
    containerEl._reconciledItemsCount = out.length;
    return out;
  }

  const existingByKey = new Map();
  const prevChildren = Array.from(containerEl.children || []);
  for (const child of prevChildren) {
    const k = child?.getAttribute?.("data-key") || child?.dataset?.key;
    if (k !== undefined && k !== null && k !== "") existingByKey.set(String(k), child);
  }

  const nextNodes = [];
  const seenKeys = new Set();
  for (let i = 0; i < items.length; i += 1) {
    const item = items[i];
    const key = String(getKey(item, i));
    seenKeys.add(key);
    let node = existingByKey.get(key);
    if (!node) {
      node = createEl(item, i, docRef);
      if (node && typeof node.setAttribute === "function") node.setAttribute("data-key", key);
    }
    if (node && typeof patchEl === "function") patchEl(node, item, i);
    if (node) nextNodes.push(node);
  }

  for (const child of prevChildren) {
    const k = child?.getAttribute?.("data-key") || child?.dataset?.key;
    if (!k || !seenKeys.has(String(k))) {
      child.remove?.();
    }
  }

  for (let i = 0; i < nextNodes.length; i += 1) {
    const node = nextNodes[i];
    const currentAt = containerEl.children?.[i] || null;
    if (currentAt !== node) {
      containerEl.insertBefore(node, currentAt);
    }
  }
  return nextNodes;
}

/**
 * Binds one delegated handler per surface root for `[data-action]` events via AbortController.
 */
export function bindSurfaceActions(rootEl, handlers = {}, opts = {}) {
  if (!rootEl || typeof rootEl.addEventListener !== "function") return () => {};
  const scopeKey = String(opts.scope || "default");
  let scopeMap = SURFACE_ACTION_CONTROLLERS.get(rootEl);
  if (!scopeMap) {
    scopeMap = new Map();
    SURFACE_ACTION_CONTROLLERS.set(rootEl, scopeMap);
  }
  const prevCtrl = scopeMap.get(scopeKey);
  if (prevCtrl && typeof prevCtrl.abort === "function") prevCtrl.abort();

  const ctrl = typeof AbortController === "function" ? new AbortController() : null;
  if (ctrl) scopeMap.set(scopeKey, ctrl);

  const eventTypes = Array.isArray(opts.events) && opts.events.length > 0 ? opts.events : ["click", "change", "input"];
  const actionAttr = String(opts.actionAttr || "data-action");
  const actionNames = Object.keys(handlers);
  const dispatch = (evt) => {
    const rawTarget = evt?.target || evt?.currentTarget || rootEl;
    const actionEl =
      rawTarget && typeof rawTarget.closest === "function"
        ? rawTarget.closest(`[${actionAttr}]`)
        : rawTarget?.getAttribute?.(actionAttr)
          ? rawTarget
          : rootEl?.getAttribute?.(actionAttr)
            ? rootEl
            : null;
    const actionName = actionEl?.getAttribute?.(actionAttr);
    let handler = actionName ? handlers[actionName] : null;
    if (!handler && actionNames.length === 1 && (!evt || (!evt?.target?.closest && !evt?.target?.getAttribute))) {
      handler = handlers[actionNames[0]];
    }
    if (typeof handler === "function") {
      handler(evt, actionEl || rootEl);
    }
  };

  for (const evType of eventTypes) {
    rootEl.addEventListener(evType, dispatch, ctrl ? { signal: ctrl.signal } : false);
  }
  return () => {
    ctrl?.abort();
    if (!ctrl && typeof rootEl.removeEventListener === "function") {
      for (const evType of eventTypes) rootEl.removeEventListener(evType, dispatch);
    }
  };
}

/**
 * Writes state patches strictly through ctx.store when present, keeping test mocks compatible.
 */
export function patchStoreState(ctx, patch = {}, domain = "*") {
  if (!patch || typeof patch !== "object") return false;
  if (ctx?.store && typeof ctx.store.setState === "function") {
    return ctx.store.setState(patch, domain);
  }
  if (ctx?.state && typeof ctx.state === "object") {
    Object.assign(ctx.state, patch);
    return true;
  }
  return false;
}

/**
 * Latest-wins async slot runner (`lite-stream` 3-path structural cleanup + AbortSignal, `D4-R12`).
 * Prevents stale await chains (e.g. Taller init or background PDF workers) from overwriting newer state (L0 guard)
 */
export function createLatestSlotRunner() {
  const active = new Map();
  const abort = (slotKey) => {
    const key = String(slotKey || "default");
    const prev = active.get(key);
    if (prev) {
      prev.controller?.abort();
      active.delete(key);
    }
  };
  const abortAll = () => {
    for (const entry of active.values()) {
      entry.controller?.abort();
    }
    active.clear();
  };
  const activeGeneration = (slotKey) => active.get(String(slotKey || "default"))?.gen || 0;
  const run = async (slotKey, taskFn) => {
    const key = String(slotKey || "default");
    const prev = active.get(key);
    const nextGen = (prev?.gen || 0) + 1;
    if (prev?.controller) prev.controller.abort();
    const controller = typeof AbortController === "function" ? new AbortController() : null;
    const entry = { gen: nextGen, controller };
    active.set(key, entry);
    try {
      const res = await taskFn(controller?.signal || null, () => active.get(key)?.gen === nextGen);
      if (active.get(key)?.gen !== nextGen) return null;
      return res;
    } finally {
      if (active.get(key) === entry) {
        active.delete(key);
      }
    }
  };
  return { run, abort, abortAll, activeGeneration };
}

// --- [mobile_dock_and_overlay_guard.js] ---
// ============================================================================
// web/mostrador/mobile_dock_and_overlay_guard.js — Dock Móvil, Menú ⋯ Más y
// Guard Top-Layer (y14e/portal: AbortController + saveAttributes/restoreAttributes)
// ============================================================================

const DEFAULT_INERT_REGIONS = Object.freeze([
  "bibleSovereignSection",
  "felicesSovereignSection",
  "evangeliosSovereignSection",
  "siteGlobalFooter",
]);

const INERT_REGION_LOCKS = new WeakMap();

export function acquireInertRegion(el) {
  if (!el) return 0;
  const entry = INERT_REGION_LOCKS.get(el);
  if (entry) {
    entry.count += 1;
    el.inert = true;
    el.setAttribute?.("aria-hidden", "true");
    return entry.count;
  }
  INERT_REGION_LOCKS.set(el, {
    count: 1,
    inert: Boolean(el.inert),
    ariaHidden: typeof el.getAttribute === "function" ? el.getAttribute("aria-hidden") : null,
  });
  el.inert = true;
  el.setAttribute?.("aria-hidden", "true");
  return 1;
}

export function releaseInertRegion(el) {
  if (!el) return 0;
  const entry = INERT_REGION_LOCKS.get(el);
  if (!entry) return 0;
  entry.count -= 1;
  if (entry.count > 0) return entry.count;
  INERT_REGION_LOCKS.delete(el);
  el.inert = Boolean(entry.inert);
  if (entry.ariaHidden === null || entry.ariaHidden === undefined) {
    el.removeAttribute?.("aria-hidden");
  } else {
    el.setAttribute?.("aria-hidden", entry.ariaHidden);
  }
  return 0;
}

export function getInertRegionRefCount(el) {
  return el ? INERT_REGION_LOCKS.get(el)?.count || 0 : 0;
}

export function releaseAllTrackedRegions(heldSet) {
  for (const el of heldSet) {
    releaseInertRegion(el);
  }
  heldSet.clear();
}

export function bindMobileDockAndOverlayGuard({
  targetDoc = null,
  getEl = null,
  state = {},
  closeAppearancePopover = null,
  syncBodyWorkAndOverlayAttrs = null,
  regionIds = DEFAULT_INERT_REGIONS,
} = {}) {
  const doc = targetDoc || globalThis.document;
  if (!doc || typeof getEl !== "function") return () => { };
  doc._mobileDockOverlayAc?.abort?.();
  const ac = new AbortController();
  doc._mobileDockOverlayAc = ac;
  const heldRegions = new Set();

  const moreBtn = getEl("btnMoreWorkActions", doc);
  const morePop = getEl("moreWorkActionsPopover", doc);
  const syncMoreLabel = () => {
    if (!moreBtn) return;
    const isEn = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
    const label = isEn ? "More" : "Más";
    const spanText = moreBtn.querySelector?.("[data-more-label]");
    if (spanText) spanText.textContent = label;
    else if (!moreBtn.innerHTML?.includes?.("<svg")) moreBtn.textContent = `⋯ ${label}`;
    moreBtn.setAttribute?.("aria-label", isEn ? "More tools and portals" : "Más herramientas y portales");
  };
  syncMoreLabel();
  state.closeMoreWorkActionsPopover = () => closeMorePopover({ restoreFocus: false });

  const applyBackgroundInert = (active) => {
    if (!active) {
      releaseAllTrackedRegions(heldRegions);
      return;
    }
    for (const id of regionIds) {
      const el = getEl(id, doc);
      if (el && el.hidden !== true && !heldRegions.has(el)) {
        heldRegions.add(el);
        acquireInertRegion(el);
      }
    }
  };

  const closeMorePopover = ({ restoreFocus = false } = {}) => {
    if (!morePop || morePop.hidden) return;
    morePop.hidden = true;
    morePop.setAttribute?.("hidden", "");
    moreBtn?.setAttribute?.("aria-expanded", "false");
    if (state.activeModal === "more") state.activeModal = null;
    doc?.body?.setAttribute?.("data-more-actions-open", "false");
    applyBackgroundInert(false);
    syncBodyWorkAndOverlayAttrs?.(doc);
    if (restoreFocus && typeof moreBtn?.focus === "function") {
      try { moreBtn.focus(); } catch { }
    }
  };

  const openMorePopover = () => {
    if (!morePop) return;
    closeAppearancePopover?.();
    const langDlg = getEl("languagePickerDialog", doc);
    if (langDlg?.open) langDlg.close?.();
    const corpusDrawer = getEl("bibleLanguageAndRegisterDrawer", doc);
    if (corpusDrawer) corpusDrawer.open = false;
    morePop.hidden = false;
    morePop.removeAttribute?.("hidden");
    if (morePop.style) {
      morePop.style.zIndex = "110";
    }
    moreBtn?.setAttribute?.("aria-expanded", "true");
    state.activeModal = "more";
    doc?.body?.setAttribute?.("data-more-actions-open", "true");
    applyBackgroundInert(true);
    syncBodyWorkAndOverlayAttrs?.(doc);
  };

  if (moreBtn && typeof moreBtn.addEventListener === "function") {
    moreBtn.addEventListener("click", (ev) => {
      ev?.preventDefault?.();
      ev?.stopPropagation?.();
      if (!morePop) return;
      if (morePop.hidden) openMorePopover();
      else closeMorePopover({ restoreFocus: false });
    }, { signal: ac.signal });
  }

  if (morePop && typeof morePop.addEventListener === "function") {
    morePop.addEventListener("click", (ev) => {
      if (ev?.target?.closest?.("button, a")) {
        closeMorePopover({ restoreFocus: false });
      }
    }, { signal: ac.signal });
  }

  if (typeof doc.addEventListener === "function") {
    doc.addEventListener("keydown", (ev) => {
      if (ev?.key === "Escape" && morePop && !morePop.hidden) {
        closeMorePopover({ restoreFocus: true });
      }
    }, { signal: ac.signal });
    doc.addEventListener("click", (ev) => {
      const tgt = ev?.target;
      const isMoreBtn = tgt === moreBtn || Boolean(moreBtn?.contains?.(tgt)) || Boolean(tgt?.closest?.("#btnMoreWorkActions"));
      if (
        morePop &&
        !morePop.hidden &&
        !isMoreBtn &&
        !morePop.contains?.(tgt)
      ) {
        closeMorePopover({ restoreFocus: false });
      }
    }, { signal: ac.signal });
  }

  return () => {
    closeMorePopover({ restoreFocus: false });
    releaseAllTrackedRegions(heldRegions);
    if (state.closeMoreWorkActionsPopover) state.closeMoreWorkActionsPopover = null;
    ac.abort();
  };
}

// --- [roving_and_master_detail.js] ---
// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D5-HIG15 (5B+) · D8-HIG15 (8B+) | roving_and_master_detail.js]
// web/mostrador/roving_and_master_detail.js — Roving Tabindex WAI-ARIA + Maestro-Detalle
// LCOM4=1: componente único cohesivo para navegación con flechas (Home/End, salto de
// deshabilitados, 0 MutationObserver) y proyección Maestro-Detalle de ficha única.
// ============================================================================

const ROVING_CONTROLLERS = new WeakMap();
const DEFAULT_ROVING_SELECTOR = '[role="tab"], button, [data-roving-item]';

function escapeMdHtml(raw = "") {
  return String(raw ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function isItemEnabled(el) {
  if (!el) return false;
  if (el.disabled === true || el.hidden === true) return false;
  if (el.getAttribute?.("aria-disabled") === "true") return false;
  if (el.hasAttribute?.("disabled") || el.hasAttribute?.("hidden")) return false;
  return true;
}

function getAllItems(containerEl, selector = DEFAULT_ROVING_SELECTOR) {
  if (!containerEl || typeof containerEl.querySelectorAll !== "function") return [];
  return Array.from(containerEl.querySelectorAll(selector) || []);
}

function resolveInitialFocusIdx(items) {
  const activeIdx = items.findIndex(
    (el) =>
      isItemEnabled(el) &&
      (el.getAttribute?.("aria-selected") === "true" ||
        el.getAttribute?.("aria-pressed") === "true" ||
        el.getAttribute?.("aria-current") === "true" ||
        el.getAttribute?.("data-roving-active") === "true" ||
        el.getAttribute?.("tabindex") === "0"),
  );
  if (activeIdx >= 0) return activeIdx;
  return items.findIndex((el) => isItemEnabled(el));
}

function applyTabindex(items, activeIdx) {
  items.forEach((el, idx) => {
    const val = idx === activeIdx ? "0" : "-1";
    if (typeof el.setAttribute === "function") el.setAttribute("tabindex", val);
    else el.tabIndex = idx === activeIdx ? 0 : -1;
  });
}

/**
 * Enlaza roving tabindex WAI-ARIA sobre `containerEl` sin usar `MutationObserver`.
 * Soporta `ArrowLeft`/`ArrowRight` (y `ArrowUp`/`ArrowDown` si vertical/both), `Home` y `End`,
 * saltando automáticamente elementos `disabled`, `hidden` o `aria-disabled="true"`.
 */
export function attachRovingTabindex(containerEl, selector = DEFAULT_ROVING_SELECTOR, options = {}) {
  if (!containerEl || typeof containerEl.addEventListener !== "function") return null;
  const prev = ROVING_CONTROLLERS.get(containerEl);
  if (prev && typeof prev.destroy === "function") prev.destroy();

  const orientation = options.orientation || "horizontal";
  const wrap = options.wrap !== false;

  const refresh = (preferredIdx = null) => {
    const items = getAllItems(containerEl, selector);
    if (!items.length) return -1;
    const idx =
      Number.isInteger(preferredIdx) && preferredIdx >= 0 && preferredIdx < items.length && isItemEnabled(items[preferredIdx])
        ? preferredIdx
        : resolveInitialFocusIdx(items);
    applyTabindex(items, idx);
    return idx;
  };

  const focusItemAt = (items, targetIdx, event = null) => {
    if (!items.length || targetIdx < 0 || targetIdx >= items.length) return false;
    const target = items[targetIdx];
    if (!isItemEnabled(target)) return false;
    applyTabindex(items, targetIdx);
    target.focus?.();
    if (typeof options.onFocus === "function") options.onFocus(target, targetIdx, event);
    if (options.activateOnArrow) {
      if (typeof options.onSelect === "function") options.onSelect(target, targetIdx, event);
      else target.click?.();
    }
    return true;
  };

  const moveStep = (items, currentIdx, delta, event) => {
    const len = items.length;
    if (!len) return false;
    for (let step = 1; step <= len; step += 1) {
      let nextIdx = currentIdx + delta * step;
      if (wrap) nextIdx = ((nextIdx % len) + len) % len;
      if (nextIdx < 0 || nextIdx >= len) return false;
      if (isItemEnabled(items[nextIdx])) {
        return focusItemAt(items, nextIdx, event);
      }
    }
    return false;
  };

  const onKeyDown = (event) => {
    const key = event?.key;
    const allowH = orientation === "horizontal" || orientation === "both";
    const allowV = orientation === "vertical" || orientation === "both";
    const isNext = (allowH && key === "ArrowRight") || (allowV && key === "ArrowDown");
    const isPrev = (allowH && key === "ArrowLeft") || (allowV && key === "ArrowUp");
    const isHome = key === "Home";
    const isEnd = key === "End";
    if (!isNext && !isPrev && !isHome && !isEnd) return;

    const items = getAllItems(containerEl, selector);
    if (!items.length) return;
    const activeEl = event.target?.closest?.(selector) || containerEl.ownerDocument?.activeElement;
    let currentIdx = items.indexOf(activeEl);
    if (currentIdx < 0) currentIdx = resolveInitialFocusIdx(items);

    let handled = false;
    if (isNext) handled = moveStep(items, Math.max(0, currentIdx), 1, event);
    else if (isPrev) handled = moveStep(items, Math.max(0, currentIdx), -1, event);
    else if (isHome) handled = focusItemAt(items, items.findIndex((el) => isItemEnabled(el)), event);
    else if (isEnd) {
      let lastIdx = -1;
      for (let i = items.length - 1; i >= 0; i -= 1) {
        if (isItemEnabled(items[i])) { lastIdx = i; break; }
      }
      handled = focusItemAt(items, lastIdx, event);
    }
    if (handled) event.preventDefault?.();
  };

  const syncFromTarget = (event) => {
    const items = getAllItems(containerEl, selector);
    const target = event?.target?.closest?.(selector);
    const idx = target ? items.indexOf(target) : -1;
    if (idx >= 0 && isItemEnabled(target)) applyTabindex(items, idx);
  };

  containerEl.addEventListener("keydown", onKeyDown);
  containerEl.addEventListener("focusin", syncFromTarget);
  containerEl.addEventListener("click", syncFromTarget);
  refresh();

  const controller = {
    refresh,
    focusIndex: (idx) => focusItemAt(getAllItems(containerEl, selector), idx, null),
    destroy: () => {
      if (typeof containerEl.removeEventListener === "function") {
        containerEl.removeEventListener("keydown", onKeyDown);
        containerEl.removeEventListener("focusin", syncFromTarget);
        containerEl.removeEventListener("click", syncFromTarget);
      }
      if (ROVING_CONTROLLERS.get(containerEl) === controller) ROVING_CONTROLLERS.delete(containerEl);
    },
  };
  ROVING_CONTROLLERS.set(containerEl, controller);
  return controller;
}

/**
 * Renderiza el componente Maestro-Detalle para la tira de palabras y 1 ficha enfocada de 15 columnas (`D8-HIG15`).
 */
export function renderWordMasterDetailHtml(words = [], activeIndex = 0, options = {}) {
  const list = Array.isArray(words) ? words : [];
  const isEn = Boolean(options.isEn);
  if (!list.length) {
    return `<p class="ek-meta ek-m-0" data-master-detail-empty="true">${isEn ? "Tap any word in the verse to inspect its 15 lexical descriptors." : "Toca una palabra del versículo para ver sus 15 descriptores léxicos."}</p>`;
  }
  const safeIdx = Math.max(0, Math.min(list.length - 1, Number(activeIndex) || 0));
  const tabsHtml = list
    .map((word, idx) => {
      const label = word?.chipLabel || word?.surface || word?.form || word?.lemma || `#${idx + 1}`;
      const sub = word?.strongId || word?.strong || "";
      const selected = idx === safeIdx;
      return (
        `<button type="button" role="tab" class="uls-chip md-master-chip${selected ? " is-active" : ""}" ` +
        `data-master-idx="${idx}" aria-selected="${selected ? "true" : "false"}" tabindex="${selected ? "0" : "-1"}"` +
        `${sub ? ` title="${escapeMdHtml(sub)}"` : ""}>` +
        `<span>${escapeMdHtml(label)}</span>` +
        `</button>`
      );
    })
    .join("");

  const activeWord = list[safeIdx];
  const detailInner =
    typeof options.renderDetailHtml === "function"
      ? options.renderDetailHtml(activeWord, safeIdx, list)
      : renderDefaultWordCardHtml(activeWord, safeIdx, list.length, isEn);

  return (
    `<div class="md-master-detail" data-master-detail="true" data-active-index="${safeIdx}">` +
    `<div class="md-master-strip" role="tablist" aria-label="${isEn ? "Words in verse" : "Palabras del versículo"}">${tabsHtml}</div>` +
    `<div class="md-detail-card" role="tabpanel" data-master-detail-card="true">${detailInner}</div>` +
    `</div>`
  );
}

function renderMasterDetailNavControlsHtml({ activeIdx = 0, total = 1, isEn = false, barClass = "md-detail-nav", showCounter = false } = {}) {
  const prevDisabled = activeIdx <= 0 ? " disabled" : "";
  const nextDisabled = activeIdx >= total - 1 ? " disabled" : "";
  const btns =
    `<button type="button" class="uls-chip" data-md-nav="prev" aria-label="${isEn ? "Previous word" : "Palabra anterior"}"${prevDisabled}>←</button>` +
    `<button type="button" class="uls-chip" data-md-nav="next" aria-label="${isEn ? "Next word" : "Siguiente palabra"}"${nextDisabled}>→</button>`;
  if (showCounter) {
    return `<div class="ek-row-between ${barClass}"><span class="ek-meta md-detail-counter">${activeIdx + 1}/${total}</span><div class="ek-row-wrap">${btns}</div></div>`;
  }
  return `<div class="${barClass}">${btns}</div>`;
}

function renderDefaultWordCardHtml(word = {}, idx = 0, total = 1, isEn = false) {
  const rows = Array.isArray(word.descriptors) ? word.descriptors : [];
  const gridHtml = rows
    .slice(0, 15)
    .map(
      (entry) =>
        `<div class="md-15col-cell"><dt>${escapeMdHtml(entry.label || entry.key || "")}</dt><dd>${escapeMdHtml(entry.value || "—")}</dd></div>`,
    )
    .join("");
  return (
    `<div class="md-detail-head">` +
    `<strong>${escapeMdHtml(word.surface || word.form || "")}</strong> ` +
    `<span class="ek-meta">${idx + 1}/${total}</span>` +
    renderMasterDetailNavControlsHtml({ activeIdx: idx, total, isEn, barClass: "md-detail-nav", showCounter: false }) +
    `</div>` +
    `<dl class="md-15col-grid">${gridHtml}</dl>`
  );
}

/**
 * Renderiza la tira horizontal de chips y barra `←/→` para las tarjetas 15-col de Estudio (`SLICE-EKO-HIG15-13`).
 */
export function renderStudyMasterStripHtml(rows = [], options = {}, activeStrongTarget = "", isEn = false) {
  if (!Array.isArray(rows) || !rows.length) return { activeCardIdx: 0, html: "" };
  let activeCardIdx = 0;
  if (Number.isInteger(options.activeWordIdx) && options.activeWordIdx >= 0 && options.activeWordIdx < rows.length) {
    activeCardIdx = options.activeWordIdx;
  } else if (activeStrongTarget) {
    const hit = rows.findIndex((r) => String(r.c07_strong_id || "").trim().toUpperCase() === activeStrongTarget);
    if (hit >= 0) activeCardIdx = hit;
  }
  const windowSize = 4;
  const winStart = Math.max(0, Math.min(Math.max(0, rows.length - windowSize), activeCardIdx - Math.floor(windowSize / 2)));
  const winEnd = winStart + windowSize;
  const chips = rows
    .map((r, idx) => {
      const isSel = idx === activeCardIdx;
      const inWindow = idx >= winStart && idx < winEnd;
      const surf = String(r.c05_orig_text || r.c04_lemma || `#${idx + 1}`).trim();
      const gloss = String(r.c12_gloss_es || "").trim();
      return (
        `<button type="button" role="tab" class="uls-chip md-master-chip${isSel ? " is-active" : ""}" ` +
        `data-study-word-idx="${idx}" data-strong-id="${escapeMdHtml(r.c07_strong_id)}" ` +
        `aria-selected="${isSel ? "true" : "false"}" tabindex="${isSel ? "0" : "-1"}"${inWindow ? "" : " hidden"}>` +
        `${idx + 1}. ${escapeMdHtml(surf)}${gloss && gloss !== "∅" ? ` <small>${escapeMdHtml(gloss)}</small>` : ""}` +
        `</button>`
      );
    })
    .join("");
  return {
    activeCardIdx,
    html: (
      `<div class="subtabs-bar md-master-strip" role="tablist" data-window-start="${winStart}" data-window-size="${windowSize}" aria-label="${isEn ? "Words in active verse" : "Palabras del versículo"}">${chips}</div>` +
      renderMasterDetailNavControlsHtml({ activeIdx: activeCardIdx, total: rows.length, isEn, barClass: "md-detail-nav-bar", showCounter: true })
    ),
  };
}

/**
 * Conmuta la tarjeta enfocada en Estudio (`1. Palabras`) sincronizando chips, visibilidad y navegación `←/→`.
 */
export function selectStudyMasterWordIndex(containerEl, targetIdx) {
  if (!containerEl || typeof containerEl.querySelectorAll !== "function") return null;
  const cards = Array.from(containerEl.querySelectorAll(".leipzig-14col-card") || []);
  const strip = containerEl.querySelector?.(".md-master-strip");
  if (!strip || !cards.length) return null;
  const safeIdx = Math.max(0, Math.min(cards.length - 1, Number(targetIdx) || 0));
  const windowSize = 4;
  const winStart = Math.max(0, Math.min(Math.max(0, cards.length - windowSize), safeIdx - Math.floor(windowSize / 2)));
  const winEnd = winStart + windowSize;
  strip.setAttribute?.("data-window-start", String(winStart));
  cards.forEach((card, i) => {
    const isHit = i === safeIdx;
    card.hidden = !isHit;
    card.classList?.toggle?.("is-active-strong", isHit);
    card.setAttribute?.("aria-selected", isHit ? "true" : "false");
  });
  Array.from(strip.querySelectorAll?.("[data-study-word-idx]") || []).forEach((chip, i) => {
    const isSel = i === safeIdx;
    chip.hidden = !(i >= winStart && i < winEnd);
    chip.classList?.toggle?.("is-active", isSel);
    chip.setAttribute?.("aria-selected", isSel ? "true" : "false");
    chip.setAttribute?.("tabindex", isSel ? "0" : "-1");
  });
  const counterEl = containerEl.querySelector?.(".md-detail-counter");
  if (counterEl) counterEl.textContent = `${safeIdx + 1}/${cards.length}`;
  const prevBtn = containerEl.querySelector?.('[data-md-nav="prev"]');
  const nextBtn = containerEl.querySelector?.('[data-md-nav="next"]');
  if (prevBtn) prevBtn.disabled = safeIdx <= 0;
  if (nextBtn) nextBtn.disabled = safeIdx >= cards.length - 1;
  return cards[safeIdx] || null;
}

/**
 * Monta un widget Maestro-Detalle completo y enlaza roving tabindex + clic en chips y botones `←/→`.
 */
function mountMasterDetailController(hostEl, words = [], initialIndex = 0, options = {}) {
  if (!hostEl) return null;
  let currentIndex = Math.max(0, Math.min(Math.max(0, words.length - 1), Number(initialIndex) || 0));
  const paint = (nextIdx, restoreFocusSelector = null) => {
    currentIndex = Math.max(0, Math.min(Math.max(0, words.length - 1), Number(nextIdx) || 0));
    hostEl.innerHTML = renderWordMasterDetailHtml(words, currentIndex, options);
    const strip = hostEl.querySelector?.(".md-master-strip");
    if (strip) {
      attachRovingTabindex(strip, '[role="tab"]', {
        activateOnArrow: true,
        onSelect: (_el, idx) => {
          if (idx !== currentIndex) {
            paint(idx, `[data-master-idx="${idx}"]`);
            options.onIndexChange?.(idx, words[idx]);
          }
        },
      });
    }
    if (restoreFocusSelector) {
      hostEl.querySelector?.(restoreFocusSelector)?.focus?.();
    }
  };
  const onClick = (event) => {
    const tab = event?.target?.closest?.("[data-master-idx]");
    if (tab) {
      const idx = Number(tab.getAttribute("data-master-idx"));
      if (Number.isInteger(idx) && idx !== currentIndex) {
        paint(idx, `[data-master-idx="${idx}"]`);
        options.onIndexChange?.(idx, words[idx]);
      }
      return;
    }
    const nav = event?.target?.closest?.("[data-md-nav]");
    if (nav && !nav.disabled) {
      const dir = nav.getAttribute("data-md-nav") === "prev" ? -1 : 1;
      const next = Math.max(0, Math.min(words.length - 1, currentIndex + dir));
      if (next !== currentIndex) {
        paint(next);
        options.onIndexChange?.(next, words[next]);
      }
    }
  };
  hostEl.addEventListener?.("click", onClick);
  paint(currentIndex);
  return {
    getIndex: () => currentIndex,
    setIndex: (idx) => paint(idx),
    destroy: () => hostEl.removeEventListener?.("click", onClick),
  };
}

/**
 * Limita el número de `<details open>` simultáneos dentro de una vista inspectora (`<= 8` por defecto).
 */
export function enforceAccordionDisclosureBudget(containerEl, maxOpen = 8) {
  if (!containerEl || typeof containerEl.querySelectorAll !== "function") return 0;
  const budget = Math.max(1, Number(maxOpen) || 8);
  const details = Array.from(containerEl.querySelectorAll("details") || []).filter(
    (el) => el && el.tagName === "DETAILS" && !el.hidden,
  );
  let openCount = 0;
  for (const det of details) {
    if (det.open) {
      openCount += 1;
      if (openCount > budget) det.open = false;
    }
  }
  return Math.min(openCount, budget);
}

/**
 * Enlaza un inspector modal unificado sobre `<dialog>` nativo con cierre Escape/backdrop y tope de `<details>`.
 */
export function bindTopLayerDialogInspector(
  dialogEl,
  { triggerEl = null, maxOpenDetails = 8, onToggle = null, controller = null } = {},
) {
  if (!dialogEl) return null;
  let lastFocused = triggerEl || null;
  const open = (opener = triggerEl) => {
    lastFocused = opener || lastFocused;
    enforceAccordionDisclosureBudget(dialogEl, maxOpenDetails);
    if (controller && typeof controller.open === "function") {
      controller.open(lastFocused);
    } else if (typeof dialogEl.showModal === "function" && !dialogEl.open) {
      dialogEl.showModal();
    } else {
      dialogEl.open = true;
    }
    dialogEl.setAttribute?.("data-top-layer-inspector", "open");
    onToggle?.(true);
  };
  const close = () => {
    if (controller && typeof controller.close === "function") {
      controller.close();
    } else if (typeof dialogEl.close === "function" && dialogEl.open) {
      dialogEl.close();
    } else {
      dialogEl.open = false;
    }
    dialogEl.removeAttribute?.("data-top-layer-inspector");
    onToggle?.(false);
    if (!controller) lastFocused?.focus?.();
  };
  const onCancel = (ev) => {
    ev?.preventDefault?.();
    close();
  };
  const onBackdropClick = (ev) => {
    if (ev?.target === dialogEl) close();
  };
  if (!controller) {
    dialogEl.addEventListener?.("cancel", onCancel);
    dialogEl.addEventListener?.("click", onBackdropClick);
  }
  return {
    isOpen: () => Boolean(dialogEl.open),
    open,
    close,
    destroy: () => {
      if (!controller) {
        dialogEl.removeEventListener?.("cancel", onCancel);
        dialogEl.removeEventListener?.("click", onBackdropClick);
      }
    },
  };
}
