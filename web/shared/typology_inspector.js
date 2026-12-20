import { svgIcon } from "./primitives.js";

// ============================================================================
// web/shared/typology_inspector.js — Tipología Grambank y Descodificador SDBH/NSM (0 deps DOM/L1)
// Compartido L1 ∩ L2 (`SLICE-AHIG26A-07..12`).
// ============================================================================

export const CANONICAL_12_BRANCH_PROFILES = [
  { id: "G_01_latin_extended", tomlPath: "obras/biblia/perfiles_ramas/G_01_latin_extended.toml", leadingRatio: 1.32 },
  { id: "G_02_arabic_naskh_nastaliq", tomlPath: "obras/biblia/perfiles_ramas/G_02_arabic_naskh_nastaliq.toml", leadingRatio: 1.55 },
  { id: "G_03_indic_brahmic_aksara", tomlPath: "obras/biblia/perfiles_ramas/G_03_indic_brahmic_aksara.toml", leadingRatio: 1.48 },
  { id: "G_04_cjk_ideographic_grid", tomlPath: "obras/biblia/perfiles_ramas/G_04_cjk_ideographic_grid.toml", leadingRatio: 1.60 },
  { id: "G_05_cyrillic_eurasian", tomlPath: "obras/biblia/perfiles_ramas/G_05_cyrillic_eurasian.toml", leadingRatio: 1.34 },
  { id: "G_06_ethiopic_abugida", tomlPath: "obras/biblia/perfiles_ramas/G_06_ethiopic_abugida.toml", leadingRatio: 1.42 },
  { id: "G_07_se_asian_tall_stack", tomlPath: "obras/biblia/perfiles_ramas/G_07_se_asian_tall_stack.toml", leadingRatio: 1.75 },
  { id: "G_08_hebrew_syriac_masoretic", tomlPath: "obras/biblia/perfiles_ramas/G_08_hebrew_syriac_masoretic.toml", leadingRatio: 1.46 },
  { id: "G_09_african_tonal_ipa", tomlPath: "obras/biblia/perfiles_ramas/G_09_african_tonal_ipa.toml", leadingRatio: 1.38 },
  { id: "G_10_amerindian_polysynthetic", tomlPath: "obras/biblia/perfiles_ramas/G_10_amerindian_polysynthetic.toml", leadingRatio: 1.40 },
  { id: "G_11_syllabics_tifinagh_nko", tomlPath: "obras/biblia/perfiles_ramas/G_11_syllabics_tifinagh_nko.toml", leadingRatio: 1.44 },
  { id: "G_12_sign_tactile_oral_only", tomlPath: "obras/biblia/perfiles_ramas/G_12_sign_tactile_oral_only.toml", leadingRatio: 1.50 },
];

export const CANONICAL_16_TYPOLOGY_PROFILES = [
  { id: "ar_typology", lang_code: "ar", word_order: "Vso", family_subclade: "Classical::VSO-VerbInitial", is_head_final_postpositional: false },
  { id: "de_typology", lang_code: "de", word_order: "Svo", family_subclade: "Indo-European::Germanic-West", is_head_final_postpositional: false },
  { id: "en_typology", lang_code: "en", word_order: "Svo", family_subclade: "CLADE_008::eng", is_head_final_postpositional: false },
  { id: "es_typology", lang_code: "es", word_order: "Svo", family_subclade: "Indo-European::Romance-Iberian", is_head_final_postpositional: false, copula_affirmative: "es", negation_preverbal: "no" },
  { id: "fr_typology", lang_code: "fr", word_order: "Svo", family_subclade: "CLADE_001::fra", is_head_final_postpositional: false },
  { id: "grc_typology", lang_code: "grc", word_order: "Vso", family_subclade: "Classical::VSO-VerbInitial", is_head_final_postpositional: false },
  { id: "he_typology", lang_code: "he", word_order: "Vso", family_subclade: "Classical::VSO-VerbInitial", is_head_final_postpositional: false },
  { id: "hi_typology", lang_code: "hi", word_order: "Sov", family_subclade: "HeadFinal::SOV-Macro", is_head_final_postpositional: true },
  { id: "id_typology", lang_code: "id", word_order: "Svo", family_subclade: "CLADE_031::ind", is_head_final_postpositional: false },
  { id: "nah_typology", lang_code: "nah", word_order: "Vso", family_subclade: "Uto-Aztecan::Aztecan", is_head_final_postpositional: false, copula_affirmative: "ca", negation_preverbal: "amo" },
  { id: "pt_typology", lang_code: "pt", word_order: "Svo", family_subclade: "Indo-European::Romance-Lusophone", is_head_final_postpositional: false },
  { id: "quy_typology", lang_code: "quy", word_order: "Sov", family_subclade: "Quechuan::Southern-Quechua", is_head_final_postpositional: true, copula_affirmative: "kan", negation_preverbal: "mana" },
  { id: "quz_typology", lang_code: "quz", word_order: "Sov", family_subclade: "Quechuan::Southern-Quechua", is_head_final_postpositional: true, copula_affirmative: "kan", negation_preverbal: "mana" },
  { id: "stp_typology", lang_code: "stp", word_order: "Vso", family_subclade: "Uto-Aztecan::Tepiman", is_head_final_postpositional: false, copula_affirmative: "jir", negation_preverbal: "cham" },
  { id: "sw_typology", lang_code: "sw", word_order: "Svo", family_subclade: "CLADE_021::swa", is_head_final_postpositional: false },
  { id: "tr_typology", lang_code: "tr", word_order: "Sov", family_subclade: "HeadFinal::SOV-Macro", is_head_final_postpositional: true },
];

export function renderBranchAndTypologyInspectorHtml({
  lang = "es",
  activeBranchId = "",
  activeTypologyId = "",
  uiLocale = "es",
} = {}) {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const cleanLang = String(lang || "es").toLowerCase().split("-")[0];
  const branches = CANONICAL_12_BRANCH_PROFILES;
  const typologies = CANONICAL_16_TYPOLOGY_PROFILES;

  const matchedBranch =
    branches.find((b) => b.id === activeBranchId) ||
    branches.find((b) => Array.isArray(b.parsed?.anchor_languages) && b.parsed.anchor_languages.includes(cleanLang)) ||
    branches[0] ||
    { id: "G_01_latin_extended", tomlPath: "obras/biblia/perfiles_ramas/G_01_latin_extended.toml" };

  const matchedTypology =
    typologies.find((t) => t.id === activeTypologyId) ||
    typologies.find((t) => t.lang_code === cleanLang) ||
    typologies[0] ||
    { id: "es_typology", lang_code: "es", word_order: "Vso", family_subclade: "Indo-European::Romance-Iberian" };

  const clampOptionLabel = (txt, maxLen = 24) => {
    const clean = String(txt || "").trim();
    return clean.length > maxLen ? `${clean.slice(0, maxLen - 1).trimEnd()}…` : clean;
  };
  const branchOptions = branches
    .map((b, idx) => {
      const sel = b.id === matchedBranch.id ? " selected" : "";
      const rawName = String(b.parsed?.name_es || b.id).replace(/^G_\d+_/i, "").replace(/_/g, " ");
      const gCode = `G_${String(idx + 1).padStart(2, "0")}`;
      const shortLabel = clampOptionLabel(`${gCode} · ${rawName}`, 24);
      return `<option value="${b.id}"${sel}>${shortLabel}</option>`;
    })
    .join("");

  const typologyOptions = typologies
    .map((t) => {
      const sel = t.id === matchedTypology.id ? " selected" : "";
      const leaf = String(t.family_subclade || "").split("::").pop() || "";
      const humanLeaf = leaf.replace(/VSO-VerbInitial/gi, "Verbo inicial").replace(/SOV-Macro/gi, "Verbo final").replace(/-/g, " ");
      const isoUp = String(t.lang_code || "").toUpperCase();
      const shortTypo = clampOptionLabel(`${isoUp} · ${t.word_order}${humanLeaf ? ` · ${humanLeaf}` : ""}`, 24);
      return `<option value="${t.id}"${sel}>${shortTypo}</option>`;
    })
    .join("");

  const bParsed = matchedBranch.parsed || {};
  const specimenOrder = matchedTypology.word_order || bParsed.word_order || "SVO";
  const specimenCopula = matchedTypology.copula_affirmative || "es / is";
  const specimenNeg = matchedTypology.negation_preverbal || "no / not";
  const specimenClause =
    String(specimenOrder).toUpperCase().startsWith("VSO")
      ? `[V: Creó] [S: Dios] [O: los cielos y la tierra] · Cópula=${specimenCopula} · Neg=${specimenNeg}`
      : String(specimenOrder).toUpperCase().startsWith("SOV")
        ? `[S: Dios] [O: los cielos y la tierra] [V: creó] · Cópula=${specimenCopula} · Neg=${specimenNeg}`
        : `[S: Dios] [V: creó] [O: los cielos y la tierra] · Cópula=${specimenCopula} · Neg=${specimenNeg}`;
  return (
    `<div id="bibleBranchAndTypologyInspector" class="branch-typology-inspector-card" data-branch-count="${branches.length}" data-typology-count="${typologies.length}" data-active-branch="${matchedBranch.id}" data-active-typology="${matchedTypology.id}">` +
    `<div class="ek-bold ek-mb-sm">${svgIcon("compass", { size: 15 })} ${isEn ? "Script & Typography Adjustment" : "Ajuste automático por escritura y formato"}</div>` +
    `<div class="ek-row-wrap ek-mb-sm">` +
    `<label>${isEn ? "Script family" : "Escritura"}: <select id="branchProfileSelect" aria-label="${isEn ? "Script family" : "Familia de escritura"}">${branchOptions}</select></label>` +
    `<label>${isEn ? "Editorial style" : "Formato"}: <select id="typologySheetSelect" aria-label="${isEn ? "Editorial layout format" : "Formato de maquetación"}">${typologyOptions}</select></label>` +
    `</div>` +
    `<div class="ek-row-wrap ek-text-secondary">` +
    `<span class="uls-chip ek-badge-compact" data-branch-meta="${matchedBranch.id}">${isEn ? "Branch" : "Rama"}: <strong>${bParsed.name_es || matchedBranch.id}</strong> · ${isEn ? "Order" : "Orden"}=${bParsed.word_order || "SVO"} · ${isEn ? "Morphology" : "Morfología"}=${bParsed.morphology || "FUSIONAL"} · ${isEn ? "Alignment" : "Alineamiento"}=${bParsed.alignment || "NOM_ACC"}</span>` +
    `<span class="uls-chip ek-badge-compact" data-typology-meta="${matchedTypology.id}">${isEn ? "Typology" : "Tipología"}: <strong>${matchedTypology.lang_code}</strong> · ${isEn ? "Order" : "Orden"}=${matchedTypology.word_order} · ${isEn ? "Family" : "Familia"}=${String(matchedTypology.family_subclade || "").replace(/VSO-VerbInitial/gi, "Verbo inicial").replace(/SOV-Macro/gi, "Verbo final").replace(/::/g, " · ")} · ${isEn ? "Copula" : "Cópula"}=${matchedTypology.copula_affirmative || "∅"} · ${isEn ? "Negation" : "Negación"}=${matchedTypology.negation_preverbal || "∅"}</span>` +
    `</div>` +
    `<div id="branchTypologyLiveSpecimen" data-live-specimen-branch="${matchedBranch.id}" data-live-specimen-typology="${matchedTypology.id}" data-live-specimen-order="${specimenOrder}">` +
    `<strong>${svgIcon("search", { size: 14 })} ${isEn ? `Live Morphosyntactic & Typographic Specimen (${matchedBranch.id} · ${matchedTypology.id}):` : `Especimen Morfosintáctico y Tipográfico en Vivo (${matchedBranch.id} · ${matchedTypology.id}):`}</strong> ` +
    `<code>${specimenClause}</code>` +
    `</div>` +
    `</div>`
  );
}

export const SDBH_HIERARCHICAL_PREFIXES = [
  ["002003003004", "Acción · Hacer / Producir", "Action · Make / Produce"],
  ["002002002005", "Creación · Hacer existir", "Creation · Bring into existence"],
  ["002002002006", "Transformación cósmica", "Cosmic transformation"],
  ["002002002010", "Transcurso del día y la noche", "Course of day & night"],
  ["002004001009", "Habla y declaración veraz", "Speech & truthful utterance"],
  ["002004001005", "Percepción visual · Ver y discernir", "Visual perception · See & discern"],
  ["002004002010", "Nombrar y proclamar", "Name & proclaim"],
  ["002001001049", "Luz, resplandor y claridad", "Light, radiance & clarity"],
  ["002001001042", "Ciclo temporal y duración", "Temporal cycle & duration"],
  ["002001001018", "Oscuridad y ausencia de luz", "Darkness & absence of light"],
  ["002001001057", "Brotar y crecimiento vital", "Sprouting & vital growth"],
  ["002003002003", "Portar, tomar y sostener", "Carry, take & hold"],
  ["002003002004", "Bendición y favor", "Blessing & favor"],
  ["002003002008", "Gobierno y cuidado rector", "Rule & guiding care"],
  ["002003002014", "Reunir y congregar", "Gather & assemble"],
  ["001005002001", "Cielos y alturas cósmicas", "Heavens & cosmic heights"],
  ["001005002002", "Tierra habitable, montes y mares", "Habitable earth, mountains & seas"],
  ["001005002003", "Abismo y aguas profundas", "Deep waters & abyss"],
  ["001001002003", "Personas · Humanidad y familia", "People · Humanity & kinship"],
  ["001001002001", "Criaturas vivientes · Fauna", "Living creatures · Fauna"],
  ["001004001017", "Obra formada y orden", "Formed work & order"],
  ["001004003002", "Alimentos y sustento", "Food & sustenance"],
  ["001001001", "Ser Supremo · Dios", "Supreme Being · God"],
  ["001001002", "Seres vivos y personas", "Living beings & persons"],
  ["001003001", "Hierba y vegetación", "Herbs & vegetation"],
  ["001003002", "Árboles y frutos", "Trees & fruit"],
  ["001006007", "Aguas y corrientes", "Waters & streams"],
  ["002001001", "Estado físico y cualidad", "Physical state & quality"],
  ["002001002", "Estado interior y afecto", "Inner state & emotion"],
  ["002001003", "Plenitud y estado relacional", "Fullness & relational state"],
  ["002002001", "Movimiento espacial", "Spatial movement"],
  ["002002002", "Acontecimiento y devenir", "Happening & becoming"],
  ["002002003", "Proceso y consumación", "Process & completion"],
  ["002003001", "Acción física directa", "Direct physical action"],
  ["002003002", "Acción relacional", "Relational action"],
  ["002003003", "Acción causal y realización", "Causal action & accomplishment"],
  ["002004001", "Percepción y cognición", "Perception & cognition"],
  ["002004002", "Comunicación y llamado", "Communication & calling"],
  ["001001", "Seres animados y divinidad", "Animate beings & deity"],
  ["001002", "Cuerpo y organismo", "Body & organism"],
  ["001003", "Flora y semillas", "Flora & seeds"],
  ["001004", "Artefactos y sustento", "Artifacts & sustenance"],
  ["001005", "Cosmos y geografía", "Cosmos & geography"],
  ["001006", "Sustancias y elementos", "Substances & elements"],
  ["002001", "Estados y cualidades", "States & qualities"],
  ["002002", "Eventos y procesos", "Events & processes"],
  ["002003", "Acciones y agencia", "Actions & agency"],
  ["002004", "Cognición y habla", "Cognition & speech"],
  ["003001", "Cantidad, totalidad y orden", "Quantity, totality & order"],
  ["003002", "Relación espacial y temporal", "Spatial & temporal relation"],
  ["004003", "Relación y propósito", "Relation & purpose"],
  ["001", "Objetos, seres y cosmos", "Objects, beings & cosmos"],
  ["002", "Eventos, estados y acciones", "Events, states & actions"],
  ["003", "Atributos y relaciones", "Attributes & relations"],
  ["004", "Marcadores relacionales", "Relational markers"],
];

export const NSM_ES_TO_EN_PHRASES = [
  ["TIEMPO CUANDO HAY LUZ Y LAS PERSONAS HACEN COSAS", "TIME WHEN THERE IS LIGHT AND PEOPLE DO THINGS"],
  ["HACER QUE ALGO EXISTA", "MAKE SOMETHING EXIST"],
  ["ANTES NO HABÍA", "BEFORE THERE WAS NOT"],
  ["ALGUIEN SOBRE TODOS", "SOMEONE ABOVE ALL"],
  ["ANTES DE TODO", "BEFORE EVERYTHING"],
  ["DECIR PALABRAS VERDADERAS A ALGUIEN", "SAY TRUE WORDS TO SOMEONE"],
  ["VER CLARAMENTE EN ESTE LUGAR", "SEE CLEARLY IN THIS PLACE"],
  ["LUZ BUENA", "GOOD LIGHT"],
  ["LUGAR MUY ARRIBA SOBRE LA TIERRA", "PLACE FAR ABOVE EARTH"],
  ["LUGAR ABAJO DONDE VIVEN LAS PERSONAS", "PLACE BELOW WHERE PEOPLE LIVE"],
  ["NO PODER VER EN ESTE LUGAR", "CANNOT SEE IN THIS PLACE"],
  ["TIEMPO DE NOCHE", "NIGHT TIME"],
  ["AGUA VIVA QUE SE MUEVE EN UN LUGAR", "LIVING WATER MOVING IN A PLACE"],
  ["TENER ALIENTO DE VIDA", "HAVE BREATH OF LIFE"],
  ["VER ALGO CON LOS OJOS", "SEE SOMETHING WITH EYES"],
  ["SABER QUE ES BUENO", "KNOW THAT IT IS GOOD"],
  ["MOVERSE POR UN CAMINO HACIA UN LUGAR", "MOVE ALONG A PATH TOWARD A PLACE"],
  ["DAR O TOMAR ALGO CON LAS MANOS", "GIVE OR TAKE SOMETHING WITH HANDS"],
  ["SENTIR GRAN BIEN PORQUE DIOS ESTÁ CERCA", "FEEL VERY GOOD BECAUSE GOD IS NEAR"],
  ["PERSONA QUE VIVE Y PIENSA EN LA TIERRA", "PERSON WHO LIVES AND THINKS ON EARTH"],
  ["LUGAR DONDE LAS PERSONAS VIVEN JUNTAS CON DIOS", "PLACE WHERE PEOPLE LIVE TOGETHER WITH GOD"],
  ["PERSONA DE LA MISMA FAMILIA", "PERSON OF THE SAME FAMILY"],
  ["ALGUIEN DE LA MISMA FAMILIA", "SOMEONE OF THE SAME FAMILY"],
  ["VIVIR JUNTOS", "LIVE TOGETHER"],
  ["GUIAR Y CUIDAR AL PUEBLO CON AUTORIDAD", "GUIDE AND CARE FOR PEOPLE WITH AUTHORITY"],
  ["ALGO VIVO QUE CRECE DE LA TIERRA Y DA SEMILLA", "LIVING THING GROWING FROM EARTH GIVING SEED"],
  ["SACAR DE ALGO MALO", "BRING OUT OF SOMETHING BAD"],
  ["PAGAR PARA LIBERAR", "PAY TO SET FREE"],
  ["NACER PRIMERO", "BE BORN FIRST"],
  ["CUIDAR A LOS HERMANOS", "CARE FOR SIBLINGS"],
  ["RECIBIR LA PARTE DEL PADRE", "RECEIVE THE FATHER'S SHARE"],
  ["MUCHO METAL DE GRAN VALOR", "MUCH METAL OF GREAT VALUE"],
  ["PESADO COMO UNA CARGA GRANDE", "HEAVY LIKE A LARGE LOAD"],
  ["LAS PERSONAS", "PEOPLE"],
  ["TAL VEZ", "MAYBE"],
  ["ALGUIEN", "SOMEONE"],
  ["PERSONAS", "PEOPLE"],
  ["PERSONA", "PERSON"],
  ["PALABRAS", "WORDS"],
  ["VERDADERAS", "TRUE"],
  ["VERDADERO", "TRUE"],
  ["VERDAD", "TRUTH"],
  ["CUANDO", "WHEN"],
  ["TIEMPO", "TIME"],
  ["AHORA", "NOW"],
  ["ANTES", "BEFORE"],
  ["DESPUÉS", "AFTER"],
  ["LUGAR", "PLACE"],
  ["DÓNDE", "WHERE"],
  ["AQUÍ", "HERE"],
  ["ARRIBA", "ABOVE"],
  ["ABAJO", "BELOW"],
  ["CERCA", "NEAR"],
  ["LEJOS", "FAR"],
  ["DENTRO", "INSIDE"],
  ["SOBRE", "ABOVE"],
  ["TIERRA", "EARTH"],
  ["ALGUNOS", "SOME"],
  ["MUCHOS", "MANY"],
  ["MUCHO", "MUCH"],
  ["TODOS", "ALL"],
  ["TODO", "ALL"],
  ["COSAS", "THINGS"],
  ["COSA", "THING"],
  ["ALGO", "SOMETHING"],
  ["CUERPO", "BODY"],
  ["BUENO", "GOOD"],
  ["MALO", "BAD"],
  ["GRANDE", "BIG"],
  ["PEQUEÑO", "SMALL"],
  ["PENSAR", "THINK"],
  ["PIENSA", "THINKS"],
  ["SABER", "KNOW"],
  ["QUERER", "WANT"],
  ["SENTIR", "FEEL"],
  ["DECIR", "SAY"],
  ["HACER", "DO"],
  ["HACEN", "DO"],
  ["PASAR", "HAPPEN"],
  ["MOVERSE", "MOVE"],
  ["MUEVE", "MOVES"],
  ["TOCAR", "TOUCH"],
  ["VIVIR", "LIVE"],
  ["VIVEN", "LIVE"],
  ["VIVE", "LIVES"],
  ["MORIR", "DIE"],
  ["PODER", "CAN"],
  ["PORQUE", "BECAUSE"],
  ["MISMO", "SAME"],
  ["OTRO", "OTHER"],
  ["DIOS", "GOD"],
  ["LUZ", "LIGHT"],
  ["AGUA", "WATER"],
  ["VIDA", "LIFE"],
  ["VER", "SEE"],
  ["OÍR", "HEAR"],
  ["HAY", "THERE IS"],
  ["TENER", "HAVE"],
  ["MUY", "VERY"],
  ["MÁS", "MORE"],
  ["COMO", "LIKE"],
  ["UNO", "ONE"],
  ["DOS", "TWO"],
  ["NO", "NOT"],
  ["SI", "IF"],
  ["Y", "AND"],
];

const SEMANTIC_TAG_SILENT = new Set(["VOICE:∅", "UNIVERSAL_TRANSPARENT:NONE", "∅", "MACULA:∅", "EVID:∅"]);

export function decodeSdbhHierarchicalCode(rawTag, uiLocale = "es") {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const raw = String(rawTag || "").trim();
  const strongBadges = [];
  for (const m of raw.matchAll(/\[([HG]\d{3,5}(?:\+[HG]\d{3,5})*)\]/gi)) {
    for (const code of m[1].split("+")) {
      const norm = code.trim().toUpperCase();
      if (norm && !strongBadges.includes(norm)) strongBadges.push(norm);
    }
  }
  const withoutStrong = raw.replace(/\[[HG]\d{3,5}(?:\+[HG]\d{3,5})*\]/gi, "").replace(/\|\s*CLICS3:[^|]+/gi, "").trim();
  const labels = [];
  for (const m of withoutStrong.matchAll(/(?:SDBH:)?(\d{6,15})/gi)) {
    const digits = m[1];
    const matched = SDBH_HIERARCHICAL_PREFIXES.find(([prefix]) => digits.startsWith(prefix));
    const resolved = matched ? (isEn ? matched[2] : matched[1]) : (isEn ? "SDBH lexical domain" : "Dominio léxico SDBH");
    if (!labels.includes(resolved)) labels.push(resolved);
  }
  return { label: labels.slice(0, 3).join(" · "), strongBadges };
}

export function translateNsm65PrimePhrase(spanishFormula, uiLocale = "es") {
  const isEs = String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const cleaned = String(spanishFormula || "")
    .replace(/\[[HG]\d{3,5}(?:\+[HG]\d{3,5})*\]/gi, "")
    .replace(/\|\s*CLICS3:[^|]+/gi, "")
    .replace(/^(?:NSM_65:)?(?:SDBH:[\d,+]+(?:\+SDBH:[\d,+]+)*\|?)?/i, "")
    .replace(/\|?PRIM:/gi, " | ")
    .replace(/(?:NSM_65:)?SDBH:[\d,+]+/gi, "")
    .trim();

  const segments = cleaned
    .split(/[|+]+/)
    .map((s) => s.trim())
    .filter((s) => s && !SEMANTIC_TAG_SILENT.has(s.toUpperCase()));
  if (segments.length === 0) return "";

  const normalizedEs = [...new Set(segments)].join(" · ");
  if (isEs) return normalizedEs;

  let translated = normalizedEs.toUpperCase();
  for (const [esPhrase, enPhrase] of NSM_ES_TO_EN_PHRASES) {
    const escaped = esPhrase.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    translated = translated.replace(new RegExp(`(^|[^A-ZÁÉÍÓÚÜÑ])${escaped}(?=$|[^A-ZÁÉÍÓÚÜÑ])`, "g"), `$1${enPhrase}`);
  }
  return translated.replace(/\s+/g, " ").trim();
}

const UBS_TRADITIONS_META = Object.freeze({
  ORG: Object.freeze({ code: "ORG", nameEs: "Texto Original (WLC/BHS · SBLGNT)", nameEn: "Original Text (WLC/BHS · SBLGNT)" }),
  LXX: Object.freeze({ code: "LXX", nameEs: "Septuaginta Griega (LXX)", nameEn: "Greek Septuagint (LXX)" }),
  VUL: Object.freeze({ code: "VUL", nameEs: "Vulgata Latina (VUL)", nameEn: "Latin Vulgate (VUL)" }),
  RSC: Object.freeze({ code: "RSC", nameEs: "Sinodal Eslava / Conservadora (RSC)", nameEn: "Slavonic / Synodal Conservative (RSC)" }),
  RSO: Object.freeze({ code: "RSO", nameEs: "Sinodal Oriental / Ortodoxa (RSO)", nameEn: "Eastern Orthodox Synodal (RSO)" }),
  ENG: Object.freeze({ code: "ENG", nameEs: "Occidental / Estándar Inglés (ENG)", nameEn: "Western / English Standard (ENG)" }),
});

function formatTradRef(book, ch, v) {
  return `${book}.${Math.max(1, ch)}.${Math.max(1, v)}`;
}

export function compareUbsSixTraditions(book = "GEN", chapter = 1, verse = 1, uiLocale = "es") {
  const b = String(book || "GEN").trim().toUpperCase();
  const c = Math.max(1, Number(chapter) || 1);
  const v = Math.max(1, Number(verse) || 1);
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const baseRef = formatTradRef(b, c, v);
  let org = { ch: c, v, note: "" }, lxx = { ch: c, v, note: "" }, vul = { ch: c, v, note: "" }, rsc = { ch: c, v, note: "" }, rso = { ch: c, v, note: "" };
  const eng = { ch: c, v, note: "" };
  let regime = "ALIGNED_CANONICAL";
  if (b === "PSA") {
    if (c >= 10 && c <= 113) {
      regime = "VRS-PSA-LXX-VUL-009-113";
      lxx = { ch: c - 1, v: c === 10 ? v + 21 : v, note: "LXX Ps 9-10 united" };
      vul = { ch: c - 1, v: c === 10 ? v + 21 : v, note: "Vulgate follows LXX numbering" };
      rsc = { ch: c - 1, v: c === 10 ? v + 21 : v, note: "RSC Synodal follows LXX" };
      rso = { ch: c - 1, v: c === 10 ? v + 21 : v, note: "RSO follows LXX (-1)" };
    }
    if (c >= 3 && c <= 149 && c !== 117 && c !== 119) {
      const hasSup = [3,4,5,6,7,8,9,12,13,18,19,20,21,22,30,31,34,36,38,39,40,41,42,44,45,46,47,48,49,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,67,68,69,70,75,76,77,80,81,83,84,85,88,89,92,102,108,140,142].includes(c);
      if (hasSup) {
        const delta = c === 51 || c === 52 || c === 54 || c === 60 ? 2 : 1;
        regime = regime === "ALIGNED_CANONICAL" ? "VRS-PSA-MT-SUPERSCRIPTION" : `${regime}+MT_SUPERSCRIPTION`;
        org = { ch: c, v: v + delta, note: `MT counts superscription (${delta} vv.)` };
        if (c >= 10 && c <= 113) rso = { ch: c - 1, v: (c === 10 ? v + 21 : v) + delta, note: "RSO includes superscription & LXX -1" };
      }
    }
  } else if (b === "GEN" && ((c === 31 && v === 55) || c === 32)) {
    regime = "VRS-GEN-31-32-MT";
    org = c === 31 ? { ch: 32, v: 1, note: "MT Gn 32:1" } : { ch: 32, v: v + 1, note: "MT +1v" };
    vul = { ch: 31, v: 55, note: "Vulgate aligned to MT split in ch. 32" };
  } else if (b === "EXO" && ((c === 21 && v >= 37) || (c === 22 && v <= 4))) {
    regime = "VRS-EXO-21-22-COVENANT";
    org = c === 22 && v === 1 ? { ch: 21, v: 37, note: "MT Ex 21:37" } : { ch: 22, v: Math.max(1, v - 1), note: "MT -1v" };
  } else if (b === "JON" && ((c === 1 && v === 17) || c === 2)) {
    regime = "VRS-JON-1-2-MT";
    org = c === 1 ? { ch: 2, v: 1, note: "MT Jonah 2:1" } : { ch: 2, v: v + 1, note: "MT +1v" };
    lxx = c === 1 ? { ch: 2, v: 1, note: "LXX Jonah 2:1" } : { ch: 2, v: v + 1, note: "LXX +1v" };
    vul = c === 1 ? { ch: 2, v: 1, note: "Vulgate Jonah 2:1" } : { ch: 2, v: v + 1, note: "VUL +1v" };
    rsc = { ch: 2, v: c === 1 ? 1 : v + 1, note: "Synodal follows MT/LXX" };
    rso = { ch: 2, v: c === 1 ? 1 : v + 1, note: "RSO follows MT/LXX" };
  } else if (b === "JOL" && c >= 2 && ((c === 2 && v >= 28) || c === 3)) {
    regime = "VRS-JOL-MT-CH3-4";
    if (c === 2 && v >= 28) { org = { ch: 3, v: v - 27, note: "MT Joel 3:1-5" }; lxx = { ch: 3, v: v - 27, note: "LXX Joel 3" }; vul = { ch: 2, v, note: "VUL keeps ch. 2" }; }
    else if (c === 3) { org = { ch: 4, v, note: "MT Joel 4" }; lxx = { ch: 4, v, note: "LXX Joel 4" }; rso = { ch: 3, v, note: "RSO matches 3-ch Joel" }; }
  } else if (b === "MAL" && c === 4) {
    regime = "VRS-MAL-MT-VUL-CH3-4";
    org = { ch: 3, v: v + 18, note: "MT Mal 3:19-24" }; lxx = { ch: 3, v: v + 18, note: "LXX Mal 3:19-24" };
    vul = { ch: 4, v, note: "VUL Mal 4:1-6" }; rsc = { ch: 4, v, note: "RSC Mal 4" }; rso = { ch: 4, v, note: "RSO Mal 4" };
  } else if (b === "ISA" && ((c === 8 && v === 23) || (c === 9 && v <= 7))) {
    regime = "VRS-ISA-8-9-MT";
    org = c === 9 && v === 1 ? { ch: 8, v: 23, note: "MT Isa 8:23" } : { ch: 9, v: Math.max(1, v - 1), note: "MT -1v" };
  } else if (b === "ROM" && c === 16 && v >= 25) {
    regime = "VRS-UBSICAP-ROM16-14";
    rso = { ch: 14, v: v - 1, note: "Byzantine/RSO doxology at Rom 14:24-26" };
    rsc = { ch: 14, v: v - 1, note: "Slavonic/RSC doxology at Rom 14:24-26" };
  }
  const rawByCode = { ORG: org, LXX: lxx, VUL: vul, RSC: rsc, RSO: rso, ENG: eng };
  const traditions = {};
  const uniqueRefs = new Set();
  for (const [code, coords] of Object.entries(rawByCode)) {
    const r = formatTradRef(b, coords.ch, coords.v);
    uniqueRefs.add(r);
    traditions[code] = {
      code,
      label: isEn ? UBS_TRADITIONS_META[code].nameEn : UBS_TRADITIONS_META[code].nameEs,
      ref: r,
      chapter: coords.ch,
      verse: coords.v,
      divergesFromEng: r !== baseRef,
      note: coords.note || (isEn ? "Canonical match with ENG" : "Coincide con estándar ENG"),
    };
  }
  const hasDivergence = uniqueRefs.size > 1 || regime !== "ALIGNED_CANONICAL";
  const summary = hasDivergence
    ? `${isEn ? "Divergence" : "Divergencia"} (${regime}): ORG=${traditions.ORG.ref} · LXX=${traditions.LXX.ref} · VUL=${traditions.VUL.ref} · RSO=${traditions.RSO.ref} · ENG=${traditions.ENG.ref}`
    : isEn ? `Aligned across all 6 UBS traditions (${baseRef})` : `Alineado en las 6 tradiciones UBS (${baseRef})`;
  return { ref: baseRef, book: b, chapter: c, verse: v, regime, hasDivergence, summary, traditions };
}

export const DIACHRONIC_SAMPLE_CATALOG = Object.freeze([
  { tier: 1, category: "Léxico Arcaico", archaic: "Jehová", modern: "el Señor", morphTag: "T1" },
  { tier: 1, category: "Léxico Arcaico", archaic: "holocausto", modern: "ofrenda quemada", morphTag: "T1" },
  { tier: 1, category: "Léxico Arcaico", archaic: "mancebo", modern: "joven", morphTag: "T1" },
  { tier: 1, category: "Léxico Arcaico", archaic: "heredad", modern: "herencia", morphTag: "T1" },
  { tier: 2, category: "Morfología Verbal (2ª pl.)", archaic: "habéis", modern: "han", morphTag: "T2" },
  { tier: 3, category: "Enclítico Postverbal", archaic: "díjole", modern: "le dijo", morphTag: "T3" },
]);
