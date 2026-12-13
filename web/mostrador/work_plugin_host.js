// ============================================================================
// web/mostrador/work_plugin_host.js — Ciclo determinista de montaje WorkPlugin
// Patrón micro-fe (loader.js + AbortController): 0 fugas de listeners y recarga limpia ante fallos de red.
// ============================================================================

const DEFAULT_LOAD_TIMEOUT_MS = 8000;

function withTimeout(promise, ms, label) {
  let timerId = null;
  const timeoutPromise = new Promise((_, reject) => {
    timerId = setTimeout(() => {
      reject(new Error(`WorkPlugin '${label}' timed out after ${ms}ms`));
    }, ms);
  });
  return Promise.race([Promise.resolve(promise), timeoutPromise]).finally(() => {
    if (timerId !== null) clearTimeout(timerId);
  });
}

/**
 * Orquestador polimórfico que garantiza ciclo exclusivo mount -> abort/unmount entre obras (`D02`).
 */
export function createWorkPluginHost({
  resolvePlugin,
  onError = null,
  defaultTimeoutMs = DEFAULT_LOAD_TIMEOUT_MS,
} = {}) {
  if (typeof resolvePlugin !== "function") {
    throw new TypeError("createWorkPluginHost requires resolvePlugin(workId)");
  }

  const moduleCache = new Map();
  let activeMount = null;
  let activateSeq = 0;

  async function resolveWithRetryableCache(workId, pluginSpec) {
    if (typeof pluginSpec?.load !== "function") {
      return pluginSpec;
    }
    if (!moduleCache.has(workId)) {
      moduleCache.set(
        workId,
        withTimeout(pluginSpec.load(), defaultTimeoutMs, workId),
      );
    }
    try {
      const loaded = await moduleCache.get(workId);
      return loaded && typeof loaded === "object"
        ? Object.freeze({ ...pluginSpec, ...loaded })
        : pluginSpec;
    } catch (err) {
      moduleCache.delete(workId);
      throw err;
    }
  }

  async function unmountActive() {
    if (!activeMount) return;
    const prev = activeMount;
    activeMount = null;
    try {
      prev.controller.abort();
    } catch {
      // Ignore abort errors on teardown
    }
    if (typeof prev.unmount === "function") {
      try {
        await prev.unmount(prev.ctx);
      } catch (err) {
        if (typeof onError === "function") onError(err, prev.workId, "unmount");
      }
    }
  }

  async function activateWork(rawWorkId, ctx = {}) {
    const seq = ++activateSeq;
    const workId = String(rawWorkId || "biblia").trim().toLowerCase() || "biblia";
    const baseSpec = resolvePlugin(workId);
    if (!baseSpec) {
      throw new Error(`No WorkPlugin registered for '${workId}'`);
    }

    await unmountActive();
    if (seq !== activateSeq) {
      return { workId, mounted: false, superseded: true };
    }

    let effectivePlugin = baseSpec;
    try {
      effectivePlugin = await resolveWithRetryableCache(baseSpec.workId || workId, baseSpec);
    } catch (err) {
      if (typeof onError === "function") onError(err, workId, "load");
      throw err;
    }

    if (seq !== activateSeq) {
      return { workId, mounted: false, superseded: true };
    }

    const controller = new AbortController();
    const mountCtx = {
      ...ctx,
      workId: effectivePlugin.workId || workId,
      signal: controller.signal,
    };

    const stageRes = await effectivePlugin.mountStage(mountCtx);
    if (seq !== activateSeq) {
      controller.abort();
      if (typeof effectivePlugin.unmount === "function") {
        try { await effectivePlugin.unmount(mountCtx); } catch { }
      }
      return { workId, mounted: false, superseded: true };
    }

    activeMount = {
      workId: mountCtx.workId,
      controller,
      ctx: mountCtx,
      plugin: effectivePlugin,
      unmount: typeof stageRes?.unmount === "function"
        ? stageRes.unmount
        : typeof effectivePlugin.unmount === "function"
          ? effectivePlugin.unmount
          : null,
    };

    return {
      workId: mountCtx.workId,
      mounted: true,
      signal: controller.signal,
      plugin: effectivePlugin,
      stageResult: stageRes,
    };
  }

  return Object.freeze({
    activateWork,
    unmountActive,
    getActiveWorkId: () => activeMount?.workId || null,
    getActiveSignal: () => activeMount?.controller?.signal || null,
    getCacheSize: () => moduleCache.size,
  });
}
