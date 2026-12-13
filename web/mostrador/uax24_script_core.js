// Detector UAX #24 compartido (29 escrituras, primeros 512 caracteres alfabéticos, 0 tabla ISO-639 estática).
const R = [
  ["Arab", 0x600, 0x6ff, 0x750, 0x77f, 0x8a0, 0x8ff], ["Jpan", 0x3040, 0x30ff, 0x31f0, 0x31ff],
  ["Hang", 0xac00, 0xd7af, 0x1100, 0x11ff], ["Hans", 0x4e00, 0x9fff, 0x3400, 0x4dbf],
  ["Grek", 0x370, 0x3ff, 0x1f00, 0x1fff], ["Latn", 0x41, 0x24f, 0x1e00, 0x1eff],
  ["Hebr", 0x590, 0x5ff], ["Syrc", 0x700, 0x74f], ["Thaa", 0x780, 0x7bf], ["Nkoo", 0x7c0, 0x7ff], ["Tibt", 0xf00, 0xfff],
  ["Mymr", 0x1000, 0x109f], ["Ethi", 0x1200, 0x137f], ["Tfng", 0x2d30, 0x2d7f], ["Geor", 0x10a0, 0x10ff],
  ["Armn", 0x530, 0x58f], ["Cyrl", 0x400, 0x52f], ["Deva", 0x900], ["Beng", 0x980], ["Guru", 0xa00],
  ["Gujr", 0xa80], ["Orya", 0xb00], ["Taml", 0xb80], ["Telu", 0xc00], ["Knda", 0xc80], ["Mlym", 0xd00],
  ["Sinh", 0xd80], ["Thai", 0xe00], ["Laoo", 0xe80], ["Khmr", 0x1780],
];
export function detectScriptUax24Js(sampleText = "") {
  const c = {};
  let seen = 0;
  for (const ch of String(sampleText || "")) {
    const cp = ch.codePointAt(0) || 0;
    if (cp <= 0x40 || (cp >= 0x5b && cp <= 0x60) || (cp >= 0x7b && cp <= 0xbf)) continue;
    outer: for (const [s, ...p] of R) {
      for (let i = 0; i < p.length; i += 2) {
        if (cp >= p[i] && cp <= (p[i + 1] ?? p[i] + 0x7f)) { c[s] = (c[s] || 0) + 1; break outer; }
      }
    }
    if (++seen >= 512) break;
  }
  if (c.Jpan) return "Jpan";
  if (c.Hang) return "Hang";
  let best = "Latn", bestVal = 0;
  for (const [k, v] of Object.entries(c)) if (v > bestVal) { bestVal = v; best = k; }
  return best;
}
