//! Léxico O'dam (`stp`) atestiguado L0 (`SIL 2016` NT + citas OT->NT + filtro de hubs `CLDF`, `@req[BIB-V2-08]`, `GAP-V2LF-06`, `D2-A`).
//! Módulo puro de hoja sin dependencias hacia UI ni exportación, diseñado para eliminar la inyección
//! de español en `obras/biblia/corpus/stp/01..39.usfm` mediante un marcador epistémico explícito.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

/// Marcador canónico único de abstención epistémica cuando un versículo del AT `stp` carece de
/// toda raíz O'dam atestiguada (`ZERO_ATTESTED_ROOTS`, `D1-A`, cierre balanceado `⟦...⟧` compatible con P3).
pub const STP_AT_ABSTENTION_MARKER: &str =
    "⟦— stp AT: sin raíz O'dam atestiguada · ver puente es⟧";

/// Tope máximo de grado de entrada `deg_in` permitido para una forma destino O'dam en el espejo
/// `CLDF/Concepticon`: veta hubs genéricos colapsados como `"ñi'ook"` (`deg=1,226`) y `"tas"` (`deg=9`),
/// preservando raíces reales hasta `deg <= 6` como `"oidha'"` (`deg=6`).
pub const MAX_CLDF_HUB_IN_DEGREE: usize = 6;

/// Devuelve `true` si la superficie de lectura corresponde al marcador canónico de abstención `stp` AT.
pub fn is_stp_at_abstention_marker(text: &str) -> bool {
    let trimmed = text.trim();
    trimmed == STP_AT_ABSTENTION_MARKER || trimmed.contains("⟦— stp AT:")
}

/// Devuelve `true` para morfología nominal propia (`Np`) o gentilicio hebreo/arameo (`Ng`),
/// rescatando gentilicios como `heveo`, `arqueo` y `sineo` (`GEN 10:17`).
pub fn is_attested_odam_proper_or_gentilic_morph(morph: &str) -> bool {
    morph.contains("Np") || morph.contains("Ng")
}

/// Ranuras léxicas técnicas o pactales del AT que permanecen explícitamente como huecos `[H####wlc]`
/// hasta verificación en campo (`D7-V2F` / `test_v2f_d7`).
pub fn is_technical_unattested_ot_slot(base_strong: &str) -> bool {
    matches!(
        base_strong,
        "H0061"
            | "H1285"
            | "H1709"
            | "H2233"
            | "H3205"
            | "H3899"
            | "H4135"
            | "H5769"
            | "H6965"
    )
}

fn normalize_hub_key(raw: &str) -> String {
    raw.trim()
        .replace('\u{A78C}', "'")
        .replace(['’', 'ʼ'], "'")
        .to_lowercase()
}

/// Filtra entradas `(strong_id, phrase_stp)` del espejo CLDF eliminando formas destino con grado
/// de entrada `> MAX_CLDF_HUB_IN_DEGREE` medido sobre `strong_id` únicos.
pub fn filter_cldf_stp_hubs<'a>(
    raw_entries: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Vec<(String, String)> {
    let mut collected: Vec<(String, String, String)> = Vec::new();
    let mut strongs_per_target: HashMap<String, HashSet<String>> = HashMap::new();

    for (sid_raw, phrase_raw) in raw_entries {
        let sid = sid_raw.trim();
        let phrase = phrase_raw.trim();
        if sid.is_empty() || phrase.is_empty() {
            continue;
        }
        let hub_key = normalize_hub_key(phrase);
        if hub_key.is_empty() {
            continue;
        }
        strongs_per_target
            .entry(hub_key.clone())
            .or_default()
            .insert(sid.to_string());
        collected.push((sid.to_string(), phrase.to_string(), hub_key));
    }

    collected
        .into_iter()
        .filter(|(_, _, hub_key)| {
            strongs_per_target
                .get(hub_key)
                .is_some_and(|sids| sids.len() <= MAX_CLDF_HUB_IN_DEGREE)
        })
        .map(|(sid, phrase, _)| (sid, phrase))
        .collect()
}

/// Raíces nucleares del AT atestiguadas empíricamente dentro del NT humano O'dam `SIL 2016`
/// vía citas explícitas (`canonical_ot_in_nt_quotes()` en `MAT 5:21/19:18`, `MRK 10:19`, `ROM 13:9`),
/// en forma ASCII `'` interna (normalizada a saltillo `ꞌ` al serializar USFM).
pub fn attested_odam_nt_quote_strong_lexicon() -> &'static HashMap<String, String> {
    static NT_QUOTE_ROOTS: OnceLock<HashMap<String, String>> = OnceLock::new();
    NT_QUOTE_ROOTS.get_or_init(|| {
        let mut m = HashMap::with_capacity(16);
        for &(sid, odam) in &[
            ("H7523", "ja koo'nda' gu ja'tkam"),
            ("H5003", "bɨɨm boppoda' gu u'uub"),
            ("H1589", "tɨ ɨɨxi'ñdha'"),
            ("H8267", "ja iatgi'ñdha'"),
            ("H6030", "ja iatgi'ñdha'"),
            ("H2530", "jix joi'ñdha' gu tu' no'r jumai ga'n"),
            ("H7453", "gu ja'tkam"),
        ] {
            m.insert(sid.to_string(), odam.to_string());
        }
        m
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cldf_hub_veto_decalogue_stems_ng_morph_and_abstention_marker() {
        let mut raw = vec![
            ("H0776", "oidhaꞌ"),
            ("H0127", "oidhaꞌ"),
            ("H7704", "oidhaꞌ"),
            ("H2513", "oidhaꞌ"),
            ("H4054", "oidhaꞌ"),
            ("H6160", "oidhaꞌ"),
        ];
        // Hub deg=10 > MAX_CLDF_HUB_IN_DEGREE (6): debe vetarse por completo
        let hub_strongs = [
            "H0559", "H1696", "H1697", "H5046", "H6030", "H6680", "H7121", "H8085", "H8451",
            "H2142",
        ];
        for sid in hub_strongs {
            raw.push((sid, "ñi'ook"));
        }
        let filtered = filter_cldf_stp_hubs(raw);
        assert!(
            filtered.iter().all(|(_, p)| normalize_hub_key(p) != "ñi'ook"),
            "Hub with deg=10 must be vetoed: {:?}",
            filtered
        );
        assert_eq!(
            filtered
                .iter()
                .filter(|(_, p)| normalize_hub_key(p) == "oidha'")
                .count(),
            6,
            "Valid deg=6 target oidha' must survive hub veto"
        );

        let dec = attested_odam_nt_quote_strong_lexicon();
        assert_eq!(dec.get("H7523").map(String::as_str), Some("ja koo'nda' gu ja'tkam"));
        assert_eq!(dec.get("H1589").map(String::as_str), Some("tɨ ɨɨxi'ñdha'"));
        assert!(is_attested_odam_proper_or_gentilic_morph("HTd/Ngmsa"));
        assert!(is_attested_odam_proper_or_gentilic_morph("HNp"));
        assert!(!is_attested_odam_proper_or_gentilic_morph("HNcmsa"));
        assert!(is_stp_at_abstention_marker(STP_AT_ABSTENTION_MARKER));
        assert!(!is_stp_at_abstention_marker("No matarás."));
    }
}

/// Busca coincidencia exacta o prefijada en la tabla atestiguada O'dam para paráfrasis sin inventario español ni etiquetas `[...wlc]`.
pub(crate) fn paraphrase_attested_odam_root_opt(gloss_es: &str) -> Option<&'static str> {
    let low = gloss_es.trim().to_lowercase();
    for raw_tok in low.split(|c: char| !c.is_alphabetic()) {
        if raw_tok.chars().count() < 3 {
            continue;
        }
        for &(k, v) in &[
            ("caminar", "bɨx ja'k jiim"),
            ("camin", "bɨx ja'k jiim"),
            ("habitar", "mi'x dhaas"),
            ("habit", "mi'x dhaas"),
            ("edificar", "jix duu vaak"),
            ("edific", "jix duu vaak"),
            ("plantar", "jix dhaas u'u"),
            ("plant", "jix dhaas u'u"),
            ("cantar", "bhai' ñi'ook"),
            ("cant", "bhai' ñi'ook"),
            ("sardio", "jodai na jix vɨgɨ"),
            ("topacio", "jodai na jix uam"),
            ("esmeralda", "jodai na jix chɨdɨ"),
            ("zafiro", "jodai na jix tɨkɨr"),
            ("jaspe", "jodai na jix tasñi"),
            ("querub", "juu'ñdham tɨkɨr"),
            ("seraf", "juu'ñdham tai"),
            ("sacrific", "maa'nkar na jix bhaan Jawatan"),
            ("ofrend", "maa'nkar na jix maa"),
            ("inciens", "tu' na jix bhai' uuv"),
            ("tabern", "vaak na jix bhaan Gɨ'kora'"),
            ("santuari", "vaak na jix bhaan"),
            ("becerr", "ali' vaakax"),
            ("corder", "ali' karneer"),
            ("carner", "karneer"),
            ("cabr", "chiiw"),
            ("asn", "buur"),
            ("caball", "kavaayo"),
            ("vino", "suudai' u'va"),
            ("miel", "suudai' na jix bhai'"),
            ("leche", "suudai' toja"),
            ("espad", "kuchii gɨ'"),
            ("mont", "gɨ' kavɨk"),
            ("desiert", "oidha' jix gaki"),
            ("fuent", "suudai' buusñi"),
            ("tiend", "vaak zel"),
            ("ancian", "gɨ' ja'tkam na jix maat"),
            ("sierv", "ja'tkam na tu juan"),
            ("justici", "tu' na jir bhai'"),
            ("misericordi", "i'ii'ñ na jix xoi'kam"),
            ("piedad", "i'ii'ñ na jix xoi'kam"),
            ("compasion", "i'ii'ñ na jix xoi'kam"),
            ("pecad", "tu' na cham jir bhai'"),
            ("iniquidad", "tu' na cham jir bhai'"),
            ("maldad", "tu' na cham jir bhai'"),
            ("rebelion", "tu' na cham jir bhai'"),
            ("lav", "jix suvɨɨk"),
            ("limpi", "jix suvɨɨk"),
            ("glori", "tas na jix gɨ'"),
            ("sabidur", "tɨjɨɨ'ñ na jix maat"),
            ("fuerz", "tu' na jix kavɨk"),
            ("varon", "u'vɨ"),
            ("costill", "o'o"),
            ("hues", "o'o"),
            ("carn", "chuukug"),
            ("sueñ", "koox"),
            ("dorm", "jix koox"),
            ("desnud", "cham kutun"),
            ("avergonz", "jum xibhɨ'ñ"),
            ("astut", "jix maat"),
            ("labr", "tu juan"),
            ("guard", "nukadham"),
            ("alient", "i'ii'ñ"),
            ("nariz", "daak"),
            ("polv", "oo'"),
            ("faz", "vupui"),
            ("ayud", "u'ua'tɨdham"),
            ("tom", "jix bhɨɨ"),
            ("traj", "jix bhɨɨ"),
            ("pus", "jix dhaas"),
            ("llam", "jup tɨɨt"),
            ("mand", "jix aa'ñdhix"),
            ("com", "jugi"),
            ("mor", "jix koi"),
            ("dej", "mi'x dhaas"),
            ("pacto", "tu' na tɨjɨɨ'ñ Jawatan"),
            ("pan", "tu' na jix jugi"),
            ("trig", "kai' oidha'"),
            ("mana", "tu' na jix jugi tɨkɨr"),
            ("lumbrer", "tasi' tɨkɨr"),
            ("pastor", "bipia'dam"),
            ("ovej", "kakasnir"),
            ("rebañ", "kakasnir"),
            ("prad", "oidha' jix chɨdɨ"),
            ("falt", "tu' bia'"),
            ("carec", "tu' bia'"),
            ("necesit", "jum aa'"),
        ] {
            if raw_tok == k || raw_tok.starts_with(k) {
                return Some(v);
            }
        }
    }
    None
}
