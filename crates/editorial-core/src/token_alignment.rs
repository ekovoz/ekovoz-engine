//! @ekovoz-spec[REQ-BIB-004 | Decisiones 4C, 34C | biblias.md:L1165]
//! Alineador determinista de tokens (Ronda 19, D3): Needleman-Wunsch (1970, `10.1016/0022-2836(70)90057-4`)
//! sobre claves de superficie normalizadas y LCS sobre secuencias de números Strong. Todo token sin pareja
//! exacta recibe un `ResidualKind`; ningún residuo se resuelve en silencio.

/// Tipo de residuo de alineación (columna `kind` de `alignment_residuals.tsv`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ResidualKind {
    /// Forma Ketiv (consonántica, sin puntos) que precede a su Qere vocalizado en la Col 3;
    /// MACULA solo anota el Qere.
    KetivQere,
    /// El texto de la Col 3 corresponde a otro versículo hebreo distinto del indicado por la
    /// versificación inglesa (`eng.vrs`).
    Versification,
    /// Versículo ausente del SR (texto del Textus Receptus); se anota desde TAGNT edición TR.
    TrSupplement,
    /// Token emparejado posicionalmente con una forma distinta de la fuente: no se toma su anotación.
    SurfaceVariant,
    /// Token sin pareja en la fuente.
    Unmatched,
}

impl ResidualKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            ResidualKind::KetivQere => "KETIV_QERE",
            ResidualKind::Versification => "VERSIFICATION",
            ResidualKind::TrSupplement => "TR_SUPPLEMENT",
            ResidualKind::SurfaceVariant => "SURFACE_VARIANT",
            ResidualKind::Unmatched => "UNMATCHED",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "KETIV_QERE" => Some(ResidualKind::KetivQere),
            "VERSIFICATION" => Some(ResidualKind::Versification),
            "TR_SUPPLEMENT" => Some(ResidualKind::TrSupplement),
            "SURFACE_VARIANT" => Some(ResidualKind::SurfaceVariant),
            "UNMATCHED" => Some(ResidualKind::Unmatched),
            _ => None,
        }
    }
}

/// Clave hebrea: solo consonantes (`U+05D0..U+05EA`) con finales normalizadas.
pub fn hebrew_key(token: &str) -> String {
    crate::strong_lexicon::normalize_hebrew_skeleton(token)
}

/// Clave griega: sin diacríticos, minúsculas, `ς → σ`, sin `˚`, `¶` ni puntuación.
pub fn greek_key(token: &str) -> String {
    crate::strong_lexicon::normalize_greek_stem(token)
}

/// `true` si el token es hebreo consonántico sin ningún signo vocálico (forma Ketiv de la WLC).
pub fn is_unpointed_hebrew(token: &str) -> bool {
    let has_letters = token.chars().any(|c| ('\u{05D0}'..='\u{05EA}').contains(&c));
    let has_points = token
        .chars()
        .any(|c| ('\u{05B0}'..='\u{05BC}').contains(&c) || matches!(c, '\u{05C1}' | '\u{05C2}' | '\u{05C7}'));
    has_letters && !has_points
}

/// Par alineado: índice en `a`, índice en `b` (cualquiera puede faltar si hay hueco).
pub type AlignedPair = (Option<usize>, Option<usize>);

const MATCH: i32 = 2;
const MISMATCH: i32 = -1;
const GAP: i32 = -1;

/// Alineación global de Needleman-Wunsch. Empates: diagonal, luego hueco en `b`, luego hueco en `a`.
pub fn needleman_wunsch(a: &[String], b: &[String]) -> Vec<AlignedPair> {
    let (n, m) = (a.len(), b.len());
    let mut score = vec![vec![0i32; m + 1]; n + 1];
    for i in 1..=n {
        score[i][0] = score[i - 1][0] + GAP;
    }
    for j in 1..=m {
        score[0][j] = score[0][j - 1] + GAP;
    }
    for i in 1..=n {
        for j in 1..=m {
            let s = if !a[i - 1].is_empty() && a[i - 1] == b[j - 1] { MATCH } else { MISMATCH };
            let diag = score[i - 1][j - 1] + s;
            let up = score[i - 1][j] + GAP;
            let left = score[i][j - 1] + GAP;
            score[i][j] = diag.max(up).max(left);
        }
    }
    let mut out = Vec::with_capacity(n.max(m));
    let (mut i, mut j) = (n, m);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 {
            let s = if !a[i - 1].is_empty() && a[i - 1] == b[j - 1] { MATCH } else { MISMATCH };
            if score[i][j] == score[i - 1][j - 1] + s {
                out.push((Some(i - 1), Some(j - 1)));
                i -= 1;
                j -= 1;
                continue;
            }
        }
        if i > 0 && score[i][j] == score[i - 1][j] + GAP {
            out.push((Some(i - 1), None));
            i -= 1;
        } else {
            out.push((None, Some(j - 1)));
            j -= 1;
        }
    }
    out.reverse();
    out
}

/// Número de pares con clave idéntica en una alineación.
pub fn exact_matches(a: &[String], b: &[String], pairs: &[AlignedPair]) -> usize {
    pairs
        .iter()
        .filter(|(x, y)| matches!((x, y), (Some(i), Some(j)) if !a[*i].is_empty() && a[*i] == b[*j]))
        .count()
}

/// Subsecuencia común más larga sobre números Strong: devuelve los pares `(i, j)` emparejados.
#[cfg(test)]
fn lcs_by_strong(a: &[u32], b: &[u32]) -> Vec<(usize, usize)> {
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] != 0 && a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut out = Vec::with_capacity(dp[0][0] as usize);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if a[i] != 0 && a[i] == b[j] {
            out.push((i, j));
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// Igual longitud máxima de Strong que `lcs_by_strong`, pero desempata maximizando coincidencias
/// exactas de clave de superficie (`greek_key`) para no capturar huecos vecinos con Strong repetido
/// (p. ej. ACT 18:7 `Τιτίου [G5101] Ἰούστου [G2459]` vs MACULA `Τιτίου [G2459] Ἰούστου [G2459]`).
fn lcs_by_strong_prefer_key(
    a: &[u32],
    a_keys: &[String],
    b: &[u32],
    b_keys: &[String],
) -> Vec<(usize, usize)> {
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![vec![(0u32, 0u32); m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            let skip = dp[i + 1][j].max(dp[i][j + 1]);
            if a[i] != 0 && a[i] == b[j] {
                let key_bonus = u32::from(!a_keys[i].is_empty() && a_keys[i] == b_keys[j]);
                let take = (dp[i + 1][j + 1].0 + 1, dp[i + 1][j + 1].1 + key_bonus);
                dp[i][j] = take.max(skip);
            } else {
                dp[i][j] = skip;
            }
        }
    }
    let mut out = Vec::with_capacity(dp[0][0].0 as usize);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if a[i] != 0 && a[i] == b[j] {
            let key_bonus = u32::from(!a_keys[i].is_empty() && a_keys[i] == b_keys[j]);
            let take = (dp[i + 1][j + 1].0 + 1, dp[i + 1][j + 1].1 + key_bonus);
            if dp[i][j] == take {
                out.push((i, j));
                i += 1;
                j += 1;
                continue;
            }
        }
        if dp[i + 1][j] >= dp[i][j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    out
}

/// Razón jerárquica de emparejamiento entre un token del texto base (`SR`) y un testigo (`MACULA`/`TAGNT`)
/// siguiendo el esquema desacoplado de niveles de `bsesic/trace` (`tiered_score`, `D7-A` / `ARB-EKOVOZ-124`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AlignReason {
    /// Emparejado en Pasada 1 por subsecuencia común más larga de número Strong exacto.
    StrongExact,
    /// Emparejado en Pasada 2 estrictamente sobre huecos no emparejados cuando `greek_key` coincide 1:1.
    GreekKeyConsensus,
    /// Token sin pareja verificada entre testigo y texto base.
    Unmatched,
}

/// Alineación en 2 pasadas (`D7-A`, `ARB-EKOVOZ-124`):
/// - Pasada 1 (`StrongExact`): anclas monótonas vía `lcs_by_strong_prefer_key`.
/// - Pasada 2 (`GreekKeyConsensus`): únicamente dentro de cada intervalo estricto entre anclas consecutivas
///   `(i_lo..i_hi, j_lo..j_hi)` donde ambos sub-slices no están vacíos, ejecuta `needleman_wunsch` sobre
///   claves normalizadas (`greek_key`) y retiene solo coincidencias exactas `!a.is_empty() && a == b`,
///   garantizando `0%` de sobre-alineación en variantes textuales.
pub fn align_sr_with_witness_two_pass(
    sr_strongs: &[u32],
    sr_keys: &[String],
    wit_strongs: &[u32],
    wit_keys: &[String],
) -> Vec<(usize, usize, AlignReason)> {
    debug_assert_eq!(sr_strongs.len(), sr_keys.len());
    debug_assert_eq!(wit_strongs.len(), wit_keys.len());

    let anchors = lcs_by_strong_prefer_key(sr_strongs, sr_keys, wit_strongs, wit_keys);
    let mut out = Vec::with_capacity(anchors.len() + 8);
    let mut prev_i = 0usize;
    let mut prev_j = 0usize;

    let fill_gap = |i_lo: usize, i_hi: usize, j_lo: usize, j_hi: usize, out: &mut Vec<(usize, usize, AlignReason)>| {
        if i_lo >= i_hi || j_lo >= j_hi {
            return;
        }
        let sub_a = &sr_keys[i_lo..i_hi];
        let sub_b = &wit_keys[j_lo..j_hi];
        for (a_opt, b_opt) in needleman_wunsch(sub_a, sub_b) {
            if let (Some(di), Some(dj)) = (a_opt, b_opt) {
                let ka = &sub_a[di];
                let kb = &sub_b[dj];
                if !ka.is_empty() && ka == kb {
                    out.push((i_lo + di, j_lo + dj, AlignReason::GreekKeyConsensus));
                }
            }
        }
    };

    for &(ai, aj) in &anchors {
        fill_gap(prev_i, ai, prev_j, aj, &mut out);
        out.push((ai, aj, AlignReason::StrongExact));
        prev_i = ai + 1;
        prev_j = aj + 1;
    }
    fill_gap(prev_i, sr_strongs.len(), prev_j, wit_strongs.len(), &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(words: &[&str], f: fn(&str) -> String) -> Vec<String> {
        words.iter().map(|w| f(w)).collect()
    }

    #[test]
    fn identical_sequences_align_one_to_one() {
        // GEN 1:1 (WLC del repo y MACULA Hebrew comparten la misma secuencia)
        let ours = ["בְּרֵאשִׁ֖ית", "בָּרָ֣א", "אֱלֹהִ֑ים", "אֵ֥ת", "הַשָּׁמַ֖יִם", "וְאֵ֥ת", "הָאָֽרֶץ"];
        let src = ["בְּרֵאשִׁ֖ית", "בָּרָ֣א", "אֱלֹהִ֑ים", "אֵ֥ת", "הַשָּׁמַ֖יִם", "וְאֵ֥ת", "הָאָֽרֶץ׃"];
        let a = keys(&ours, hebrew_key);
        let b = keys(&src, hebrew_key);
        let pairs = needleman_wunsch(&a, &b);
        assert_eq!(pairs.len(), 7);
        assert_eq!(exact_matches(&a, &b, &pairs), 7);
        assert!(pairs.iter().enumerate().all(|(k, p)| *p == (Some(k), Some(k))));
    }

    #[test]
    fn single_insertion_shifts_without_cascade() {
        // 1CH 1:11: la Col 3 trae el Ketiv `לודיים` antes del Qere `לוּדִ֧ים`; MACULA solo el Qere.
        let ours = ["וּמִצְרַ֡יִם", "יָלַ֞ד", "אֶת", "לודיים", "לוּדִ֧ים", "וְאֶת", "עֲנָמִ֛ים", "וְאֶת", "לְהָבִ֖ים", "וְאֶת", "נַפְתֻּחִֽים"];
        let src = ["וּמִצְרַ֡יִם", "יָלַ֞ד", "אֶת־", "לוּדִ֧ים", "וְאֶת־", "עֲנָמִ֛ים", "וְאֶת־", "לְהָבִ֖ים", "וְאֶת־", "נַפְתֻּחִֽים׃"];
        let a = keys(&ours, hebrew_key);
        let b = keys(&src, hebrew_key);
        let pairs = needleman_wunsch(&a, &b);
        assert_eq!(exact_matches(&a, &b, &pairs), 10, "las 10 palabras compartidas deben emparejarse");
        assert!(pairs.contains(&(Some(3), None)), "el Ketiv queda sin pareja");
        assert!(pairs.contains(&(Some(10), Some(9))), "no hay desplazamiento en cascada al final");
        assert!(is_unpointed_hebrew(ours[3]));
        assert!(!is_unpointed_hebrew(ours[4]));
    }

    #[test]
    fn lcs_matches_sr_tagnt_mat_1_1() {
        // MAT 1:1: Strong del SR (ESN/10) y de TAGNT NA28
        let sr = [976u32, 1078, 2424, 5547, 5207, 1138, 5207, 11];
        let tagnt = [976u32, 1078, 2424, 5547, 5207, 1138, 5207, 11];
        assert_eq!(lcs_by_strong(&sr, &tagnt).len(), 8);
        // Variante con una palabra intercalada en la segunda secuencia
        let tagnt_var = [976u32, 1078, 3588, 2424, 5547, 5207, 1138, 5207, 11];
        let pairs = lcs_by_strong(&sr, &tagnt_var);
        assert_eq!(pairs.len(), 8);
        assert_eq!(pairs[2], (2, 3));
    }

    #[test]
    fn two_pass_recovers_luk3_33_act17_19_act18_7_without_overaligning_variants() {
        // LUK 3:33 fragmento: τοῦ Ἀδμὶν τοῦ Ἀρνὶ τοῦ Ἑσρὼμ
        // SR tiene 95 (G0095) y 720 (G0720); MACULA tiene 689 y 0; deben emparejarse vía GreekKeyConsensus.
        let sr_str = [3588u32, 95, 3588, 720, 3588, 2074];
        let wit_str = [3588u32, 689, 3588, 0, 3588, 2074];
        let sr_toks = ["τοῦ", "Ἀδμὶν,", "τοῦ", "Ἀρνὶ,", "τοῦ", "Ἑσρὼμ,"];
        let wit_toks = ["τοῦ", "Ἀδμὶν", "τοῦ", "Ἀρνὶ", "τοῦ", "Ἑσρὼμ"];
        let sk = keys(&sr_toks, greek_key);
        let wk = keys(&wit_toks, greek_key);
        let aligned = align_sr_with_witness_two_pass(&sr_str, &sk, &wit_str, &wk);
        assert_eq!(
            aligned,
            vec![
                (0, 0, AlignReason::StrongExact),
                (1, 1, AlignReason::GreekKeyConsensus),
                (2, 2, AlignReason::StrongExact),
                (3, 3, AlignReason::GreekKeyConsensus),
                (4, 4, AlignReason::StrongExact),
                (5, 5, AlignReason::StrongExact),
            ]
        );

        // Variante textual en el hueco (Ἀδμὶν vs Ἀράμ) NO debe sobre-alinearse en Pasada 2
        let tr_toks = ["τοῦ", "Ἀδμὶν,", "τοῦ", "Ἀρνὶ,"];
        let tr_wit = ["τοῦ", "Ἀράμ", "τοῦ", "Ἑσρὼμ"];
        let tk = keys(&tr_toks, greek_key);
        let twk = keys(&tr_wit, greek_key);
        let no_over = align_sr_with_witness_two_pass(&[3588, 95, 3588, 720], &tk, &[3588, 689, 3588, 2074], &twk);
        assert_eq!(
            no_over,
            vec![
                (0, 0, AlignReason::StrongExact),
                (2, 2, AlignReason::StrongExact),
            ]
        );

        // ACT 18:7 fragmento: ὀνόματι Τιτίου Ἰούστου σεβομένου (MACULA asigna G2459 a ambos Τιτίου e Ἰούστου).
        let act_sr_str = [3686u32, 5101, 2459, 4576];
        let act_wit_str = [3686u32, 2459, 2459, 4576];
        let act_sr_toks = ["ὀνόματι", "Τιτίου", "Ἰούστου,", "σεβομένου"];
        let act_wit_toks = ["ὀνόματι", "Τιτίου", "Ἰούστου", "σεβομένου"];
        let act_sk = keys(&act_sr_toks, greek_key);
        let act_wk = keys(&act_wit_toks, greek_key);
        let act_aligned = align_sr_with_witness_two_pass(&act_sr_str, &act_sk, &act_wit_str, &act_wk);
        assert_eq!(
            act_aligned,
            vec![
                (0, 0, AlignReason::StrongExact),
                (1, 1, AlignReason::GreekKeyConsensus),
                (2, 2, AlignReason::StrongExact),
                (3, 3, AlignReason::StrongExact),
            ]
        );
    }

    #[test]
    fn residuals_are_always_typed_and_roundtrip() {
        for k in [
            ResidualKind::KetivQere,
            ResidualKind::Versification,
            ResidualKind::TrSupplement,
            ResidualKind::SurfaceVariant,
            ResidualKind::Unmatched,
        ] {
            assert_eq!(ResidualKind::parse(k.as_str()), Some(k));
        }
        assert_eq!(ResidualKind::parse("DESCONOCIDO"), None);
        assert_eq!(greek_key("˚Χριστοῦ,"), "χριστου");
        assert_eq!(greek_key("¶Βίβλος"), "βιβλοσ");
    }

    #[test]
    fn alignment_is_deterministic_across_runs() {
        let a: Vec<String> = ["x", "y", "z", "y"].iter().map(|s| s.to_string()).collect();
        let b: Vec<String> = ["y", "z", "x", "y"].iter().map(|s| s.to_string()).collect();
        let first = needleman_wunsch(&a, &b);
        for _ in 0..10 {
            assert_eq!(needleman_wunsch(&a, &b), first);
        }
    }
}

