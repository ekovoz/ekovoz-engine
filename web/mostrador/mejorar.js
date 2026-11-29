// ============================================================================
// web/mostrador/mejorar.js — Fachada Pública Limpia del Taller Comunitario WSH1
// Decisiones D1-WSH1..D8-WSH1 · Costura Limpia ∂(C)=0, 0 overlays privados
// ============================================================================

export {
  buildElicitationSeedPayload,
  buildPatchPayload,
  CANONICAL_5_OT_TRANSLATION_WAVES,
  computeWalSnapshotRollbackPreview,
  CRDT_WAL_SEMILATTICE,
  detectLlmMetatextLeak,
  EXTERNAL_AUDIT_8_LOCKS,
  FIELD_WORKSHOP_STP_LEXICON,
  foldCrdtWalSemilattice,
  hydrateFieldWorkshopData,
  KEY_TERMS_GLOSSARY,
  MASTER_CENSUS_SUMMARY,
  PATCH_JOURNAL_LOCK_P2,
  ROOT_NOTES_STP,
  selectTopEntropyVerseQueue,
  STP_LEDGER_SUMMARY,
  TIER3A_CONTINUUMS,
  UNCERTAINTY_QUEUE_60,
  validateAllEightLocksPda,
  validateQuoteBalancePda,
  verifyLock8PredicativeAndNegation,
} from "./mejorar_locks_pda.js";

export {
  buildGithubPatchIssueUrl,
  formatHumanReviewSummaryText,
  IMPROVE_I18N_FALLBACKS,
  IMPROVE_I18N_FALLBACKS_ES,
  renderBeforeAfterDiffHtml,
  renderCascadeAndLadderHtml,
  renderImproveDrawerHtml,
  renderWorkshopReviewContextCardHtml,
  renderWorkshopSubmitTrayHtml,
  buildWorkshopReviewContextCardForState,
  syncWorkshopBeforeAfterPreview,
} from "./mejorar_renderers.js";

export {
  COMMUNITY_REVIEW_BATCH_VERSION,
  WORKSHOP_INBOX_DEFAULT_ENDPOINT,
  WORKSHOP_REASON_TAGS,
  WORKSHOP_TRAY_STORAGE_KEY,
  buildCommunityReviewBatch,
  buildDirectGithubBatchIssueUrl,
  clearWorkshopTray,
  enqueueWorkshopApproval,
  enqueueWorkshopSuggestion,
  formatWorkshopBatchHumanText,
  loadWorkshopTray,
  removeWorkshopTrayItem,
  saveWorkshopTray,
  serializeWorkshopBatchJson,
  submitWorkshopBatch,
  validateWorkshopProposalInput,
} from "./workshop_inbox_client.js";
