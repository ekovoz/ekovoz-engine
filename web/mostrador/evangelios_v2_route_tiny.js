export const resolveEvangeliosRehydrateTarget = (s = {}) => {
  const w = String(s.evangeliosWeekId || "").trim();
  return [
    String(s.evangeliosQuarter || "").trim() || "T1",
    String(s.evangeliosEncounterId || "").trim() || (w !== "work" ? w : ""),
  ];
};
