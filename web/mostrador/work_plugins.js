// ============================================================================
// web/mostrador/work_plugins.js — Registro Polimórfico SSOT WorkPlugin (<= 280 LOC)
// Orquesta plugins declarativos (biblia | felices | evangelios | N+1) sin ifs dispersos.
// ============================================================================

import { createBibleWorkPlugin } from "./plugins/bible_plugin.js";
import { createEvangeliosWorkPlugin } from "./plugins/evangelios_plugin.js";
import { createFelicesWorkPlugin } from "./plugins/felices_plugin.js";

const REQUIRED_PLUGIN_PORTS = Object.freeze([
  "mountStage",
  "mountPrint",
  "mountStudy",
  "mountShare",
]);

function defaultStageMount({ state, targetDoc, workId }) {
  const secId = getWorkPlugin(workId)?.sectionId || "bibleSovereignSection";
  const sec = targetDoc?.getElementById?.(secId);
  if (sec) {
    sec.hidden = false;
    sec.setAttribute?.("data-active-work", "true");
  }
  return { workId, sectionId: secId, mounted: Boolean(sec || state) };
}

function buildWorkPlugin(spec = {}) {
  const workId = String(spec.workId || "").trim().toLowerCase();
  const frozenSheets = Object.freeze(
    Array.isArray(spec.allowedSheets) ? [...spec.allowedSheets] : ["print", "share", "offline"],
  );
  return Object.freeze({
    ...spec,
    workId,
    allowedSheets: frozenSheets,
    availableDoors: frozenSheets,
    showBibleCorpusTabs: Boolean(spec.showBibleCorpusTabs),
    showBibleRegisterSelector: Boolean(spec.showBibleRegisterSelector),
    mountStage: spec.mountStage || ((ctx = {}) => defaultStageMount({ ...ctx, workId })),
    mountReadingOptions: spec.mountReadingOptions || (({ targetDoc, getEl }) => ({
      mounted: Boolean((getEl || ((id) => targetDoc?.getElementById?.(id)))("appearancePopover")),
      workId,
    })),
    mountPrint: spec.mountPrint || (({ targetDoc, getEl }) => {
      const host = (getEl || ((id) => targetDoc?.getElementById?.(id)))("evangeliosHostedPrintSheetHost");
      if (host) host.hidden = true;
      return { mounted: true, workId, printMode: spec.printMode || "standard" };
    }),
    mountStudy: spec.mountStudy || (({ state }) => ({ mounted: true, workId, studyPriority: state?.activeWork || workId })),
    mountShare: spec.mountShare || (({ state }) => ({ mounted: true, workId, shareTarget: state?.activeWork || workId })),
    unmount: spec.unmount || (() => {}),
  });
}

const WORK_PLUGINS = Object.create(null);

export function registerWorkPlugin(pluginSpec = {}) {
  const workId = String(pluginSpec?.workId || "").trim().toLowerCase();
  if (!workId) throw new Error("registerWorkPlugin requires non-empty workId");
  for (const port of REQUIRED_PLUGIN_PORTS) {
    if (typeof pluginSpec[port] !== "function") {
      throw new Error(`WorkPlugin '${workId}' missing required port '${port}()'`);
    }
  }
  const normalized = buildWorkPlugin({ ...pluginSpec, workId });
  WORK_PLUGINS[workId] = normalized;
  return normalized;
}

registerWorkPlugin(createBibleWorkPlugin({ defaultStageMount }));
registerWorkPlugin(createFelicesWorkPlugin({ defaultStageMount }));
registerWorkPlugin(createEvangeliosWorkPlugin({ defaultStageMount }));

export function resolvePluginSurfaceContract(workId = "biblia") {
  const p = getWorkPlugin(workId);
  return Object.freeze({
    workId: p.workId,
    releaseStage: "public",
    availableDoors: p.allowedSheets,
    allowedSheets: p.allowedSheets,
    showBibleCorpusTabs: p.showBibleCorpusTabs,
    showBibleRegisterSelector: p.showBibleRegisterSelector,
  });
}

export function getWorkPlugin(workId = "biblia") {
  const key = String(workId || "biblia").trim().toLowerCase();
  return (Object.hasOwn(WORK_PLUGINS, key) ? WORK_PLUGINS[key] : null) || WORK_PLUGINS.biblia;
}

export function listWorkPlugins() {
  return Object.values(WORK_PLUGINS);
}

export { REQUIRED_PLUGIN_PORTS };
