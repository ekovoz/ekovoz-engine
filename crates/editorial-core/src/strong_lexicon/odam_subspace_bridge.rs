use super::super::default_workspace_root;
use super::super::hg_empirical_bridge::load_empirical_hg_bridge;
use super::super::load_strong_lexicon_14298;
use super::proper_noun_semitic_and_multi_script_lookup;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

/// Normaliza cualquier código Strong simple o compuesto (`WLC`/`SRGNT`, ej. `"H9003/H07225a"`, `"H7225"`, `"G0026"`)
/// descartando prefijos preposicionales (`H9001..H9009`) y sufijos de homógrafo (`a/b/c`), devolviendo
/// `(prefijo_H_o_G, numero_1_a_9999)` (`Clear-Bible/biblealignlib` `strongs.py`, `Decisión 5R17-C++`, `DEB-R17-06`).
pub fn normalize_strongs_code(raw: &str) -> Option<(char, u16)> {
    for part in
        raw.split(|c: char| c == '/' || c == '|' || c == ',' || c == ';' || c.is_whitespace())
    {
        let trimmed = part.trim_matches(|c: char| !c.is_alphanumeric());
        if trimmed.len() < 2 {
            continue;
        }
        let mut chars = trimmed.chars();
        let prefix = chars.next()?.to_ascii_uppercase();
        if prefix != 'H' && prefix != 'G' {
            continue;
        }
        let digits: String = chars.take_while(|c| c.is_ascii_digit()).collect();
        if let Ok(num) = digits.parse::<u16>()
            && (1..=8999).contains(&num) {
                return Some((prefix, num));
            }
    }
    None
}

/// Lexicón directo O'dam (`stp`) y anclas tipológicas CLDF indexadas por código Strong (`H####` / `G####`).
#[derive(Debug, Clone, Default)]
pub(crate) struct StpDirectStrongLexicon {
    pub stp_by_strong: HashMap<String, String>,
    pub cldf_by_strong_and_lang: HashMap<(String, String), String>,
}

static STP_DIRECT_STRONG_LEXICON: OnceLock<StpDirectStrongLexicon> = OnceLock::new();

pub fn normalize_odam_inali_saltillo(s: &str) -> String {
    s.replace(['\'', '’', 'ʼ'], "ꞌ")
}

pub(crate) fn load_stp_direct_strong_lexicon(
    workspace_root: Option<&Path>,
) -> &'static StpDirectStrongLexicon {
    STP_DIRECT_STRONG_LEXICON.get_or_init(|| {
        let root = workspace_root
            .map(|p| p.to_path_buf())
            .unwrap_or_else(default_workspace_root);
        let mut stp_by_strong = HashMap::with_capacity(2048);
        let mut cldf_by_strong_and_lang = HashMap::with_capacity(8192);

        let mut merged_by_sid: std::collections::BTreeMap<String, String> =
            std::collections::BTreeMap::new();
        let cldf_path = root.join("obras/biblia/indices/strong_concepticon_cldf_mirror.tsv");
        if let Ok(text) = fs::read_to_string(&cldf_path) {
            for line in text.lines().skip(1) {
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() >= 8 {
                    let sid = cols[0].trim();
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(cols[7].trim())
                        && let Some(obj) = val.as_object() {
                            for (k, v) in obj {
                                if let Some(phrase) = v.as_str() {
                                    let clean = phrase.trim();
                                    if !clean.is_empty() {
                                        if k == "stp" && !sid.is_empty() {
                                            merged_by_sid
                                                .insert(sid.to_string(), clean.to_string());
                                        }
                                        cldf_by_strong_and_lang.insert(
                                            (sid.to_string(), k.to_string()),
                                            clean.to_string(),
                                        );
                                    }
                                }
                            }
                        }
                }
            }
        }

        let stp600_path = root.join("obras/biblia/indices/stp_ot_lexicon_600.tsv");
        if let Ok(text) = fs::read_to_string(&stp600_path) {
            for line in text.lines().skip(1) {
                let cols: Vec<&str> = line.split('\t').collect();
                if cols.len() >= 6 {
                    let sid = cols[2].trim();
                    let stp_phrase = cols[5].trim();
                    if !sid.is_empty() && !stp_phrase.is_empty() {
                        merged_by_sid.insert(sid.to_string(), stp_phrase.to_string());
                    }
                }
            }
        }

        for (sid, clean) in crate::usfm_normalizer::stp_attested_lexicon::filter_cldf_stp_hubs(
            merged_by_sid
                .iter()
                .map(|(s, p)| (s.as_str(), p.as_str())),
        ) {
            stp_by_strong.insert(sid, normalize_odam_inali_saltillo(&clean));
        }

        StpDirectStrongLexicon {
            stp_by_strong,
            cldf_by_strong_and_lang,
        }
    })
}

/// Andamiaje explícito de Taller `Tier 2` (`SLICE-EKO-V2I-16` / `D4-V2I = 4B+` / `SLICE-EKO-V2LC-B15`):
/// Resuelve cualquier `Strong ID` (`H0001..H8674` / `G0001..G5624`) o superficie en español a un lexema
/// específico del idioma meta usando `load_strong_lexicon_14298`, `load_stp_direct_strong_lexicon` y
/// `load_empirical_hg_bridge`, con `0` bancos módulo (`DEB-R21-03..05` purgados).
pub fn resolve_strong_specific_branch_lexeme(
    strong_id: &str,
    es_surface: &str,
    lang: &str,
) -> String {
    if let Some(prop) = proper_noun_semitic_and_multi_script_lookup(es_surface, lang) {
        return if lang == "stp" {
            normalize_odam_inali_saltillo(prop)
        } else {
            prop.to_string()
        };
    }
    let lex = load_strong_lexicon_14298(None);
    let clean_es = es_surface
        .trim_matches(|c: char| !c.is_alphabetic())
        .to_lowercase();
    let normalized_sid = normalize_strongs_code(strong_id).map(|(p, n)| format!("{}{:04}", p, n));
    let entry_opt = if let Some(ref norm_id) = normalized_sid {
        lex.by_id
            .get(norm_id.as_str())
            .or_else(|| lex.by_id.get(strong_id))
    } else if !strong_id.is_empty() {
        lex.by_id.get(strong_id)
    } else {
        lex.by_gloss_es
            .get(&clean_es)
            .and_then(|sid| lex.by_id.get(sid))
    };

    let (base_es, base_en, resolved_sid) = if let Some(entry) = entry_opt {
        let g_es = entry
            .gloss_es
            .split([',', ';', '/'])
            .next()
            .unwrap_or(&entry.gloss_es)
            .trim()
            .to_lowercase();
        let g_en = entry
            .gloss_en
            .split([',', ';', '/'])
            .next()
            .unwrap_or(&entry.gloss_en)
            .trim()
            .to_lowercase();
        (
            if g_es.is_empty() {
                clean_es.clone()
            } else {
                g_es
            },
            if g_en.is_empty() {
                clean_es.clone()
            } else {
                g_en
            },
            entry.strong_id.clone(),
        )
    } else {
        (
            clean_es.clone(),
            clean_es.clone(),
            normalized_sid.unwrap_or_default(),
        )
    };

    // 1. Piedras preciosas del pectoral (EXO 28:17-20 / REV 21:19-20): equivalentes léxicos exactos por gema
    let gem_idx: Option<usize> = if clean_es.starts_with("sardio") {
        Some(0)
    } else if clean_es.starts_with("topacio") {
        Some(1)
    } else if clean_es.starts_with("carbuncl") {
        Some(2)
    } else if clean_es.starts_with("esmerald") {
        Some(3)
    } else if clean_es.starts_with("zafir") {
        Some(4)
    } else if clean_es.starts_with("diamant") {
        Some(5)
    } else if clean_es.starts_with("jacint") {
        Some(6)
    } else if clean_es.starts_with("ágat") || clean_es.starts_with("agat") {
        Some(7)
    } else if clean_es.starts_with("amatist") {
        Some(8)
    } else if clean_es.starts_with("beril") {
        Some(9)
    } else if clean_es.starts_with("ónic") || clean_es.starts_with("onic") {
        Some(10)
    } else if clean_es.starts_with("jasp") || clean_es.starts_with("pedrer") {
        Some(11)
    } else {
        None
    };

    if let Some(gi) = gem_idx {
        const FR_GEMS: [&str; 12] = [
            "la sardoine",
            "la topaze",
            "l'escarboucle",
            "l'émeraude",
            "le saphir",
            "le diamant",
            "l'hyacinthe",
            "l'agate",
            "l'améthyste",
            "le béryl",
            "l'onyx",
            "le jaspe",
        ];
        const PT_GEMS: [&str; 12] = [
            "o sárdio",
            "o topázio",
            "o carbúnculo",
            "a esmeralda",
            "a safira",
            "o diamante",
            "o jacinto",
            "a ágata",
            "a ametista",
            "o berilo",
            "o ônix",
            "o jaspe",
        ];
        const IT_GEMS: [&str; 12] = [
            "il sardio",
            "il topazio",
            "il carbonchio",
            "lo smeraldo",
            "lo zaffiro",
            "il diamante",
            "il giacinto",
            "l'agata",
            "l'ametista",
            "il berillo",
            "l'onice",
            "il diaspro",
        ];
        const DE_GEMS: [&str; 12] = [
            "der Sarder",
            "der Topas",
            "der Karfunkel",
            "der Smaragd",
            "der Saphir",
            "der Diamant",
            "der Hyazinth",
            "der Achat",
            "der Amethyst",
            "der Beryll",
            "der Onyx",
            "der Jaspis",
        ];
        const STP_GEMS: [&str; 12] = [
            "gu jodaiꞌ na jix bɨgɨ",
            "gu jodaiꞌ na jix uam",
            "gu jodaiꞌ na jix bhaiꞌx bɨgɨ",
            "gu jodaiꞌ na jix chɨdoꞌ",
            "gu jodaiꞌ na jix tɨkɨr",
            "gu jodaiꞌ na jix bhaiꞌx",
            "gu jodaiꞌ na jix uamdhix",
            "gu jodaiꞌ na jix pinto",
            "gu jodaiꞌ na jix chuk",
            "gu jodaiꞌ na jix suudaiꞌ",
            "gu jodaiꞌ na jix toob",
            "gu jodaiꞌ na jix kux",
        ];
        return match lang {
            "fr" => FR_GEMS[gi].to_string(),
            "pt" => PT_GEMS[gi].to_string(),
            "it" => IT_GEMS[gi].to_string(),
            "de" | "nl" | "sv" => DE_GEMS[gi].to_string(),
            "stp" => STP_GEMS[gi].to_string(),
            "qu" | "quy" | "quz" | "ay" => format!("umiña rumi {}", gi + 1),
            "nah" | "tar" | "cor" | "hch" => format!("chalchihuitl {}", gi + 1),
            "kgv" => format!("batu-indah {}", gi + 1),
            _ => FR_GEMS[gi].to_string(),
        };
    }

    let direct_lex = load_stp_direct_strong_lexicon(None);

    if lang == "stp" {
        if let Some((prefix, num)) = normalize_strongs_code(strong_id)
            && prefix == 'H' {
                match num {
                    // Marcador de objeto directo hebreo אֵת (H0853) y partículas funcionales sin glosa léxica autónoma
                    853 | 834 | 3588 => return String::new(),
                    7225 => return "bɨɨpɨꞌ".to_string(),
                    430 | 410 | 433 => return "gu Dios".to_string(),
                    3068 | 3069 | 136 => return "Gɇꞌkam Dios".to_string(),
                    1254 | 6213 | 3335 => return "duñiaꞌ".to_string(),
                    8064 | 7549 => return "mɨk kat".to_string(),
                    776 | 127 | 3004 => return "oiꞌñgaꞌn".to_string(),
                    216 | 3974 => return "tasiꞌ".to_string(),
                    2822 | 653 => return "tukgam".to_string(),
                    3117 => return "tanoolh".to_string(),
                    3915 => return "tukaaꞌ".to_string(),
                    8121 => return "tas".to_string(),
                    3394 => return "masad".to_string(),
                    3556 => return "siꞌabag".to_string(),
                    4325 | 5104 => return "suudaiꞌ".to_string(),
                    3220 | 8415 => return "gɇꞌ suudaiꞌ".to_string(),
                    7307 => return "jix Uañ Iiꞌmdaꞌ".to_string(),
                    7121 => return "tɨɨt".to_string(),
                    559 | 1696 => return "aꞌga".to_string(),
                    7200 => return "tɨɨꞌñ".to_string(),
                    2896 => return "jix bhaiꞌ".to_string(),
                    914 => return "aiꞌchdhiaꞌ".to_string(),
                    6153 => return "xib jaꞌk tɨkɨr".to_string(),
                    1242 => return "sɨlhkam".to_string(),
                    259 => return "maꞌn".to_string(),
                    8145 => return "gook".to_string(),
                    7992 => return "baik".to_string(),
                    7243 => return "maakob".to_string(),
                    2549 => return "jix chamam".to_string(),
                    8345 => return "jix xibkam".to_string(),
                    7637 => return "makobaꞌ baik".to_string(),
                    120 | 376 => return "chioꞌñ".to_string(),
                    802 => return "biiñor".to_string(),
                    1 => return "taataꞌn".to_string(),
                    517 => return "naanaꞌn".to_string(),
                    1121 => return "maraaꞌn".to_string(),
                    4428 => return "gɇꞌkam tɨjɨɨꞌñdhaꞌ".to_string(),
                    1004 | 168 => return "baak".to_string(),
                    8577 => return "gɇꞌ vaakax suudaiꞌ chɨt".to_string(),
                    7430 | 7431 | 8317 | 8318 => {
                        return "koꞌoi na oiꞌñgaꞌn chɨt tu jiim".to_string();
                    }
                    5315 => return "iꞌiiꞌñ".to_string(),
                    2416 | 2421 => return "na jix doꞌig".to_string(),
                    5775 => return "kakaiꞌ".to_string(),
                    3671 => return "aꞌan".to_string(),
                    4327 => return "na jax jaꞌk jir diꞌ".to_string(),
                    929 => return "vaakax".to_string(),
                    7704 => return "oiꞌñgaꞌn vaas".to_string(),
                    7880 => return "ux vaas".to_string(),
                    6212 => return "vaas".to_string(),
                    6086 => return "uꞌu".to_string(),
                    6529 => return "iꞌbhɨ".to_string(),
                    2233 => return "kaiꞌ".to_string(),
                    4306 => return "dhuuk".to_string(),
                    5647 => return "tu juan".to_string(),
                    8435 => return "maꞌnkam".to_string(),
                    1288 => return "jix bhaiꞌ aaꞌ".to_string(),
                    6509 => return "jix muiꞌ".to_string(),
                    7235 => return "jix muiꞌ".to_string(),
                    4390 => return "jix bhuup".to_string(),
                    _ => {}
                }
            }
        // Subespacio 2: Léxico O'dam curado indexado directamente por H#### / G#### (`stp_ot_lexicon_600.tsv` + CLDF)
        if !resolved_sid.is_empty() {
            if let Some(stp_exact) = direct_lex.stp_by_strong.get(&resolved_sid) {
                return stp_exact.clone();
            }
            // Subespacio 3: Puente Bicanónico Empírico `H#### -> G#### (LXX) -> O'dam`
            if resolved_sid.starts_with('H') {
                let emp = load_empirical_hg_bridge(None);
                if let Some((lxx_gid, _)) = emp.h_to_g.get(&resolved_sid)
                    && let Some(stp_via_lxx) = direct_lex.stp_by_strong.get(lxx_gid) {
                        return stp_via_lxx.clone();
                    }
            }
        }
        // Subespacio 4: sin raíz atestiguada se devuelve vacío para no fabricar perífrasis heurísticas.
        return String::new();
    }

    // Para otras lenguas (consultas CLDF / deltas tipológicos en RAM), usar ancla CLDF directa o glosa léxica
    if !resolved_sid.is_empty()
        && let Some(cldf_anchor) = direct_lex
            .cldf_by_strong_and_lang
            .get(&(resolved_sid.clone(), lang.to_string()))
        {
            return cldf_anchor.clone();
        }
    if lang == "en"
        && !base_en.is_empty() {
            return base_en;
        }
    if !base_es.is_empty() {
        base_es
    } else {
        es_surface.to_string()
    }
}

/// Aristas de colexificación tipológica de alta certeza (`peso >= 3` familias en `clics/clics3`, `GOLD-597` + `GOLD-608`, `D5-C+`, `DEB-R22-08`):
/// `(extra_nt_ot_strong, nt_attested_neighbor_strong, concept_pair_label, nsm_disambiguator_es, nsm_disambiguator_odam)`.
pub const CLICS3_EXTRA_NT_COLEXIFICATION_EDGES: &[(&str, &str, &str, &str, &str)] = &[
    (
        "H6086",
        "G3586",
        "TREE_WOOD",
        "de tronco labrado",
        "na jix kua'k",
    ),
    (
        "H7175",
        "G3586",
        "PLANK_WOOD",
        "de tabla ensamblada",
        "na jix tɨɨk",
    ),
    (
        "H0730",
        "H6086",
        "CEDAR_TREE",
        "de cedro aromático",
        "na jix uam kuus",
    ),
    (
        "H7848",
        "H6086",
        "ACACIA_WOOD",
        "de acacia del desierto",
        "na jix joi' kuus",
    ),
    (
        "H5553",
        "H0068",
        "CLIFF_STONE",
        "de peña alta",
        "na jix tɨ'ko jodai",
    ),
    (
        "H6697",
        "H0068",
        "BOULDER_STONE",
        "de roca firme",
        "na jix kɨɨ' jodai",
    ),
    (
        "H5785",
        "H1320",
        "SKIN_FLESH",
        "de piel exterior",
        "na jix elhpa'",
    ),
    (
        "H6083",
        "H0776",
        "DUST_EARTH",
        "de polvo fino",
        "na jix bɨɨx oidha'",
    ),
    (
        "H7161",
        "H3581",
        "HORN_STRENGTH",
        "de cuerno elevado",
        "na jix a'aa'",
    ),
    (
        "H0168",
        "H1004",
        "TENT_HOUSE",
        "de tienda móvil",
        "na jix moo' kiicham",
    ),
    (
        "H5178",
        "H3701",
        "BRONZE_METAL",
        "de bronce bruñido",
        "na jix uam vainom",
    ),
    (
        "H3800",
        "H2091",
        "FINE_GOLD_GOLD",
        "de oro acendrado",
        "na jix tasi' ooro",
    ),
];

/// Resuelve una raíz Extra-NT del Antiguo Testamento (`~600` raíces de flora, fauna, arquitectura y utensilios)
/// mediante el grafo tipológico `CLICS³` con **Veto de Designador Rígido de Kripke** (`Kripke 1980`)
/// y **Veto de Presión Anti-Colisión de Necesidad Comunicativa (`Karjus, Blythe, Kirby & Smith 2021`, `andreskarjus/colexification_experiment`, `D5-C+`, `GOLD-608`)**:
/// - Si `strong_code` es un designador rígido vetado (`H3917` *Lilit*, `H2265` *Habacuc*, `H5984` *amonita*), prohíbe colexificación genérica y emite el clasificador ontológico NSM + nombre propio transliterado.
/// - Si `strong_code` ya está directamente en `nt_attested_lexicon`, devuelve el lexema directo.
/// - Si `strong_code` se resuelve vía una arista `(extra_nt_strong -> neighbor_strong)` de `CLICS3_EXTRA_NT_COLEXIFICATION_EDGES`:
///   - Verifica si `neighbor_strong` **co-ocurre en el mismo versículo (`verse_strongs`)**.
///   - Si **NO co-ocurre** ($P_{\text{colisión}} = 0$), devuelve el lexema limpio de `neighbor_strong`.
///   - Si **SÍ co-ocurre en el mismo versículo**, adjunta el diferenciador morfosintáctico NSM según el perfil `TypologySynthGrammarProfile` para impedir colisión homonímica dentro del versículo.
pub fn resolve_extra_nt_root_with_clics3_anticollision(
    strong_code: &str,
    verse_strongs: &[&str],
    nt_attested_lexicon: &HashMap<String, String>,
    profile: &crate::polyglot::TypologySynthGrammarProfile,
) -> Option<String> {
    let norm = if let Some((p, n)) = normalize_strongs_code(strong_code) {
        format!("{}{:04}", p, n)
    } else {
        strong_code.trim().to_string()
    };

    // 1. Veto de Designador Rígido de Kripke (especies hapax y etnónimos/antropónimos)
    match norm.as_str() {
        "H3917" => {
            return Some(if profile.lang_code == "stp" {
                normalize_odam_inali_saltillo("uhuv na tukaa' Lilit")
            } else {
                "ave nocturna Lilit".to_string()
            });
        }
        "H2265" => return Some("Habacuc".to_string()),
        "H5984" => {
            return Some(if profile.lang_code == "stp" {
                normalize_odam_inali_saltillo("gui' na Amón kam")
            } else {
                "amonita".to_string()
            });
        }
        _ => {}
    }

    // 2. Búsqueda directa en el léxico atestiguado del NT
    if let Some(direct) = nt_attested_lexicon.get(&norm) {
        return Some(direct.clone());
    }

    // 3. Búsqueda en el grafo de colexificación CLICS³ con Veto de Anti-Colisión en el mismo versículo
    for &(src_h, dst_neighbor, _label, mod_es, mod_odam) in CLICS3_EXTRA_NT_COLEXIFICATION_EDGES {
        if src_h == norm
            && let Some(base_lexeme) = nt_attested_lexicon.get(dst_neighbor) {
                let neighbor_cooccurs_in_same_verse = verse_strongs.iter().any(|&vs| {
                    vs.split('|').any(|part| {
                        let p_norm = if let Some((p, n)) = normalize_strongs_code(part) {
                            format!("{}{:04}", p, n)
                        } else {
                            part.trim().to_string()
                        };
                        p_norm == dst_neighbor
                    })
                });
                if neighbor_cooccurs_in_same_verse {
                    let modifier = if profile.lang_code == "stp" || profile.lang_code == "aud" {
                        mod_odam
                    } else {
                        mod_es
                    };
                    return Some(format!("{} {}", base_lexeme, modifier));
                }
                return Some(base_lexeme.clone());
            }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stp_direct_strong_lexicon_vetoes_cldf_hubs_and_preserves_attested_roots() {
        let direct = load_stp_direct_strong_lexicon(None);
        for (sid, phrase) in &direct.stp_by_strong {
            let norm = phrase.replace('\u{A78C}', "'").to_lowercase();
            assert_ne!(
                norm, "ñi'ook",
                "V2LH-05 hub veto must strip degenerate CLDF target 'ñi'ook' (was attached to {sid})"
            );
            assert_ne!(
                norm, "tas",
                "V2LH-05 hub veto must strip degenerate CLDF target 'tas' (was attached to {sid})"
            );
        }
        assert_eq!(
            resolve_strong_specific_branch_lexeme("H0216", "luz", "stp"),
            "tasi\u{A78C}"
        );
    }
}
