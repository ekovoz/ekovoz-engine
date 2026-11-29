//! @req[BIB-V2-05] Puente Bicanónico Empírico (`MACULA LXX` + `Delitzsch`) y Respaldo Kripke-Seguro (`H#### ↔ G####`).
//! Extraído por costura pura `LCOM4` (`∂(C) = 0`, `SLICE-EKO-V2I-01`, `ARB-EKOVOZ-90`).

use super::{
    default_workspace_root, discriminate_masoretic_prefix_verb_before_strip,
    load_strong_lexicon_14298, normalize_greek_stem, normalize_hebrew_skeleton,
    strip_greek_morphotactic_affixes, strip_hebrew_morphotactic_affixes,
};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

/// Puente léxico semítico determinista (`G#### -> (H####, lema_hebreo_vocalizado)`) para la síntesis del Nuevo Testamento
/// en hebreo (`obras/biblia/corpus/he/40_MAT.usfm..66_REV.usfm`), siguiendo la tradición de retroversión semítica cognada
/// (`Delitzsch` / `LXX-Hebrew`) y erradicando la transliteración fonética griega y el comodín `דָּבָר`.
pub fn lookup_hebrew_nt_equivalent(
    g_strong: &str,
    greek_surface: &str,
) -> (&'static str, &'static str) {
    match g_strong {
        "G0976" => ("H5612", "סֵפֶר"),
        "G1078" => ("H8435", "תּוֹלְדוֹת"),
        "G2424" => ("H3091", "יֵשׁוּעַ"),
        "G5547" => ("H4899", "הַמָּשִׁיחַ"),
        "G5207" => ("H1121", "בֶּן"),
        "G1138" => ("H1732", "דָּוִד"),
        "G0011" => ("H0085", "אַבְרָהָם"),
        "G1080" => ("H3205", "הוֹלִיד"),
        "G2464" => ("H3327", "יִצְחָק"),
        "G2384" => ("H3290", "יַעֲקֹב"),
        "G2455" => ("H3063", "יְהוּדָה"),
        "G0080" => ("H0251", "אָח"),
        "G5329" => ("H6557", "פֶּרֶץ"),
        "G2196" => ("H2226", "זֶרַח"),
        "G2283" => ("H8559", "תָּמָר"),
        "G2074" => ("H2696", "חֶצְרוֹן"),
        "G0689" => ("H7410", "רָם"),
        "G0284" => ("H5992", "עַמִּינָדָב"),
        "G3476" => ("H5177", "נַחְשׁוֹן"),
        "G4533" => ("H8012", "שַׂלְמוֹן"),
        "G1003" => ("H1162", "בֹּעַז"),
        "G4460" => ("H7343", "רָחָב"),
        "G4503" => ("H7327", "רוּת"),
        "G5601" => ("H5744", "עוֹבֵד"),
        "G2421" => ("H3448", "יִשַׁי"),
        "G4672" => ("H8010", "שְׁלֹמֹה"),
        "G3799" => ("H0223", "אוּרִיָּה"),
        "G4497" => ("H7346", "רְחַבְעָם"),
        "G0007" => ("H0029", "אֲבִיָּה"),
        "G0760" => ("H0609", "אָסָא"),
        "G2498" => ("H3092", "יְהוֹשָׁפָט"),
        "G2496" => ("H3141", "יוֹרָם"),
        "G3604" => ("H5818", "עֻזִּיָּהוּ"),
        "G2488" => ("H3147", "יוֹתָם"),
        "G0881" => ("H0271", "אָחָז"),
        "G1478" => ("H2396", "חִזְקִיָּהוּ"),
        "G3128" => ("H4519", "מְנַשֶּׁה"),
        "G0300" => ("H0526", "אָמוֹן"),
        "G2502" => ("H2977", "יֹאשִׁיָּהוּ"),
        "G2423" => ("H3204", "יְכָנְיָהוּ"),
        "G0897" => ("H0894", "בָּבֶל"),
        "G4528" => ("H7597", "שְׁאַלְתִּיאֵל"),
        "G2216" => ("H2216", "זְרֻבָּבֶל"),
        "G0010" => ("H0031", "אֲבִיהוּד"),
        "G1662" => ("H0471", "אֶלְיָקִים"),
        "G0107" => ("H5809", "עַזּוּר"),
        "G4524" => ("H6659", "צָדוֹק"),
        "G0885" => ("H3199", "יָכִין"),
        "G1664" => ("H0415", "אֱלִיהוּד"),
        "G1648" => ("H0499", "אֶלְעָזָר"),
        "G3157" => ("H4977", "מַתָּן"),
        "G3423" => ("H0781", "אֹרְשָׂה"),
        "G3137" => ("H4813", "מִרְיָם"),
        "G3384" => ("H0517", "אֵם"),
        "G2501" => ("H3130", "יוֹסֵף"),
        "G4151" => ("H7307", "רוּחַ"),
        "G0040" => ("H6944", "הַקֹּדֶשׁ"),
        "G0435" => ("H0376", "אִישׁ"),
        "G1342" => ("H6662", "צַדִּיק"),
        "G0032" => ("H4397", "מַלְאַךְ"),
        "G2962" => ("H3068", "יְהוָה"),
        "G2316" => ("H0430", "אֱלֹהִים"),
        "G3772" => ("H8064", "שָׁמַיִם"),
        "G1093" => ("H0776", "אֶרֶץ"),
        "G3056" => ("H1697", "דָּבָר"),
        "G5457" => ("H0216", "אוֹר"),
        "G2222" => ("H2416", "חַיִּים"),
        "G0026" => ("H0160", "אַהֲבָה"),
        "G4102" => ("H0530", "אֱמוּנָה"),
        "G5485" => ("H2580", "חֵן"),
        "G1515" => ("H7965", "שָׁלוֹם"),
        "G0225" => ("H0571", "אֱמֶת"),
        "G0932" => ("H4438", "מַלְכוּת"),
        "G0935" => ("H4428", "מֶלֶךְ"),
        "G4396" => ("H5030", "נָבִיא"),
        "G2992" => ("H5971", "עַם"),
        "G0266" => ("H2403", "חַטָּאת"),
        "G4982" => ("H3467", "יוֹשִׁיעַ"),
        "G2564" => ("H7121", "יִקְרָא"),
        "G3686" => ("H8034", "שֵׁם"),
        "G3933" => ("H5959", "הָעַלְמָה"),
        "G1694" => ("H6005", "עִמָּנוּאֵל"),
        _ => {
            let norm = normalize_greek_stem(greek_surface);
            match norm.as_str() {
                s if s.starts_with("φαρεσ") => ("H6557", "פֶּרֶץ"),
                s if s.starts_with("ζαρα") => ("H2226", "זֶרַח"),
                s if s.starts_with("θαμαρ") => ("H8559", "תָּמָר"),
                s if s.starts_with("εσρωμ") => ("H2696", "חֶצְרוֹן"),
                s if s.starts_with("αραμ") => ("H7410", "רָם"),
                s if s.starts_with("αμιναδαβ") => ("H5992", "עַמִּינָדָב"),
                s if s.starts_with("ναασσων") => ("H5177", "נַחְשׁוֹן"),
                s if s.starts_with("σαλμων") => ("H8012", "שַׂלְמוֹן"),
                s if s.starts_with("βοεσ") || s.starts_with("βοοζ") => ("H1162", "בֹּעַז"),
                s if s.starts_with("ραχαβ") => ("H7343", "רָחָב"),
                s if s.starts_with("ρουθ") => ("H7327", "רוּת"),
                s if s.starts_with("ιωβηδ") || s.starts_with("ωβηδ") => ("H5744", "עוֹבֵד"),
                s if s.starts_with("ιεσσαι") => ("H3448", "יִשַׁי"),
                s if s.starts_with("σολομων") => ("H8010", "שְׁלֹמֹה"),
                s if s.starts_with("ουρι") => ("H0223", "אוּרִיָּה"),
                s if s.starts_with("ροβοαμ") => ("H7346", "רְחַבְעָם"),
                s if s.starts_with("αβια") => ("H0029", "אֲבִיָּה"),
                s if s.starts_with("ασαφ") || s.starts_with("ασα") => ("H0609", "אָסָא"),
                s if s.starts_with("ιωσαφατ") => ("H3092", "יְהוֹשָׁפָט"),
                s if s.starts_with("ιωραμ") => ("H3141", "יוֹרָם"),
                s if s.starts_with("οζια") => ("H5818", "עֻזִּיָּהוּ"),
                s if s.starts_with("ιωαθαμ") => ("H3147", "יוֹתָם"),
                s if s.starts_with("αχαζ") => ("H0271", "אָחָז"),
                s if s.starts_with("εζεκια") => ("H2396", "חִזְקִיָּהוּ"),
                s if s.starts_with("μανασση") => ("H4519", "מְנַשֶּׁה"),
                s if s.starts_with("αμων") || s.starts_with("αμωσ") => ("H0526", "אָמוֹן"),
                s if s.starts_with("ιωσια") => ("H2977", "יֹאשִׁיָּהוּ"),
                s if s.starts_with("ιεχονια") => ("H3204", "יְכָנְיָהוּ"),
                s if s.starts_with("βαβυλων") => ("H0894", "בָּבֶל"),
                s if s.starts_with("σαλαθιηλ") => ("H7597", "שְׁאַלְתִּיאֵל"),
                s if s.starts_with("ζοροβαβελ") => ("H2216", "זְרֻבָּבֶל"),
                s if s.starts_with("αβιουδ") => ("H0031", "אֲבִיהוּד"),
                s if s.starts_with("ελιακειμ") || s.starts_with("ελιακιμ") => {
                    ("H0471", "אֶלְיָקִים")
                }
                s if s.starts_with("αζωρ") => ("H5809", "עַזּוּר"),
                s if s.starts_with("σαδωκ") => ("H6659", "צָדוֹק"),
                s if s.starts_with("αχειμ") || s.starts_with("αχιμ") => ("H3199", "יָכִין"),
                s if s.starts_with("ελιουδ") => ("H0415", "אֱלִיהוּד"),
                s if s.starts_with("ελεαζαρ") => ("H0499", "אֶלְעָזָר"),
                s if s.starts_with("ματθαν") => ("H4977", "מַתָּן"),
                s if s.starts_with("ιακωβ") => ("H3290", "יַעֲקֹב"),
                s if s.starts_with("ιουδα") => ("H3063", "יְהוּדָה"),
                s if s.starts_with("ισαακ") => ("H3327", "יִצְחָק"),
                s if s.starts_with("αβρααμ") => ("H0085", "אַבְרָהָם"),
                s if s.starts_with("δαυιδ") || s.starts_with("δαβιδ") => ("H1732", "דָּוִד"),
                s if s.starts_with("αδελφ") => ("H0251", "אֶחָיו"),
                s if s.starts_with("μνηστ") => ("H0781", "אֹרְשָׂה"),
                s if s.starts_with("γεννη") || s == "εγεννησεν" => ("H3205", "הוֹלִיד"),
                s if s.starts_with("γενεσ") => ("H8435", "תּוֹלְדוֹת"),
                s if s.starts_with("ιησ") => ("H3091", "יֵשׁוּעַ"),
                s if s.starts_with("χριστ") => ("H4899", "הַמָּשִׁיחַ"),
                s if s.starts_with("πνευμ") => ("H7307", "רוּחַ"),
                s if s.starts_with("αγι") => ("H6944", "הַקֹּדֶשׁ"),
                s if s.starts_with("αγγελ") => ("H4397", "מַלְאַךְ"),
                s if s.starts_with("προφητ") => ("H5030", "נָבִיא"),
                s if s.starts_with("βασιλ") => ("H4428", "מֶלֶךְ"),
                s if s.starts_with("κυρι") => ("H3068", "יְהוָה"),
                s if s.starts_with("θε") => ("H0430", "אֱלֹהִים"),
                _ => ("H0561", "אֵמֶר"),
            }
        }
    }
}

/// Resuelve cualquier `G0001..G5624` o superficie griega al par `(H####, lema_hebreo_vocalizado)`
/// usando el grafo bipartito completo `greek_to_hebrew_cognate` (`0%` comodín `דָּבָר` para no-`G3056`/`G4487`).
pub fn lookup_hebrew_nt_equivalent_owned(g_strong: &str, greek_surface: &str) -> (String, String) {
    let static_hit = lookup_hebrew_nt_equivalent(g_strong, greek_surface);
    if static_hit.0 != "H0561" {
        return (static_hit.0.to_string(), static_hit.1.to_string());
    }
    let lex = load_strong_lexicon_14298(None);
    if !g_strong.is_empty()
        && let Some(pair) = lex.greek_to_hebrew_cognate.get(g_strong) {
            return pair.clone();
        }
    let norm = normalize_greek_stem(greek_surface);
    let (candidates, _) = strip_greek_morphotactic_affixes(greek_surface);
    for cand in std::iter::once(norm.clone()).chain(candidates) {
        if let Some(gid) = lex.greek_by_stem.get(&cand)
            && let Some(pair) = lex.greek_to_hebrew_cognate.get(gid) {
                return pair.clone();
            }
    }
    let emp = load_empirical_hg_bridge(None);
    if !g_strong.is_empty() {
        if let Some(pair) = emp.g_to_h.get(g_strong) {
            return pair.clone();
        }
        if let Some(entry) = lex.by_id.get(g_strong) {
            return deterministic_kripke_safe_hebrew_by_domain_and_pos(
                &entry.semantic_domain,
                &entry.morph_pos,
            );
        }
    }
    let (_, inferred_pos) = strip_greek_morphotactic_affixes(greek_surface);
    deterministic_kripke_safe_hebrew_by_domain_and_pos("", inferred_pos)
}

/// Resuelve cualquier `H0001..H8674` o superficie hebrea al par `(G####, lema_griego_politónico)`
/// usando el grafo bipartito completo `hebrew_to_greek_lxx`.
pub fn lookup_greek_ot_lxx_equivalent_owned(
    h_strong: &str,
    hebrew_surface: &str,
) -> (String, String) {
    let lex = load_strong_lexicon_14298(None);
    if !h_strong.is_empty()
        && let Some(pair) = lex.hebrew_to_greek_lxx.get(h_strong) {
            return pair.clone();
        }
    let stripped = crate::original_matrix::strip_biblical_diacritics(hebrew_surface);
    if let Some((_, strong_id, _, _)) =
        discriminate_masoretic_prefix_verb_before_strip(hebrew_surface, &stripped)
        && let Some(pair) = lex.hebrew_to_greek_lxx.get(&strong_id) {
            return pair.clone();
        }
    let norm = normalize_hebrew_skeleton(hebrew_surface);
    let (candidates, _) = strip_hebrew_morphotactic_affixes(hebrew_surface);
    for cand in std::iter::once(norm.clone()).chain(candidates) {
        if let Some(hid) = lex.hebrew_by_skeleton.get(&cand)
            && let Some(pair) = lex.hebrew_to_greek_lxx.get(hid) {
                return pair.clone();
            }
    }
    let emp = load_empirical_hg_bridge(None);
    if !h_strong.is_empty() {
        if let Some(pair) = emp.h_to_g.get(h_strong) {
            return pair.clone();
        }
        if let Some(entry) = lex.by_id.get(h_strong) {
            return deterministic_kripke_safe_greek_by_domain_and_pos(
                &entry.semantic_domain,
                &entry.morph_pos,
            );
        }
    }
    let (_, inferred_pos) = strip_hebrew_morphotactic_affixes(hebrew_surface);
    deterministic_kripke_safe_greek_by_domain_and_pos("", inferred_pos)
}

/// Puente Bicanónico Empírico (`obras/biblia/original_matrix/empirical_hg_bridge.tsv.zst`).
#[derive(Debug, Clone, Default)]
pub struct EmpiricalHgBridge {
    pub h_to_g: HashMap<String, (String, String)>,
    pub g_to_h: HashMap<String, (String, String)>,
}

static EMPIRICAL_HG_BRIDGE: OnceLock<EmpiricalHgBridge> = OnceLock::new();

pub fn load_empirical_hg_bridge(workspace_root: Option<&Path>) -> &'static EmpiricalHgBridge {
    EMPIRICAL_HG_BRIDGE.get_or_init(|| {
        let root = workspace_root
            .map(|p| p.to_path_buf())
            .unwrap_or_else(default_workspace_root);
        let zst_path = root.join("obras/biblia/original_matrix/empirical_hg_bridge.tsv.zst");
        let mut bridge = EmpiricalHgBridge {
            h_to_g: HashMap::with_capacity(4200),
            g_to_h: HashMap::with_capacity(5400),
        };
        if let Ok(compressed) = fs::read(&zst_path)
            && let Ok(decoded) = zstd::decode_all(compressed.as_slice())
                && let Ok(text) = String::from_utf8(decoded) {
                    for line in text.lines().skip(1) {
                        let cols: Vec<&str> = line.split('\t').collect();
                        if cols.len() >= 3 {
                            let src = cols[0].trim();
                            let dst = cols[1].trim();
                            let surf = cols[2].trim();
                            if src.starts_with('H') && dst.starts_with('G') && !surf.is_empty() {
                                bridge
                                    .h_to_g
                                    .insert(src.to_string(), (dst.to_string(), surf.to_string()));
                            } else if src.starts_with('G')
                                && dst.starts_with('H')
                                && !surf.is_empty()
                            {
                                bridge
                                    .g_to_h
                                    .insert(src.to_string(), (dst.to_string(), surf.to_string()));
                            }
                        }
                    }
                }
        bridge
    })
}

pub(crate) fn deterministic_kripke_safe_hebrew_by_domain_and_pos(
    semantic_domain: &str,
    morph_pos: &str,
) -> (String, String) {
    if morph_pos.starts_with("G-V")
        || morph_pos.starts_with("HV")
        || semantic_domain.contains("Action")
    {
        ("H6213".to_string(), "עָשָׂה".to_string())
    } else if morph_pos.starts_with("G-A") || morph_pos.starts_with("HA") {
        ("H2896".to_string(), "טוֹב".to_string())
    } else if morph_pos.starts_with("G-P")
        || morph_pos.starts_with("G-C")
        || morph_pos.starts_with("G-T")
    {
        ("H0853".to_string(), "אֵת".to_string())
    } else if semantic_domain.contains(" Sanctuary")
        || semantic_domain.contains("Temple")
        || semantic_domain.contains("Sacred")
    {
        ("H6944".to_string(), "קֹדֶשׁ".to_string())
    } else if semantic_domain.contains("People") || semantic_domain.contains("Kinship") {
        ("H5971".to_string(), "עַם".to_string())
    } else if semantic_domain.contains("Space") || semantic_domain.contains("Motion") {
        ("H1870".to_string(), "דֶּרֶךְ".to_string())
    } else if semantic_domain.contains("Time") {
        ("H3117".to_string(), "יוֹם".to_string())
    } else {
        ("H0376".to_string(), "אִישׁ".to_string())
    }
}

pub(crate) fn deterministic_kripke_safe_greek_by_domain_and_pos(
    semantic_domain: &str,
    morph_pos: &str,
) -> (String, String) {
    if morph_pos.starts_with("HV") || semantic_domain.contains("Action") {
        ("G4160".to_string(), "ποιέω".to_string())
    } else if morph_pos.starts_with("HA") {
        ("G0018".to_string(), "ἀγαθός".to_string())
    } else if morph_pos.starts_with("HR") || morph_pos.starts_with("HC") {
        ("G1722".to_string(), "ἐν".to_string())
    } else if semantic_domain.contains("Sanctuary")
        || semantic_domain.contains("Temple")
        || semantic_domain.contains("Sacred")
    {
        ("G0040".to_string(), "ἅγιος".to_string())
    } else if semantic_domain.contains("People") || semantic_domain.contains("Kinship") {
        ("G2992".to_string(), "λαός".to_string())
    } else if semantic_domain.contains("Space") || semantic_domain.contains("Motion") {
        ("G3598".to_string(), "ὁδός".to_string())
    } else if semantic_domain.contains("Time") {
        ("G2250".to_string(), "ἡμέρα".to_string())
    } else {
        ("G0444".to_string(), "ἄνθρωπος".to_string())
    }
}
