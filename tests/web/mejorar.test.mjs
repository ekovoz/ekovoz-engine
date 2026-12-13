import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { CROSS_WORK_BRIDGE_TABLE, projectCrossWorkCoordinate } from "../../web/mostrador.js";
import { computeSisterWorksCascade } from "../../web/mostrador/mejorar_locks_pda.js";
import {
  CANONICAL_5_OT_TRANSLATION_WAVES,
  FIELD_WORKSHOP_STP_LEXICON,
  buildElicitationSeedPayload,
  buildPatchPayload,
  detectLlmMetatextLeak,
  hydrateFieldWorkshopData,
  renderBeforeAfterDiffHtml,
  renderCascadeAndLadderHtml,
  renderImproveDrawerHtml,
  renderWorkshopReviewContextCardHtml,
  renderWorkshopSubmitTrayHtml,
  selectTopEntropyVerseQueue,
  validateAllEightLocksPda,
  validateQuoteBalancePda,
  verifyLock8PredicativeAndNegation,
} from "../../web/mostrador/mejorar.js";
import { runModuleWithoutProcess } from "../no_process_runner.mjs";

const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

test("patch_fields_match_patch_template_toml", () => {
  const patch = buildPatchPayload({
    kind: "verse",
    lang: "stp",
    level: "L3",
    ref: "JHN.1.1",
    strongId: "G3056",
    oldSurface: "Ñi'ook",
    newSurface: "Ñi'ook Verdadero",
    note: "Revisión de ancianos en Mezquital",
  });

  assert.equal(patch.kind, "verse");
  assert.equal(patch.lang, "stp");
  assert.equal(patch.level, "L3");
  assert.equal(patch.ref, "JHN.1.1");
  assert.equal(patch.strong_id, "G3056");
  assert.equal(patch.old_surface, "Ñi'ook");
  assert.equal(patch.new_surface, "Ñi'ook Verdadero");
  assert.equal(patch.audio_bytes, 0);
  assert.equal(
    patch.payloadLine,
    "EKOVOZ_PATCH_PAYLOAD|stp|L3|JHN.1.1|Ñi'ook|Ñi'ook Verdadero|Revisión de ancianos en Mezquital",
  );
  assert.match(patch.tomlBlock, /\[\[patches\]\]/);
  assert.match(patch.tomlBlock, /strong_id = "G3056"/);
});

test("patch_ui_string_kind_has_key_and_locale", () => {
  const patch = buildPatchPayload({
    kind: "ui-string",
    locale: "fr",
    key: "dose.1.title",
    oldSurface: "Sheets around this verse",
    newSurface: "Feuilles autour de ce verset",
    note: "Traduction française de l'interface",
  });

  assert.equal(patch.kind, "ui-string");
  assert.equal(patch.locale, "fr");
  assert.equal(patch.key, "dose.1.title");
  assert.equal(patch.audio_bytes, 0);
});

test("runs_with_process_undefined", () => {
  const out = runModuleWithoutProcess(
    new URL("../../web/mostrador/mejorar.js", import.meta.url).href,
    `
      const p = mod.buildPatchPayload({ kind: "verse", lang: "es", level: "L1", ref: "ROM.1.16", oldSurface: "a", newSurface: "b" });
      if (!p.payloadLine.startsWith("EKOVOZ_PATCH_PAYLOAD|es|L1|ROM.1.16|") || p.audio_bytes !== 0) {
        throw new Error("Invalid patch payload");
      }
      console.log("OK_NO_PROCESS_MEJORAR");
    `,
  );
  assert.match(out, /OK_NO_PROCESS_MEJORAR/);
});

test("celf250_elicitation_seed_payload_zero_audio_bytes", () => {
  const seed = buildElicitationSeedPayload({
    lang: "kgv",
    rung: "Rung1SwadeshAndNsm65",
    rank: 1,
    verseId: "GEN.1.1",
    strongIds: ["H0430", "H0776"],
    responseText: "Kalamang boin allpa",
  });
  assert.equal(seed.audio_bytes, 0);
  assert.match(seed.tomlBlock, /\[\[elicitation_seed_250\]\]/);
});

test("renders_cascade_preview_and_6_taller_cc0_artifacts_without_raw_i18n_keys", () => {
  const drawerHtml = renderImproveDrawerHtml({
    lang: "stp",
    ref: "ROM.1.16",
    strongId: "G1411",
    currentVerseText: "Jich poder de Dios",
  });
  assert.equal(
    />improve\.[a-z0-9_.]+</i.test(drawerHtml),
    false,
    "Improve drawer must never leak raw improve.* i18n keys into visible labels",
  );
  assert.match(drawerHtml, /id="improveNewSurfaceInput"[^>]*rows="3"/);
  assert.match(drawerHtml, /data-ref="ROM\.1\.16"/);
  assert.match(drawerHtml, /id="btnAddSuggestionToTray"/);
  assert.doesNotMatch(drawerHtml, /improveCommunityVotes|btnApplySuggestedImprovement|improveLevelSelect/);

  const ladder250 = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "elicitation_ladder_250.json"), "utf8"));
  const queueStp = renderCascadeAndLadderHtml({ ladderItems: ladder250, lang: "stp", currentRef: "ROM.1.16", limit: 18 });
  assert.match(queueStp, /data-ladder-ref="/);
  assert.match(queueStp, /data-celf-rung-filter="Rung1SwadeshAndNsm65"/);

  const queueEs = renderCascadeAndLadderHtml({ lang: "es", currentRef: "JHN.1.1", uiLocale: "es" });
  assert.match(queueEs, /data-workshop-queue-lang="es"/);
  assert.doesNotMatch(queueEs, /Biblia y Felices|167 ocurrencias|data-celf-rung-filter/);
});

test("d5_b_plus_pda_quote_balance_llm_metatext_leak_all_8_locks_sister_cascade_and_5_ot_waves", () => {
  assert.equal(validateQuoteBalancePda("Dijo Jesús: «Escrito está: ‹No sólo de pan vivirá el hombre›».").passed, true);
  assert.equal(validateQuoteBalancePda("Dijo Jesús: «Escrito está: ‹No sólo de pan».").passed, false);
  assert.equal(detectLlmMetatextLeak("Aquí tienes la traducción: En el principio").passed, false);
  assert.equal(detectLlmMetatextLeak("En el principio creó Dios los cielos").passed, true);

  const reportOk = validateAllEightLocksPda({
    oldSurface: "En los 7 días dijo Moisés: «No temáis».",
    newSurface: "Durante los 7 días declaró Moisés: «No tengan temor».",
    expectedProperNouns: ["Moisés"],
  });
  assert.equal(reportOk.passed, true);
  assert.equal(reportOk.locks.length, 8);

  const reportHebrew = validateAllEightLocksPda({
    oldSurface: "לֹא יִהְיֶה־לְךָ אֱלֹהִים אֲחֵרִים".normalize("NFC"),
    newSurface: "יִהְיֶה־לְךָ אֱלֹהִים אֲחֵרִים".normalize("NFC"),
  });
  assert.equal(reportHebrew.passed, false);

  const lockPass = verifyLock8PredicativeAndNegation({
    oldSurface: "No tendrás dioses ajenos",
    newSurface: "No adorarás ídolos ajenos",
  });
  assert.equal(lockPass.passed, true);

  const cascade = computeSisterWorksCascade({ strongId: "H0430", ref: "GEN.1.1", level: "L5" });
  assert.equal(cascade.sisterWorks.length, 3);
  assert.equal(CANONICAL_5_OT_TRANSLATION_WAVES.length, 5);
});

test("d6_r_plus_hydrates_field_workshop_stp_artifact_and_enforces_zero_object_freeze", () => {
  const fwPath = path.join(WEB_DIR, "data", "field_workshop_stp.json");
  if (fs.existsSync(fwPath)) {
    const fwJson = JSON.parse(fs.readFileSync(fwPath, "utf8"));
    hydrateFieldWorkshopData(fwJson);
    assert.ok(FIELD_WORKSHOP_STP_LEXICON.length >= 600);
  }
  const mejorarSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "mejorar.js"), "utf8");
  assert.equal(mejorarSrc.includes("Object.freeze("), false);
});

test("WSH1_clean_workshop_context_diff_and_submit_tray_contracts", () => {
  assert.equal(CROSS_WORK_BRIDGE_TABLE.beatitudesToBible.length, 12);
  const pFelices = projectCrossWorkCoordinate("felices", "biblia", { plateIndex: 9 });
  assert.equal(pFelices.book, "MAT");

  const diffHtml = renderBeforeAfterDiffHtml("Texto viejo", "Texto nuevo", "es");
  assert.match(diffHtml, /Texto viejo/);
  assert.match(diffHtml, /Texto nuevo/);

  const ctxHtml = renderWorkshopReviewContextCardHtml({
    refLabel: "JHN.1.1",
    activeLang: "es",
    keyWords: [{ strongId: "G0746", orig: "ἀρχή", translit: "archē", gloss: "principio" }],
    uiLocale: "es",
  });
  assert.match(ctxHtml, /id="btnApproveVerseReview"/);
  assert.doesNotMatch(ctxHtml, /id="btnPrefillEditCurrentVerse"/);

  const trayHtml = renderWorkshopSubmitTrayHtml({
    lang: "es",
    uiLocale: "es",
    trayItems: [
      { id: "suggestion:es:JHN.1.1", kind: "suggestion", lang: "es", ref: "JHN.1.1", new_text: "Desde el comienzo", note: "" },
    ],
  });
  assert.match(trayHtml, /id="btnSubmitWorkshopBatch"/);
  assert.match(trayHtml, /id="btnCopyWorkshopBatch"/);
  assert.match(trayHtml, /id="btnDownloadWorkshopBatch"/);
  assert.match(trayHtml, /id="btnClearWorkshopTray"/);
  assert.match(trayHtml, /id="linkWorkshopOpenDataPortal"/);
  assert.match(trayHtml, /href="datos\/"/);
  assert.match(trayHtml, /data-batch-version="ekovoz-batch-v1"/);
  assert.doesNotMatch(trayHtml, /PATCH-WAL-SNAP|Jawatan Dios|ekovoz apply-patch|triage-inbox/);

  const ladder250 = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "elicitation_ladder_250.json"), "utf8"));
  const queue = selectTopEntropyVerseQueue(ladder250, "GEN.1.1", 4);
  assert.equal(queue.length, 4);
});
