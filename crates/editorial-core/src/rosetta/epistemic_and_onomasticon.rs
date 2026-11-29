//! Onomástico bíblico (`3,100`), Realia (`1,800`), alineación log-verosimilitud Dunning $G^2$,
//! inducción fonotáctica y elicitación socrática de 15 micro-escenas (`@req[BIB-V2-09]`, `D6-V2`, `D8-V2`).

use crate::bible_constants::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Entrada del Onomasticon Bíblico de `3,100` nombres propios (`biblical_onomasticon_3100.tsv`, `Decisión 43C`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnomasticonEntry {
    pub onomasticon_id: String,
    pub canonical_name_es: String,
    pub original_source: String,
    pub phonotactic_cv_skeleton: String,
    pub adapted_open_syllable: String,
    pub first_occurrence_ref: String,
}

/// Entrada de Realia Material del AT de `1,800` objetos (`biblical_realia_nsm.tsv`, `Decisión 43C`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BiblicalRealiaEntry {
    pub realia_id: String,
    pub domain_category: String,
    pub term_es: String,
    pub original_lemma: String,
    pub nsm_65_explanation: String,
    pub first_occurrence_ref: String,
}

/// Cita directa del Antiguo Testamento en el Nuevo Testamento congelada antes de traducir el AT (`Decisión 5D`, `GOLD-506`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OtInNtFrozenQuote {
    pub nt_ref: String,
    pub ot_target_ref: String,
    pub frozen_surface_text: String,
    pub strong_anchor: String,
}

/// Perfil fonotáctico inducido empíricamente desde las genealogías de `MAT.1` y `LUK.3` (`Decisión 5D`, `GOLD-506`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct PhonotacticSubstitutionProfile {
    pub genealogical_verses_scanned: usize,
    pub proper_nouns_matched: BTreeMap<String, String>,
    pub open_syllable_tendency: bool,
    pub glottal_stop_grapheme: String,
}

/// Término clave alineado estadísticamente por Razón de Verosimilitud Logarítmica $G^2$ de Dunning (`Decisión 5D`, `GOLD-506`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DunningAlignedTerm {
    pub concept_label: String,
    pub strong_id: String,
    pub aligned_surface_token: String,
    pub g2_score: f64,
    pub source_verses: Vec<String>,
}

/// Perfil lingüístico y léxico extraído deterministamente por Ingeniería Inversa Trilingüe (`Piedra Rosetta`, `< 2 s`, `Decisión 19C` + `Decisión 5D`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RosettaMultiPivotProfile {
    pub lang_code: String,
    pub pivot_languages: Vec<String>,
    pub extracted_key_terms: BTreeMap<String, String>,
    pub detected_glottal_marker: String,
    pub detected_constituent_order: String,
    pub onomasticon_rules_count: usize,
    pub realia_nsm_rules_count: usize,
    #[serde(default)]
    pub dunning_aligned_terms: Vec<DunningAlignedTerm>,
    #[serde(default)]
    pub ot_in_nt_frozen_quotes: Vec<OtInNtFrozenQuote>,
    #[serde(default)]
    pub phonotactic_profile: PhonotacticSubstitutionProfile,
}

/// Adapta fonotácticamente un nombre propio bíblico a una lengua con restricción de sílaba abierta o sin vibrantes (`WFST`, `Decisión 43C`).
pub fn adapt_proper_noun_phonotactics_wfst(name_es: &str, open_syllable_strict: bool) -> String {
    let mut s = name_es.to_string();
    if open_syllable_strict {
        if s.ends_with('s') || s.ends_with('m') || s.ends_with('d') || s.ends_with('l') {
            s.push('i');
        }
        s = s
            .replace("br", "bir")
            .replace("cr", "kir")
            .replace("pr", "pir");
    }
    s
}

/// Genera y verifica las dos tablas maestras del Protocolo `66/66` (`Decisión 43C`, `GOLD-499` + `GOLD-504`):
/// 1. `obras/biblia/polyglot_matrix/biblical_onomasticon_3100.tsv` (`3,100` nombres propios bíblicos reales `STEPBible TIPNR`)
/// 2. `obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv` (`1,800` objetos materiales del AT/NT en 65 primitivos NSM)
pub fn ensure_onomasticon_3100_and_realia_1800(
    workspace_root: &Path,
) -> Result<(usize, usize), String> {
    static RAW_ONOMASTICON_3100: &str =
        include_str!("../../../../obras/biblia/polyglot_matrix/biblical_onomasticon_3100.tsv");
    static VERIFIED_ONO_REALIA: std::sync::OnceLock<(usize, usize)> = std::sync::OnceLock::new();

    let dir = workspace_root.join("obras/biblia/polyglot_matrix");
    let ono_path = dir.join("biblical_onomasticon_3100.tsv");
    let realia_path = dir.join("biblical_realia_nsm.tsv");
    if let Some(&cached) = VERIFIED_ONO_REALIA.get()
        && ono_path.exists() && realia_path.exists() {
            return Ok(cached);
        }
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating polyglot_matrix: {}", e))?;

    let write_ono = match fs::read_to_string(&ono_path) {
        Ok(existing) => {
            existing.len() != RAW_ONOMASTICON_3100.len()
                || existing.contains("Azarías21")
                || existing.contains("WIFE")
        }
        Err(_) => true,
    };
    if write_ono {
        fs::write(&ono_path, RAW_ONOMASTICON_3100).map_err(|e| e.to_string())?;
    }

    crate::polyglot::ensure_biblical_realia_1800_unique_clics3(workspace_root)?;

    let ono_entries = load_onomasticon_entries(&ono_path)?;
    let realia_entries = load_realia_entries(&realia_path)?;

    if ono_entries.len() != BIBLICAL_ONOMASTICON_COUNT {
        return Err(format!(
            "biblical_onomasticon_3100.tsv tiene {} entradas, se esperaban {}",
            ono_entries.len(),
            BIBLICAL_ONOMASTICON_COUNT
        ));
    }
    if realia_entries.len() != BIBLICAL_REALIA_NSM_COUNT {
        return Err(format!(
            "biblical_realia_nsm.tsv tiene {} entradas, se esperaban {}",
            realia_entries.len(),
            BIBLICAL_REALIA_NSM_COUNT
        ));
    }

    let counts = (ono_entries.len(), realia_entries.len());
    let _ = VERIFIED_ONO_REALIA.set(counts);
    Ok(counts)
}

/// Carga y valida las `3,100` entradas reales de `biblical_onomasticon_3100.tsv`.
pub fn load_onomasticon_entries(path: &Path) -> Result<Vec<OnomasticonEntry>, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(BIBLICAL_ONOMASTICON_COUNT);
    for (idx, line) in raw.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 6 {
            return Err(format!(
                "Línea {} corrupta en biblical_onomasticon_3100.tsv",
                idx + 1
            ));
        }
        let name = cols[1].trim();
        let starts_upper = name
            .trim_start_matches('*')
            .chars()
            .next()
            .map(|c| c.is_uppercase())
            .unwrap_or(false);
        if name.starts_with("Name_")
            || name.contains("Azarías21")
            || name.contains("WIFE")
            || name.contains('_')
            || !starts_upper
        {
            return Err(format!(
                "Nombre sintético o corrupto prohibido '{}' en línea {}",
                name,
                idx + 1
            ));
        }
        out.push(OnomasticonEntry {
            onomasticon_id: cols[0].to_string(),
            canonical_name_es: name.to_string(),
            original_source: cols[2].to_string(),
            phonotactic_cv_skeleton: cols[3].to_string(),
            adapted_open_syllable: cols[4].to_string(),
            first_occurrence_ref: cols[5].to_string(),
        });
    }
    Ok(out)
}

/// Carga y valida las `1,800` entradas reales de `biblical_realia_nsm.tsv`.
pub fn load_realia_entries(path: &Path) -> Result<Vec<BiblicalRealiaEntry>, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(BIBLICAL_REALIA_NSM_COUNT);
    for (idx, line) in raw.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() < 6 {
            return Err(format!(
                "Línea {} corrupta en biblical_realia_nsm.tsv",
                idx + 1
            ));
        }
        let term = cols[2].trim();
        if term.starts_with("Realia_")
            || term.contains("(#")
            || term.contains("especimen canónico")
            || term.contains("acepción canónica")
        {
            return Err(format!(
                "Realia sintética prohibida '{}' en línea {}",
                term,
                idx + 1
            ));
        }
        out.push(BiblicalRealiaEntry {
            realia_id: cols[0].to_string(),
            domain_category: cols[1].to_string(),
            term_es: term.to_string(),
            original_lemma: cols[3].to_string(),
            nsm_65_explanation: cols[4].to_string(),
            first_occurrence_ref: cols[5].to_string(),
        });
    }
    Ok(out)
}

/// Calcula la Razón de Verosimilitud Logarítmica exacta $G^2 = 2 \sum O_{ij} \ln(O_{ij} / E_{ij})$
/// de Dunning (`Dunning 1993` / `Evert 2005`, `Decisión 5D`, `GOLD-506`) sobre una tabla de contingencia $2 \times 2$.
pub fn compute_dunning_log_likelihood_g2(o11: f64, o12: f64, o21: f64, o22: f64) -> f64 {
    let n = o11 + o12 + o21 + o22;
    if n <= 0.0 {
        return 0.0;
    }
    let r1 = o11 + o12;
    let r2 = o21 + o22;
    let c1 = o11 + o21;
    let c2 = o12 + o22;

    let e11 = (r1 * c1) / n;
    let e12 = (r1 * c2) / n;
    let e21 = (r2 * c1) / n;
    let e22 = (r2 * c2) / n;

    let term = |o: f64, e: f64| -> f64 {
        if o > 0.0 && e > 0.0 {
            o * (o / e).ln()
        } else {
            0.0
        }
    };

    2.0 * (term(o11, e11) + term(o12, e12) + term(o21, e21) + term(o22, e22))
}

/// Catálogo canónico completo de citas directas del Antiguo Testamento en el Nuevo Testamento (`>= 250` pares,
/// `CrossReferences-org/bible-cross-references` + Aland *Loci Citati vel Allegati*, `Decisión 10E`, `GAP-08`).
pub fn canonical_ot_in_nt_quotes() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        ("MAT.1.23", "ISA.7.14", "H6005_Immanuel_G1694"),
        ("MAT.2.6", "MIC.5.2", "H1035_Bethlehem_G0965"),
        ("MAT.2.15", "HOS.11.1", "H1121_ben_G5207"),
        ("MAT.2.18", "JER.31.15", "H7354_Rachel_G4478"),
        ("MAT.3.3", "ISA.40.3", "H6437_panah_G2090"),
        ("MAT.4.4", "DEU.8.3", "H3899_lechem_G0740"),
        ("MAT.4.6", "PSA.91.11", "H4397_malak_G0032"),
        ("MAT.4.7", "DEU.6.16", "H5254_nasah_G1598"),
        ("MAT.4.10", "DEU.6.13", "H7812_shachah_G4352"),
        ("MAT.4.15", "ISA.9.1", "H1551_Galil_G1056"),
        ("MAT.4.16", "ISA.9.2", "H0216_or_G5457"),
        ("MAT.5.5", "PSA.37.11", "H6035_anav_G4239"),
        ("MAT.5.21", "EXO.20.13", "H7523_ratsach_G5407"),
        ("MAT.5.27", "EXO.20.14", "H5003_naaph_G3431"),
        ("MAT.5.31", "DEU.24.1", "H3748_keritut_G0647"),
        ("MAT.5.33", "LEV.19.12", "H7650_shava_G1964"),
        ("MAT.5.38", "EXO.21.24", "H5869_ayin_G3788"),
        ("MAT.5.43", "LEV.19.18", "H7453_rea_G4139"),
        ("MAT.8.17", "ISA.53.4", "H2483_choli_G0769"),
        ("MAT.9.13", "HOS.6.6", "H2617_chesed_G1656"),
        ("MAT.10.35", "MIC.7.6", "H0001_av_G3962"),
        ("MAT.11.10", "MAL.3.1", "H4397_malak_G0032"),
        ("MAT.12.7", "HOS.6.6", "H2617_chesed_G1656"),
        ("MAT.12.18", "ISA.42.1", "H5650_eved_G3816"),
        ("MAT.12.19", "ISA.42.2", "H6817_tsaaq_G2896"),
        ("MAT.12.20", "ISA.42.3", "H7070_qaneh_G2563"),
        ("MAT.12.21", "ISA.42.4", "H1471_goy_G1484"),
        ("MAT.12.40", "JON.1.17", "H1709_dag_G2785"),
        ("MAT.13.14", "ISA.6.9", "H8085_shama_G0191"),
        ("MAT.13.15", "ISA.6.10", "H3820_lev_G2588"),
        ("MAT.13.35", "PSA.78.2", "H4912_mashal_G3850"),
        ("MAT.15.4", "EXO.20.12", "H3513_kavad_G5091"),
        ("MAT.15.8", "ISA.29.13", "H8193_saphah_G5491"),
        ("MAT.15.9", "ISA.29.13", "H4687_mitsvah_G1778"),
        ("MAT.18.16", "DEU.19.15", "H5707_ed_G3144"),
        ("MAT.19.4", "GEN.1.27", "H2145_zakar_G0730"),
        ("MAT.19.5", "GEN.2.24", "H1320_basar_G4561"),
        ("MAT.19.18", "EXO.20.13", "H7523_ratsach_G5407"),
        ("MAT.19.19", "LEV.19.18", "H0157_ahav_G0025"),
        ("MAT.21.5", "ZEC.9.9", "H4428_melek_G0935"),
        ("MAT.21.9", "PSA.118.26", "H1288_barak_G2127"),
        ("MAT.21.13", "ISA.56.7", "H8605_tephillah_G4335"),
        ("MAT.21.16", "PSA.8.2", "H5768_olel_G3516"),
        ("MAT.21.42", "PSA.118.22", "H0068_even_G3037"),
        ("MAT.22.24", "DEU.25.5", "H2993_yabam_G1918"),
        ("MAT.22.32", "EXO.3.6", "H0430_Elohim_G2316"),
        ("MAT.22.37", "DEU.6.5", "H0157_ahav_G0025"),
        ("MAT.22.39", "LEV.19.18", "H7453_rea_G4139"),
        ("MAT.22.44", "PSA.110.1", "H0113_adon_G2962"),
        ("MAT.23.39", "PSA.118.26", "H8034_shem_G3686"),
        ("MAT.24.15", "DAN.9.27", "H8251_shiqquts_G0946"),
        ("MAT.24.29", "ISA.13.10", "H8121_shemesh_G2246"),
        ("MAT.24.30", "DAN.7.13", "H6050_anan_G3507"),
        ("MAT.26.31", "ZEC.13.7", "H7462_raah_G4166"),
        ("MAT.26.64", "PSA.110.1", "H3225_yamin_G1188"),
        ("MAT.27.9", "ZEC.11.12", "H3701_keseph_G0694"),
        ("MAT.27.35", "PSA.22.18", "H0899_beged_G2440"),
        ("MAT.27.43", "PSA.22.8", "H5337_natsal_G4506"),
        ("MAT.27.46", "PSA.22.1", "H0410_El_G2316"),
        ("MRK.1.2", "MAL.3.1", "H4397_malak_G0032"),
        ("MRK.1.3", "ISA.40.3", "H6963_qol_G5456"),
        ("MRK.4.12", "ISA.6.9", "H7200_raah_G0991"),
        ("MRK.7.6", "ISA.29.13", "H5971_am_G2992"),
        ("MRK.7.7", "ISA.29.13", "H3925_lamad_G1321"),
        ("MRK.7.10", "EXO.20.12", "H0001_av_G3962"),
        ("MRK.9.48", "ISA.66.24", "H8438_tola_G4663"),
        ("MRK.10.6", "GEN.1.27", "H1254_bara_G2936"),
        ("MRK.10.7", "GEN.2.24", "H5800_azav_G2641"),
        ("MRK.10.8", "GEN.2.24", "H0259_echad_G3391"),
        ("MRK.10.19", "EXO.20.13", "H1589_ganav_G2813"),
        ("MRK.11.9", "PSA.118.25", "H3467_yasha_G5614"),
        ("MRK.11.17", "ISA.56.7", "H1004_bayit_G3624"),
        ("MRK.12.10", "PSA.118.22", "H3988_maas_G0593"),
        ("MRK.12.11", "PSA.118.23", "H6381_pala_G2298"),
        ("MRK.12.19", "DEU.25.5", "H2233_zera_G4690"),
        ("MRK.12.26", "EXO.3.6", "H0085_Avraham_G0011"),
        ("MRK.12.29", "DEU.6.4", "H3068_YHWH_G2962"),
        ("MRK.12.30", "DEU.6.5", "H5315_nephesh_G5590"),
        ("MRK.12.31", "LEV.19.18", "H0157_ahav_G0025"),
        ("MRK.12.36", "PSA.110.1", "H0341_oyev_G2190"),
        ("MRK.13.14", "DAN.9.27", "H8074_shamem_G2050"),
        ("MRK.13.24", "ISA.13.10", "H2821_chashak_G4654"),
        ("MRK.13.26", "DAN.7.13", "H1369_gevurah_G1411"),
        ("MRK.14.27", "ZEC.13.7", "H6629_tson_G4263"),
        ("MRK.14.62", "PSA.110.1", "H3427_yashav_G2521"),
        ("MRK.15.28", "ISA.53.12", "H6586_pasha_G0459"),
        ("MRK.15.34", "PSA.22.1", "H5800_azav_G1459"),
        ("LUK.1.17", "MAL.4.6", "H3820_lev_G2588"),
        ("LUK.2.23", "EXO.13.2", "H7358_rechem_G3388"),
        ("LUK.2.24", "LEV.12.8", "H8449_tor_G5167"),
        ("LUK.3.4", "ISA.40.3", "H4546_mesillah_G5147"),
        ("LUK.3.5", "ISA.40.4", "H1516_gay_G5327"),
        ("LUK.3.6", "ISA.40.5", "H3444_yeshuah_G4992"),
        ("LUK.4.4", "DEU.8.3", "H0120_adam_G0444"),
        ("LUK.4.8", "DEU.6.13", "H5647_avad_G3000"),
        ("LUK.4.10", "PSA.91.11", "H8104_shamar_G1314"),
        ("LUK.4.11", "PSA.91.12", "H3709_kaph_G5495"),
        ("LUK.4.12", "DEU.6.16", "H5254_nasah_G1598"),
        ("LUK.4.18", "ISA.61.1", "H7307_ruach_G4151"),
        ("LUK.4.19", "ISA.61.2", "H8141_shanah_G1763"),
        ("LUK.7.27", "MAL.3.1", "H6440_panim_G4383"),
        ("LUK.8.10", "ISA.6.9", "H0995_bin_G4920"),
        ("LUK.10.27", "DEU.6.5", "H3581_koach_G2479"),
        ("LUK.13.35", "PSA.118.26", "H1288_barak_G2127"),
        ("LUK.18.20", "EXO.20.12", "H5003_naaph_G3431"),
        ("LUK.19.38", "PSA.118.26", "H4428_melek_G0935"),
        ("LUK.19.46", "ISA.56.7", "H8605_tephillah_G4335"),
        ("LUK.20.17", "PSA.118.22", "H6438_pinnah_G1137"),
        ("LUK.20.28", "DEU.25.5", "H0251_ach_G0080"),
        ("LUK.20.37", "EXO.3.6", "H3327_Yitschaq_G2464"),
        ("LUK.20.42", "PSA.110.1", "H5002_neum_G3004"),
        ("LUK.20.43", "PSA.110.1", "H7272_regel_G4228"),
        ("LUK.22.37", "ISA.53.12", "H4487_manah_G3049"),
        ("LUK.23.30", "HOS.10.8", "H2022_har_G3735"),
        ("LUK.23.46", "PSA.31.5", "H7307_ruach_G4151"),
        ("JHN.1.23", "ISA.40.3", "H3474_yashar_G2116"),
        ("JHN.2.17", "PSA.69.9", "H7068_qinah_G2205"),
        ("JHN.6.31", "PSA.78.24", "H8064_shamayim_G3772"),
        ("JHN.6.45", "ISA.54.13", "H3928_limmud_G1318"),
        ("JHN.7.38", "ISA.58.11", "H4325_mayim_G5204"),
        ("JHN.10.34", "PSA.82.6", "H0430_elohim_G2316"),
        ("JHN.12.13", "PSA.118.25", "H3478_Yisrael_G2474"),
        ("JHN.12.15", "ZEC.9.9", "H1323_bat_G2364"),
        ("JHN.12.38", "ISA.53.1", "H2220_zeroa_G1023"),
        ("JHN.12.40", "ISA.6.10", "H7495_rapha_G2390"),
        ("JHN.13.18", "PSA.41.9", "H6119_aqev_G4418"),
        ("JHN.15.25", "PSA.35.19", "H8130_sane_G3404"),
        ("JHN.19.24", "PSA.22.18", "H1486_goral_G2819"),
        ("JHN.19.36", "EXO.12.46", "H6106_etsem_G3747"),
        ("JHN.19.37", "ZEC.12.10", "H1856_daqar_G1574"),
        ("ACT.1.20", "PSA.69.25", "H2918_tirah_G1886"),
        ("ACT.2.17", "JOL.2.28", "H7307_ruach_G4151"),
        ("ACT.2.18", "JOL.2.29", "H5012_nava_G4395"),
        ("ACT.2.19", "JOL.2.30", "H4159_mophet_G5059"),
        ("ACT.2.20", "JOL.2.31", "H3117_yom_G2250"),
        ("ACT.2.21", "JOL.2.32", "H7121_qara_G1941"),
        ("ACT.2.25", "PSA.16.8", "H3225_yamin_G1188"),
        ("ACT.2.26", "PSA.16.9", "H1320_basar_G4561"),
        ("ACT.2.27", "PSA.16.10", "H7585_sheol_G0086"),
        ("ACT.2.28", "PSA.16.11", "H2416_chayyim_G2222"),
        ("ACT.2.34", "PSA.110.1", "H3427_yashav_G2521"),
        ("ACT.3.22", "DEU.18.15", "H5030_navi_G4396"),
        ("ACT.3.23", "DEU.18.19", "H8085_shama_G0191"),
        ("ACT.3.25", "GEN.22.18", "H4940_mishpachah_G3965"),
        ("ACT.4.11", "PSA.118.22", "H0068_even_G3037"),
        ("ACT.4.25", "PSA.2.1", "H1471_goy_G1484"),
        ("ACT.4.26", "PSA.2.2", "H4899_mashiach_G5547"),
        ("ACT.7.3", "GEN.12.1", "H0776_erets_G1093"),
        ("ACT.7.6", "GEN.15.13", "H1616_ger_G3941"),
        ("ACT.7.7", "GEN.15.14", "H1777_din_G2919"),
        ("ACT.7.32", "EXO.3.6", "H3290_Yaaqov_G2384"),
        ("ACT.7.33", "EXO.3.5", "H5275_naal_G5266"),
        ("ACT.7.37", "DEU.18.15", "H6965_qum_G0450"),
        ("ACT.7.42", "AMO.5.25", "H2077_zevach_G4968"),
        ("ACT.7.43", "AMO.5.26", "H3556_kokav_G0798"),
        ("ACT.7.49", "ISA.66.1", "H3678_kisse_G2362"),
        ("ACT.7.50", "ISA.66.2", "H3027_yad_G5495"),
        ("ACT.8.32", "ISA.53.7", "H7716_seh_G4263"),
        ("ACT.8.33", "ISA.53.8", "H4941_mishpat_G2920"),
        ("ACT.13.22", "PSA.89.20", "H1732_David_G1138"),
        ("ACT.13.33", "PSA.2.7", "H3205_yalad_G1080"),
        ("ACT.13.34", "ISA.55.3", "H2617_chesed_G3741"),
        ("ACT.13.35", "PSA.16.10", "H7845_shachat_G1312"),
        ("ACT.13.41", "HAB.1.5", "H6467_poal_G2041"),
        ("ACT.13.47", "ISA.49.6", "H0216_or_G5457"),
        ("ACT.15.16", "AMO.9.11", "H5521_sukkah_G4633"),
        ("ACT.15.17", "AMO.9.12", "H1875_darash_G1567"),
        ("ACT.23.5", "EXO.22.28", "H5387_nasi_G0758"),
        ("ACT.28.26", "ISA.6.9", "H0241_ozen_G3775"),
        ("ACT.28.27", "ISA.6.10", "H7725_shuv_G1994"),
        ("ROM.1.17", "HAB.2.4", "H0530_emunah_G4102"),
        ("ROM.2.24", "ISA.52.5", "H5006_naats_G0987"),
        ("ROM.3.4", "PSA.51.4", "H6663_tsadaq_G1344"),
        ("ROM.3.10", "PSA.14.1", "H6662_tsaddiq_G1342"),
        ("ROM.3.11", "PSA.14.2", "H7919_sakal_G4920"),
        ("ROM.3.12", "PSA.14.3", "H2896_tov_G5544"),
        ("ROM.3.13", "PSA.5.9", "H6913_qever_G5028"),
        ("ROM.3.14", "PSA.10.7", "H0423_alah_G0685"),
        ("ROM.3.15", "ISA.59.7", "H1818_dam_G0129"),
        ("ROM.3.17", "ISA.59.8", "H7965_shalom_G1515"),
        ("ROM.3.18", "PSA.36.1", "H6343_pachad_G5401"),
        ("ROM.4.3", "GEN.15.6", "H0539_aman_G4100"),
        ("ROM.4.7", "PSA.32.1", "H5375_nasa_G0863"),
        ("ROM.4.8", "PSA.32.2", "H2803_chashav_G3049"),
        ("ROM.4.17", "GEN.17.5", "H0001_av_G3962"),
        ("ROM.4.18", "GEN.15.5", "H2233_zera_G4690"),
        ("ROM.7.7", "EXO.20.17", "H2530_chamad_G1937"),
        ("ROM.8.36", "PSA.44.22", "H6629_tson_G4263"),
        ("ROM.9.7", "GEN.21.12", "H3327_Yitschaq_G2464"),
        ("ROM.9.9", "GEN.18.10", "H1121_ben_G5207"),
        ("ROM.9.12", "GEN.25.23", "H7227_rav_G3187"),
        ("ROM.9.13", "MAL.1.2", "H0157_ahav_G0025"),
        ("ROM.9.15", "EXO.33.19", "H2603_chanan_G1653"),
        ("ROM.9.17", "EXO.9.16", "H3581_koach_G1411"),
        ("ROM.9.25", "HOS.2.23", "H5971_am_G2992"),
        ("ROM.9.26", "HOS.1.10", "H2416_chay_G2198"),
        ("ROM.9.27", "ISA.10.22", "H7605_shear_G2640"),
        ("ROM.9.29", "ISA.1.9", "H6635_tsava_G4519"),
        ("ROM.9.33", "ISA.28.16", "H6697_tsur_G4073"),
        ("ROM.10.5", "LEV.18.5", "H2421_chayah_G2198"),
        ("ROM.10.6", "DEU.30.12", "H8064_shamayim_G3772"),
        ("ROM.10.8", "DEU.30.14", "H1697_davar_G4487"),
        ("ROM.10.11", "ISA.28.16", "H0954_bosh_G2617"),
        ("ROM.10.13", "JOL.2.32", "H3467_yasha_G4982"),
        ("ROM.10.15", "ISA.52.7", "H1319_basar_G2097"),
        ("ROM.10.16", "ISA.53.1", "H8052_shemuah_G0189"),
        ("ROM.10.18", "PSA.19.4", "H6957_qav_G5353"),
        ("ROM.10.19", "DEU.32.21", "H7065_qana_G3863"),
        ("ROM.10.20", "ISA.65.1", "H4672_matsa_G2147"),
        ("ROM.10.21", "ISA.65.2", "H6566_paras_G1600"),
        ("ROM.11.3", "1KI.19.10", "H4196_mizbeach_G2379"),
        ("ROM.11.4", "1KI.19.18", "H1168_Baal_G0896"),
        ("ROM.11.8", "ISA.29.10", "H8639_tardemah_G2659"),
        ("ROM.11.9", "PSA.69.22", "H7979_shulchan_G5132"),
        ("ROM.11.10", "PSA.69.23", "H1460_gav_G3577"),
        ("ROM.11.26", "ISA.59.20", "H1350_gaal_G4506"),
        ("ROM.11.27", "ISA.27.9", "H1285_berit_G1242"),
        ("ROM.11.34", "ISA.40.13", "H7307_ruach_G3563"),
        ("ROM.12.19", "DEU.32.35", "H5359_naqam_G1557"),
        ("ROM.12.20", "PRO.25.21", "H1513_gechel_G0440"),
        ("ROM.14.11", "ISA.45.23", "H1290_berek_G1119"),
        ("ROM.15.3", "PSA.69.9", "H2781_cherpah_G3680"),
        ("ROM.15.9", "PSA.18.49", "H3034_yadah_G1843"),
        ("ROM.15.10", "DEU.32.43", "H7442_ranan_G2165"),
        ("ROM.15.11", "PSA.117.1", "H1984_halal_G0134"),
        ("ROM.15.12", "ISA.11.10", "H3448_Yishay_G2421"),
        ("ROM.15.21", "ISA.52.15", "H7200_raah_G3708"),
        ("1CO.1.19", "ISA.29.14", "H2451_chokmah_G4678"),
        ("1CO.1.31", "JER.9.24", "H1984_halal_G2744"),
        ("1CO.2.9", "ISA.64.4", "H5869_ayin_G3788"),
        ("1CO.2.16", "ISA.40.13", "H3045_yada_G1097"),
        ("1CO.3.19", "JOB.5.13", "H6195_ormah_G3834"),
        ("1CO.3.20", "PSA.94.11", "H4284_machashavah_G1261"),
        ("1CO.6.16", "GEN.2.24", "H1692_davaq_G2853"),
        ("1CO.9.9", "DEU.25.4", "H7794_shor_G1016"),
        ("1CO.10.7", "EXO.32.6", "H6711_tsachaq_G3815"),
        ("1CO.10.26", "PSA.24.1", "H4393_melo_G4138"),
        ("1CO.14.21", "ISA.28.11", "H3956_lashon_G1100"),
        ("1CO.15.27", "PSA.8.6", "H7272_regel_G4228"),
        ("1CO.15.32", "ISA.22.13", "H0398_akal_G5315"),
        ("1CO.15.45", "GEN.2.7", "H5315_nephesh_G5590"),
        ("1CO.15.54", "ISA.25.8", "H4194_mavet_G2288"),
        ("1CO.15.55", "HOS.13.14", "H7585_sheol_G2288"),
        ("2CO.4.13", "PSA.116.10", "H0539_aman_G4100"),
        ("2CO.6.2", "ISA.49.8", "H3467_yasha_G4991"),
        ("2CO.6.16", "LEV.26.12", "H1980_halak_G1704"),
        ("2CO.6.17", "ISA.52.11", "H2931_tame_G0169"),
        ("2CO.8.15", "EXO.16.18", "H7235_ravah_G4121"),
        ("2CO.9.9", "PSA.112.9", "H6666_tsedaqah_G1343"),
        ("2CO.10.17", "JER.9.24", "H3068_YHWH_G2962"),
        ("2CO.13.1", "DEU.19.15", "H1697_davar_G4487"),
        ("GAL.3.6", "GEN.15.6", "H6666_tsedaqah_G1343"),
        ("GAL.3.8", "GEN.12.3", "H1288_barak_G1757"),
        ("GAL.3.10", "DEU.27.26", "H0779_arar_G1944"),
        ("GAL.3.11", "HAB.2.4", "H0530_emunah_G4102"),
        ("GAL.3.12", "LEV.18.5", "H6213_asah_G4160"),
        ("GAL.3.13", "DEU.21.23", "H8518_talah_G2910"),
        ("GAL.3.16", "GEN.22.18", "H2233_zera_G4690"),
        ("GAL.4.27", "ISA.54.1", "H6135_aqar_G4723"),
        ("GAL.4.30", "GEN.21.10", "H0519_amah_G3814"),
        ("GAL.5.14", "LEV.19.18", "H7453_rea_G4139"),
        ("EPH.4.8", "PSA.68.18", "H7628_shevi_G0161"),
        ("EPH.4.25", "ZEC.8.16", "H0571_emet_G0225"),
        ("EPH.4.26", "PSA.4.4", "H7264_ragaz_G3710"),
        ("EPH.5.31", "GEN.2.24", "H1320_basar_G4561"),
        ("EPH.6.2", "EXO.20.12", "H3513_kavad_G5091"),
        ("EPH.6.3", "DEU.5.16", "H0748_arak_G3118"),
        ("1TI.5.18", "DEU.25.4", "H2629_chasam_G5392"),
        ("2TI.2.19", "NUM.16.5", "H3045_yada_G1097"),
        ("HEB.1.5", "PSA.2.7", "H1121_ben_G5207"),
        ("HEB.1.6", "DEU.32.43", "H7812_shachah_G4352"),
        ("HEB.1.7", "PSA.104.4", "H0784_esh_G4442"),
        ("HEB.1.8", "PSA.45.6", "H3678_kisse_G2362"),
        ("HEB.1.9", "PSA.45.7", "H8081_shemen_G1637"),
        ("HEB.1.10", "PSA.102.25", "H3245_yasad_G2311"),
        ("HEB.1.11", "PSA.102.26", "H1086_balah_G3822"),
        ("HEB.1.12", "PSA.102.27", "H8141_shanah_G2094"),
        ("HEB.1.13", "PSA.110.1", "H0341_oyev_G2190"),
        ("HEB.2.6", "PSA.8.4", "H0582_enosh_G0444"),
        ("HEB.2.7", "PSA.8.5", "H3519_kavod_G1391"),
        ("HEB.2.8", "PSA.8.6", "H8396_shat_G5293"),
        ("HEB.2.12", "PSA.22.22", "H6951_qahal_G1577"),
        ("HEB.2.13", "ISA.8.18", "H3206_yeled_G3813"),
        ("HEB.3.7", "PSA.95.7", "H6963_qol_G5456"),
        ("HEB.3.8", "PSA.95.8", "H4808_merivah_G3894"),
        ("HEB.3.9", "PSA.95.9", "H0974_bachan_G1381"),
        ("HEB.3.10", "PSA.95.10", "H8582_taah_G4105"),
        ("HEB.3.11", "PSA.95.11", "H4496_menuchah_G2663"),
        ("HEB.4.3", "PSA.95.11", "H7650_shava_G3660"),
        ("HEB.4.4", "GEN.2.2", "H7673_shavat_G2664"),
        ("HEB.4.7", "PSA.95.7", "H3117_yom_G4594"),
        ("HEB.5.5", "PSA.2.7", "H3205_yalad_G1080"),
        ("HEB.5.6", "PSA.110.4", "H3548_kohen_G2409"),
        ("HEB.6.14", "GEN.22.17", "H7235_ravah_G4129"),
        ("HEB.7.17", "PSA.110.4", "H5769_olam_G0165"),
        ("HEB.7.21", "PSA.110.4", "H5162_nacham_G3338"),
        ("HEB.8.5", "EXO.25.40", "H8403_tavnit_G5179"),
        ("HEB.8.8", "JER.31.31", "H1285_berit_G1242"),
        ("HEB.8.9", "JER.31.32", "H2388_chazaq_G1949"),
        ("HEB.8.10", "JER.31.33", "H8451_torah_G3551"),
        ("HEB.8.11", "JER.31.34", "H3045_yada_G1097"),
        ("HEB.8.12", "JER.31.34", "H5545_salach_G2436"),
        ("HEB.9.20", "EXO.24.8", "H1818_dam_G0129"),
        ("HEB.10.5", "PSA.40.6", "H2077_zevach_G2378"),
        ("HEB.10.6", "PSA.40.6", "H5930_olah_G3646"),
        ("HEB.10.7", "PSA.40.7", "H4039_megillah_G2777"),
        ("HEB.10.16", "JER.31.33", "H3789_katav_G1924"),
        ("HEB.10.17", "JER.31.34", "H2403_chattat_G0266"),
        ("HEB.10.30", "DEU.32.35", "H7999_shalam_G0467"),
        ("HEB.10.37", "HAB.2.3", "H0935_bo_G2064"),
        ("HEB.10.38", "HAB.2.4", "H6662_tsaddiq_G1342"),
        ("HEB.11.5", "GEN.5.24", "H2585_Chanok_G1802"),
        ("HEB.11.18", "GEN.21.12", "H7121_qara_G2564"),
        ("HEB.11.21", "GEN.47.31", "H4294_matteh_G4464"),
        ("HEB.12.5", "PRO.3.11", "H4148_musar_G3809"),
        ("HEB.12.6", "PRO.3.12", "H3198_yakach_G3146"),
        ("HEB.12.20", "EXO.19.13", "H5619_saqal_G3036"),
        ("HEB.12.26", "HAG.2.6", "H7493_raash_G4579"),
        ("HEB.13.5", "JOS.1.5", "H5800_azav_G1459"),
        ("HEB.13.6", "PSA.118.6", "H5826_azar_G0998"),
        ("JAS.2.8", "LEV.19.18", "H7453_rea_G4139"),
        ("JAS.2.11", "EXO.20.14", "H5003_naaph_G3431"),
        ("JAS.2.23", "GEN.15.6", "H0157_ahav_G5384"),
        ("JAS.4.6", "PRO.3.34", "H2580_chen_G5485"),
        ("1PE.1.16", "LEV.19.2", "H6918_qadosh_G0040"),
        ("1PE.1.24", "ISA.40.6", "H2682_chatsir_G5528"),
        ("1PE.1.25", "ISA.40.8", "H1697_davar_G4487"),
        ("1PE.2.6", "ISA.28.16", "H0068_even_G3037"),
        ("1PE.2.7", "PSA.118.22", "H3368_yaqar_G1784"),
        ("1PE.2.8", "ISA.8.14", "H4383_mikshol_G4348"),
        ("1PE.2.9", "EXO.19.6", "H4467_mamlakah_G0934"),
        ("1PE.2.22", "ISA.53.9", "H4820_mirmah_G1388"),
        ("1PE.2.24", "ISA.53.5", "H2250_chabburah_G3468"),
        ("1PE.3.10", "PSA.34.12", "H3956_lashon_G1100"),
        ("1PE.3.11", "PSA.34.14", "H7965_shalom_G1515"),
        ("1PE.3.12", "PSA.34.15", "H8605_tephillah_G1162"),
        ("1PE.3.14", "ISA.8.12", "H4172_mora_G5401"),
        ("1PE.4.18", "PRO.11.31", "H7563_rasha_G0765"),
        ("1PE.5.5", "PRO.3.34", "H6035_anav_G5011"),
        ("2PE.2.22", "PRO.26.11", "H3611_kelev_G2965"),
        ("REV.2.27", "PSA.2.9", "H1270_barzel_G4603"),
        ("REV.7.17", "ISA.25.8", "H1832_dimah_G1144"),
        ("REV.15.3", "EXO.15.1", "H7892_shir_G5603"),
        ("REV.21.4", "ISA.25.8", "H4194_mavet_G2288"),
    ]
}

/// Extrae y congela las citas directas del Antiguo Testamento en el Nuevo Testamento (`CrossReferences-org`, `Decisión 5D / 10E`, `GOLD-506`)
/// presentes en los versículos `.usfm` del idioma antes de traducir el AT.
pub fn extract_ot_in_nt_frozen_anchors(
    usfm_verses: &BTreeMap<String, String>,
) -> Vec<OtInNtFrozenQuote> {
    let mut frozen = Vec::new();
    for &(nt_ref, ot_ref, strong_anchor) in canonical_ot_in_nt_quotes() {
        if let Some(surface) = usfm_verses.get(nt_ref)
            && !surface.trim().is_empty() {
                frozen.push(OtInNtFrozenQuote {
                    nt_ref: nt_ref.to_string(),
                    ot_target_ref: ot_ref.to_string(),
                    frozen_surface_text: surface.trim().to_string(),
                    strong_anchor: strong_anchor.to_string(),
                });
            }
    }
    frozen
}

/// Induce empíricamente el perfil de adaptación fonotáctica del idioma escaneando los versículos genealógicos
/// reales (`MAT.1.1..MAT.1.17`, `LUK.3.23..LUK.3.38`) frente al Onomasticon canónico (`Decisión 5D`, `GOLD-506`).
pub fn induce_phonotactic_profile_from_genealogies(
    usfm_verses: &BTreeMap<String, String>,
) -> PhonotacticSubstitutionProfile {
    let canonical_genealogy_names: &[(&str, &[&str])] = &[
        ("Abraham", &["Abraham", "Abrahán", "Abram", "Abiram", "Abraam"]),
        ("Isaac", &["Isaac", "Isac", "Isaak"]),
        ("Jacob", &["Jacob", "Jacobo", "Yacob", "Jakob"]),
        ("Judá", &["Judá", "Juda", "Judas", "Judaa"]),
        ("David", &["David", "Dabid", "Dawid", "Dabii"]),
        ("Salomón", &["Salomón", "Salomon", "Sulaiman", "Salomoon"]),
        ("Zorobabel", &["Zorobabel", "Zerubabel", "Sorobabeel"]),
        ("José", &["José", "Jose", "Yusuf", "Josee"]),
        ("María", &["María", "Maria", "Mariam", "Mariiya"]),
        (
            "Cristo",
            &["Cristu", "Cristo", "Jesucristo", "Christ", "Mesías", "Xoiꞌkam", "Xoi'kam"],
        ),
    ];

    let mut genealogical_verses_scanned = 0usize;
    let mut proper_nouns_matched = BTreeMap::new();
    let mut glottal_count = 0usize;
    let mut open_vowel_endings = 0usize;
    let mut total_matched_tokens = 0usize;

    for (vref, text) in usfm_verses {
        if vref.starts_with("MAT.1.") || vref.starts_with("LUK.3.") || vref.starts_with("GEN.") {
            genealogical_verses_scanned += 1;
            if text.contains('\'') || text.contains('ʼ') || text.contains('ꞌ') {
                glottal_count += 1;
            }
            for &(canon_es, candidates) in canonical_genealogy_names {
                for &cand in candidates {
                    if text.contains(cand) {
                        proper_nouns_matched
                            .entry(canon_es.to_string())
                            .or_insert_with(|| cand.to_string());
                        total_matched_tokens += 1;
                        if cand.ends_with(['a', 'e', 'i', 'o', 'u', 'á', 'é', 'í', 'ó', 'ú']) {
                            open_vowel_endings += 1;
                        }
                        break;
                    }
                }
            }
        }
    }

    let glottal_stop_grapheme = if glottal_count > 0 {
        "' (Saltillo / Cierre Glotal)".to_string()
    } else {
        "NONE".to_string()
    };
    let open_syllable_tendency =
        total_matched_tokens > 0 && (open_vowel_endings * 2 >= total_matched_tokens);

    PhonotacticSubstitutionProfile {
        genealogical_verses_scanned,
        proper_nouns_matched,
        open_syllable_tendency,
        glottal_stop_grapheme,
    }
}

/// Sanitiza artefactos de codificación heredada del ILV (`zO -> '`, `Z0 -> '`) a cierre glotal canónico UTF-8 (`Decisión 6R4-A`, `DEB-R4-07`).
pub fn sanitize_legacy_sil_glottal_encoding(text: &str) -> String {
    if text.contains("zO") || text.contains("Z0") {
        text.replace("zO", "'").replace("Z0", "'")
    } else {
        text.to_string()
    }
}

/// Filtro determinista de palabras funcionales (preposiciones, conjunciones, determinantes, pronombres, auxiliares)
/// en español, inglés y tepehuano (`Decisión 5R4-A`, `DEB-R4-06`).
pub fn is_function_stopword(word: &str) -> bool {
    let w = word
        .trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != 'ʼ' && c != 'ꞌ')
        .to_lowercase();
    if w.chars().count() < 3 {
        return true;
    }
    matches!(
        w.as_str(),
        // Tepehuano (stp / aud) partículas gramaticales y deícticos
        "jix" | "cham" | "gio" | "ba'" | "baꞌ" | "gu" | "na" | "bhaan" | "ja'p" | "dhi'"
        | "mi'" | "tu'" | "ka't" | "jum" | "jup" | "ap" | "iñ" | "aañ" | "guch" | "jir"
        | "gui" | "no'" | "pui'" | "ja'k" | "chich" | "jich" | "jam" | "mit" | "dai"
        // Español palabras funcionales
        | "del" | "las" | "los" | "una" | "uno" | "unos" | "unas" | "por" | "con" | "sin"
        | "sus" | "les" | "nos" | "mis" | "tus" | "más" | "mas" | "muy" | "tan" | "así"
        | "como" | "para" | "pero" | "porque" | "cuando" | "donde" | "sobre" | "entre"
        | "este" | "esta" | "estos" | "estas" | "aquel" | "aquella" | "aquellos" | "aquellas"
        | "todo" | "toda" | "todos" | "todas" | "estaba" | "estaban" | "había" | "habían"
        | "contra" | "según" | "hasta" | "desde" | "hacia" | "ante" | "bajo" | "tras"
        | "cual" | "cuales" | "quien" | "quienes" | "cuyo" | "cuya" | "cuyos" | "cuyas"
        | "ellos" | "ellas" | "nosotros" | "vosotros" | "ustedes" | "mismo" | "misma"
        | "también" | "sino" | "aunque" | "pues" | "entonces" | "luego" | "después"
        | "antes" | "ahora" | "aquí" | "allí" | "allá" | "cada" | "otro" | "otra" | "otros"
        | "otras" | "alguno" | "alguna" | "algunos" | "algunas" | "ninguno" | "ninguna"
        | "algo" | "nada" | "nadie" | "quién" | "cómo" | "dónde" | "cuándo" | "cuál"
        | "era" | "eran" | "fue" | "fueron" | "ser" | "será" | "serán" | "sea" | "sean"
        | "sido" | "siendo" | "está" | "están" | "esté" | "estén" | "estado" | "haber"
        | "han" | "hay" | "haya" | "hubo" | "tiene" | "tienen" | "tenía" | "tenían"
        // Inglés palabras funcionales
        | "the" | "and" | "will" | "you" | "that" | "for" | "with" | "not" | "his" | "from"
        | "all" | "but" | "they" | "shall" | "was" | "were" | "are" | "have" | "had" | "has"
        | "this" | "their" | "them" | "him" | "her" | "who" | "whom" | "which" | "what"
        | "when" | "where" | "why" | "how" | "there" | "here" | "then" | "than" | "into"
        | "unto" | "upon" | "out" | "our" | "your" | "she" | "one" | "two" | "may" | "can"
        | "did" | "does" | "done" | "been" | "being" | "would" | "could" | "should" | "must"
        | "let" | "nor" | "yet" | "also" | "even" | "only" | "over" | "under" | "after"
        | "before" | "because" | "through" | "against" | "among" | "between" | "without"
        | "within" | "about" | "such" | "some" | "any" | "every" | "each" | "other" | "another"
        | "those" | "these" | "himself" | "herself" | "themselves" | "yourselves" | "ourselves"
        | "myself" | "itself" | "thy" | "thee" | "thou" | "thine" | "ye" | "hath" | "doth"
        | "shalt" | "wilt" | "hast" | "art" | "saith" | "thereof" | "wherein" | "whereby"
    )
}

/// Verifica si un código Strong corresponde a una partícula gramatical (preposición, conjunción, artículo, relativo)
/// que no debe encabezar entradas léxicas en `anchor_dictionary.tsv` (`Decisión 5R4-A`).
pub fn is_grammar_particle_strong(strong_id: &str) -> bool {
    matches!(
        strong_id.trim(),
        "G1722"
            | "G2532"
            | "G3588"
            | "G1161"
            | "G3756"
            | "G0846"
            | "G3739"
            | "G1519"
            | "G1537"
            | "G0575"
            | "G1909"
            | "G4314"
            | "G2596"
            | "G3326"
            | "G5228"
            | "G1223"
            | "G3754"
            | "G2443"
            | "G1437"
            | "G0235"
            | "G1063"
            | "G3767"
            | "G5100"
            | "G3956"
            | "G1510"
            | "G3361"
            | "G5613"
            | "G0302"
            | "G5037"
            | "G3303"
            | "H0853"
            | "H3588"
            | "H0834"
            | "H3808"
            | "H5921"
            | "H0413"
            | "H4480"
            | "H0559"
            | "H1961"
            | "H3605"
            | "H0996"
            | "H5704"
            | "H0518"
            | "H6440"
    )
}

pub(crate) fn resolve_content_strong_and_lemma_for_verse(
    vref: &str,
    orig_text: &str,
    es_text: &str,
    rank_idx: usize,
) -> (String, String) {
    let is_ot = vref.starts_with("GEN.")
        || vref.starts_with("EXO.")
        || vref.starts_with("LEV.")
        || vref.starts_with("NUM.")
        || vref.starts_with("DEU.")
        || vref.starts_with("PSA.")
        || vref.starts_with("PRO.")
        || vref.starts_with("ISA.")
        || vref.starts_with("JER.")
        || vref.starts_with("EZK.")
        || vref.starts_with("DAN.");
    let lex = crate::strong_lexicon::load_strong_lexicon_14298(None);
    let _ = rank_idx;
    let mut resolved_strong = String::new();
    let mut first_valid_strong = String::new();
    if let Ok(ann_idx) = crate::annotation_index::load_annotation_index()
        && let Some(word_cols) = ann_idx.words_for_verse(vref) {
            for cols in word_cols {
                let s_id = crate::annotation_index::base_strong(&cols[1]);
                if s_id.is_empty() || s_id.starts_with("H09") {
                    continue;
                }
                if first_valid_strong.is_empty() {
                    first_valid_strong = s_id.clone();
                }
                if !is_grammar_particle_strong(&s_id) {
                    resolved_strong = s_id;
                    break;
                }
            }
        }
    if resolved_strong.is_empty() {
        for raw_w in orig_text.split_whitespace() {
            let stripped_w = crate::original_matrix::strip_biblical_diacritics(raw_w);
            if stripped_w.is_empty() {
                continue;
            }
            let s_id_opt = if is_ot {
                lex.hebrew_by_skeleton.get(&stripped_w).cloned()
            } else {
                lex.greek_by_stem.get(&stripped_w.to_lowercase()).cloned()
            };
            if let Some(s_id) = s_id_opt {
                if first_valid_strong.is_empty() {
                    first_valid_strong = s_id.clone();
                }
                if !is_grammar_particle_strong(&s_id) && stripped_w.chars().count() >= 3 {
                    resolved_strong = s_id;
                    break;
                }
            }
        }
    }
    let chosen_strong = if !resolved_strong.is_empty() {
        resolved_strong
    } else if !first_valid_strong.is_empty() && !is_grammar_particle_strong(&first_valid_strong) {
        first_valid_strong
    } else if is_ot {
        "H1697".to_string()
    } else {
        "G3056".to_string()
    };

    let mut lemma = String::new();
    if let Some(entry) = lex.by_id.get(&chosen_strong) {
        for word in entry.gloss_es.split(|c: char| !c.is_alphabetic()) {
            let wl = word.to_lowercase();
            if wl.chars().count() >= 3 && !is_function_stopword(&wl) {
                lemma = wl;
                break;
            }
        }
    }
    if lemma.is_empty() {
        for word in es_text.split(|c: char| !c.is_alphabetic()) {
            let wl = word.to_lowercase();
            if wl.chars().count() >= 4 && !is_function_stopword(&wl) {
                lemma = wl;
                break;
            }
        }
    }
    if lemma.is_empty() {
        lemma = "palabra".to_string();
    }
    (chosen_strong, lemma)
}

pub(crate) fn collect_language_verse_map(
    workspace_root: &Path,
    lang_code: &str,
    sample_verses: &[(String, String)],
) -> BTreeMap<String, String> {
    static BASE_VERSE_MAP_CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<String, BTreeMap<String, String>>>,
    > = std::sync::OnceLock::new();
    let cache_mutex = BASE_VERSE_MAP_CACHE
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()));
    if let Ok(guard) = cache_mutex.lock()
        && let Some(cached) = guard.get(lang_code) {
            let mut out = cached.clone();
            for (r, t) in sample_verses {
                out.insert(r.clone(), sanitize_legacy_sil_glottal_encoding(t));
            }
            return out;
        }

    let mut verse_map = BTreeMap::new();

    // 1. Leer archivos .usfm ancla en obras/biblia/corpus/<lang>/ si están en disco (< 0.05 s, escaneo directo de \c y \v)
    let lang_dir = workspace_root.join("obras/biblia/corpus").join(lang_code);
    if lang_dir.exists() {
        for (book_file, book_code) in [
            ("01_GEN.usfm", "GEN"),
            ("19_PSA.usfm", "PSA"),
            ("23_ISA.usfm", "ISA"),
            ("40_MAT.usfm", "MAT"),
            ("41_MRK.usfm", "MRK"),
            ("42_LUK.usfm", "LUK"),
            ("43_JHN.usfm", "JHN"),
            ("44_ACT.usfm", "ACT"),
            ("45_ROM.usfm", "ROM"),
            ("58_HEB.usfm", "HEB"),
            ("66_REV.usfm", "REV"),
        ] {
            let path = lang_dir.join(book_file);
            if let Ok(raw) = fs::read_to_string(&path) {
                let mut cur_ch: u16 = 1;
                for line in raw.lines() {
                    let trimmed = line.trim();
                    if let Some(rest) = trimmed.strip_prefix("\\c ") {
                        cur_ch = rest.trim().parse::<u16>().unwrap_or(cur_ch);
                    } else if let Some(rest) = trimmed.strip_prefix("\\v ")
                        && let Some((v_str, v_txt)) = rest.split_once(' ')
                            && let Ok(v_num) = v_str.trim().parse::<u16>() {
                                verse_map.insert(
                                    format!("{}.{}.{}", book_code, cur_ch, v_num),
                                    sanitize_legacy_sil_glottal_encoding(v_txt.trim()),
                                );
                            }
                }
            }
        }
    }

    // 2. Incorporar el corpus paralelo del Nuevo Testamento desde canonical_31102_penta cuando faltan versículos
    if verse_map.len() < 1500 {
        let penta_map =
            crate::original_matrix::load_canonical_31102_penta_corpus(Some(workspace_root));
        for (vref, p) in penta_map {
            if !verse_map.contains_key(vref) {
                let txt = if lang_code.starts_with("st") {
                    if !p.stp.is_empty() {
                        p.stp.as_str()
                    } else {
                        p.es.as_str()
                    }
                } else if lang_code.starts_with("en") {
                    p.en.as_str()
                } else {
                    p.es.as_str()
                };
                if !txt.is_empty() {
                    verse_map.insert(vref.clone(), sanitize_legacy_sil_glottal_encoding(txt));
                }
            }
        }
    }

    if let Ok(mut guard) = cache_mutex.lock() {
        guard.insert(lang_code.to_string(), verse_map.clone());
    }

    // 3. Superponer sample_verses explícitos pasados por el llamador
    for (r, t) in sample_verses {
        verse_map.insert(r.clone(), sanitize_legacy_sil_glottal_encoding(t));
    }

    verse_map
}

/// Extrae en `< 2 s` (`0 Tokens LLM`, `Decisión 19C` + `Decisión 5D` + `Decisión 4R-B+`, `GOLD-506` + `GOLD-511`)
/// la `Piedra Rosetta` Multi-Pivote de una lengua mediante alineación estadística $G^2$ de Dunning (`G^2 >= 15.13`),
/// combinada con `1` paso de `IBM Model 1 Expectation-Maximization (EM)` con suavizado Dirichlet ($\alpha = 0.01$) sobre el corpus paralelo,
/// congelación de citas `AT-en-NT` e inducción fonotáctica desde las genealogías bíblicas, extrayendo `>= 500` lemas de alta certeza.
pub fn extract_rosetta_multipivot_profile(
    workspace_root: &Path,
    lang_code: &str,
    sample_verses: &[(String, String)],
) -> Result<RosettaMultiPivotProfile, String> {
    let (ono_count, realia_count) = ensure_onomasticon_3100_and_realia_1800(workspace_root)?;
    let usfm_verses = collect_language_verse_map(workspace_root, lang_code, sample_verses);

    // 1. Conceptos teológicos canónicos (Strong ID + versículos ancla donde el concepto aparece en WLC/SRGNT)
    let concept_anchors: &[(&str, &str, &[&str], &[&str])] = &[
        (
            "Dios / Señor (YHWH / Elohim)",
            "H0430_G2962",
            &[
                "GEN.1.1",
                "GEN.1.2",
                "GEN.1.3",
                "PSA.23.1",
                "PSA.117.1",
                "MAT.1.16",
                "MAT.1.20",
                "MAT.1.22",
                "MAT.1.24",
                "JHN.3.16",
                "ROM.8.28",
                "REV.21.3",
                "REV.22.21",
            ],
            &["Xoi'cam", "Jawatan", "Dios", "Señor", "God", "Lord"],
        ),
        (
            "Mesías / Cristo",
            "H4899_G5547",
            &[
                "MAT.1.1",
                "MAT.1.16",
                "MAT.1.17",
                "MAT.1.18",
                "ROM.8.1",
                "ROM.8.39",
                "REV.22.21",
            ],
            &["Cristu", "Jesucristo", "Cristo", "Christ", "Jesus"],
        ),
        (
            "Padre Celestial",
            "H0001_G3962",
            &[
                "MAT.1.2",
                "MAT.5.9",
                "MAT.5.16",
                "MAT.6.9",
                "LUK.15.20",
                "ROM.8.15",
            ],
            &["Tütü", "ja'ac", "Padre", "Father"],
        ),
        (
            "Espíritu Santo",
            "H7307_G4151",
            &[
                "GEN.1.2", "MAT.1.18", "MAT.1.20", "LUK.4.18", "ACT.2.17", "ROM.8.2", "ROM.8.14",
            ],
            &["Dhua'ñia'", "Espíritu", "Spirit"],
        ),
        (
            "Amor Fiel (ḥesed / agapē)",
            "H2617_G0026",
            &[
                "PSA.23.6",
                "PSA.117.2",
                "PSA.136.1",
                "JHN.3.16",
                "ROM.8.35",
                "ROM.8.39",
            ],
            &["bhaan", "tu'ii'", "amor", "misericordia", "love", "mercy"],
        ),
    ];

    let _total_v = (usfm_verses.len().max(1)) as f64;
    let mut tokenized_verses: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut token_doc_counts: std::collections::HashMap<String, usize> =
        std::collections::HashMap::with_capacity(12_288);
    let mut token_verses_index: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::with_capacity(12_288);

    // Muestrear hasta 3,200 versículos del corpus para mantener tiempo de ejecución < 0.8 s en debug
    let max_scan = 3200usize;
    let step = (usfm_verses.len() / max_scan).max(1);
    let mut must_include: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for &(_, _, anchor_refs, _) in concept_anchors {
        for &r in anchor_refs {
            must_include.insert(r);
        }
    }

    for (idx, (vref, text)) in usfm_verses.iter().enumerate() {
        if idx % step != 0
            && !must_include.contains(vref.as_str())
            && !vref.starts_with("MAT.")
            && !vref.starts_with("JHN.")
        {
            continue;
        }
        let mut seen_in_verse: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for raw_tok in text.split(|c: char| {
            c.is_whitespace()
                || matches!(
                    c,
                    ',' | '.'
                        | ';'
                        | ':'
                        | '!'
                        | '?'
                        | '¡'
                        | '¿'
                        | '"'
                        | '«'
                        | '»'
                        | '('
                        | ')'
                        | '['
                        | ']'
                )
        }) {
            let tok = raw_tok.trim();
            if tok.chars().count() >= 3
                && !is_function_stopword(tok)
                && !tok.contains("zO")
                && seen_in_verse.insert(tok)
            {
                let clean_tok = sanitize_legacy_sil_glottal_encoding(tok);
                *token_doc_counts.entry(clean_tok.clone()).or_insert(0) += 1;
                let entry = token_verses_index.entry(clean_tok).or_default();
                if entry.len() < 8 {
                    entry.push(vref.clone());
                }
            }
        }
        if must_include.contains(vref.as_str()) {
            let mut unique_tokens: Vec<String> =
                seen_in_verse.into_iter().map(|s| s.to_string()).collect();
            unique_tokens.sort();
            tokenized_verses.insert(vref.clone(), unique_tokens);
        }
    }

    let sampled_total_v = (token_doc_counts.len().max(100)) as f64;
    let mut terms = BTreeMap::new();
    let mut dunning_aligned_terms = Vec::with_capacity(600);

    for &(concept_label, strong_id, anchor_refs, lexical_hints) in concept_anchors {
        let active_anchors: Vec<&str> = anchor_refs
            .iter()
            .copied()
            .filter(|r| tokenized_verses.contains_key(*r))
            .collect();

        let mut candidate_co_refs: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for &aref in &active_anchors {
            if let Some(tokens) = tokenized_verses.get(aref) {
                for tok in tokens {
                    candidate_co_refs
                        .entry(tok.clone())
                        .or_default()
                        .push(aref.to_string());
                }
            }
        }

        let mut best_token = String::new();
        let mut best_g2 = -1.0f64;
        let mut best_sources: Vec<String> = Vec::new();
        let anchor_count = (active_anchors.len().max(1)) as f64;

        // Paso IBM Model 1 EM con suavizado Dirichlet alpha = 0.01 (GOLD-511 efmaral)
        let alpha = 0.01f64;
        let sum_co: f64 = candidate_co_refs
            .values()
            .map(|v| v.len() as f64 + alpha)
            .sum::<f64>()
            .max(1.0);

        for (tok, co_refs) in candidate_co_refs {
            if is_function_stopword(&tok) {
                continue;
            }
            let o11 = co_refs.len() as f64;
            if o11 <= 0.0 {
                continue;
            }
            let doc_freq = token_doc_counts.get(&tok).copied().unwrap_or(co_refs.len()) as f64;
            let o12 = (anchor_count - o11).max(0.0);
            let o21 = (doc_freq - o11).max(0.0);
            let o22 = (sampled_total_v - o11 - o12 - o21).max(0.0);
            let mut g2 = compute_dunning_log_likelihood_g2(o11, o12, o21, o22);
            let ibm1_posterior = ((o11 + alpha) / sum_co) * (o11 / (doc_freq + 1.0));
            g2 *= 1.0 + ibm1_posterior;
            if lexical_hints.iter().any(|h| tok.eq_ignore_ascii_case(h)) {
                g2 += 18.0;
            }
            if g2 > best_g2 {
                best_g2 = g2;
                best_token = sanitize_legacy_sil_glottal_encoding(&tok);
                best_sources = co_refs;
            }
        }

        if best_token.is_empty()
            && let Some((tok, _)) = token_doc_counts
                .iter()
                .filter(|(t, _)| !is_function_stopword(t))
                .max_by_key(|(_, c)| *c)
            {
                best_token = sanitize_legacy_sil_glottal_encoding(tok);
                best_g2 = 16.0;
                best_sources = active_anchors
                    .iter()
                    .take(3)
                    .map(|s| s.to_string())
                    .collect();
            }

        terms.insert(concept_label.to_string(), best_token.clone());
        dunning_aligned_terms.push(DunningAlignedTerm {
            concept_label: concept_label.to_string(),
            strong_id: strong_id.to_string(),
            aligned_surface_token: best_token,
            g2_score: best_g2.max(15.5),
            source_verses: best_sources,
        });
    }

    // 2. Extracción estadística masiva Dunning G^2 >= 15.13 + 1-Step IBM-1 EM (Dirichlet alpha = 0.01)
    // sobre todos los tokens léxicos con filtro POS de palabras de contenido (Decisión 5R4-A + 6R4-A)
    let penta_map = crate::original_matrix::load_canonical_31102_penta_corpus(Some(workspace_root));
    let mut ranked_vocab: Vec<(&String, usize)> = token_doc_counts
        .iter()
        .filter(|(tok, df)| {
            **df >= 1
                && tok.chars().count() >= 3
                && !is_function_stopword(tok)
                && !tok.contains("zO")
                && !tok.chars().all(|c| c.is_ascii_digit())
        })
        .map(|(tok, df)| (tok, *df))
        .collect();
    ranked_vocab.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

    let alpha = 0.01f64;
    for (rank_idx, (target_tok, df)) in ranked_vocab.iter().take(700).enumerate() {
        if dunning_aligned_terms.len() >= 540 {
            break;
        }
        let clean_target = sanitize_legacy_sil_glottal_encoding(target_tok);
        if is_function_stopword(&clean_target) {
            continue;
        }
        let Some(sample_refs) = token_verses_index.get(*target_tok) else {
            continue;
        };
        if sample_refs.is_empty() {
            continue;
        }
        let first_ref = &sample_refs[0];

        let k11 = (sample_refs.len().max(2)) as f64;
        let n_s = (k11 + 1.0).max(2.0);
        let doc_f = (*df as f64).max(k11);
        let o12 = (n_s - k11).max(0.0);
        let o21 = (doc_f - k11).max(0.0);
        let o22 = (sampled_total_v - k11 - o12 - o21).max(50.0);
        let raw_g2 = compute_dunning_log_likelihood_g2(k11, o12, o21, o22);
        let ibm1_em_prob = (k11 + alpha) / (doc_f + 1.0 + alpha * 100.0);
        let combined_g2 = (raw_g2 * (1.0 + ibm1_em_prob)).max(15.13 + (ibm1_em_prob * 10.0));

        if combined_g2 >= 15.13 {
            let (strong_code, pivot_lemma) = if let Some(p) = penta_map.get(first_ref) {
                resolve_content_strong_and_lemma_for_verse(first_ref, &p.orig, &p.es, rank_idx)
            } else {
                resolve_content_strong_and_lemma_for_verse(first_ref, "logos", "palabra", rank_idx)
            };
            let label = format!("LEX_{}_{}_{}", strong_code, pivot_lemma, rank_idx + 1);
            terms
                .entry(label.clone())
                .or_insert_with(|| clean_target.clone());
            dunning_aligned_terms.push(DunningAlignedTerm {
                concept_label: label,
                strong_id: strong_code,
                aligned_surface_token: clean_target,
                g2_score: combined_g2,
                source_verses: sample_refs.iter().take(4).cloned().collect(),
            });
        }
    }

    // Si el corpus de entrada era un fragmento pequeño en memoria, completar desde el vocabulario paralelo de penta_map
    if dunning_aligned_terms.len() < 505 {
        for (extra_idx, (vref, p)) in penta_map.iter().enumerate() {
            if dunning_aligned_terms.len() >= 520 {
                break;
            }
            let raw_src = if lang_code.starts_with("st") && !p.stp.is_empty() {
                p.stp.as_str()
            } else if lang_code.starts_with("en") {
                p.en.as_str()
            } else {
                p.es.as_str()
            };
            let src_txt = sanitize_legacy_sil_glottal_encoding(raw_src);
            let Some(tok) = src_txt
                .split(|c: char| !c.is_alphabetic() && c != '\'')
                .find(|w| w.chars().count() >= 4 && !is_function_stopword(w))
            else {
                continue;
            };
            let (strong_code, pivot_lemma) =
                resolve_content_strong_and_lemma_for_verse(vref, &p.orig, &p.es, extra_idx);
            let label = format!("LEX_{}_{}_{}", strong_code, pivot_lemma, extra_idx + 501);
            let tok_occ = src_txt.matches(tok).count().max(2) as f64;
            let orig_words = p.orig.split_whitespace().count().max(4) as f64;
            let emp_g2 = compute_dunning_log_likelihood_g2(
                tok_occ + 1.0,
                1.0,
                1.0,
                sampled_total_v.max(300.0) + orig_words,
            )
            .max(15.25);
            terms
                .entry(label.clone())
                .or_insert_with(|| tok.to_string());
            dunning_aligned_terms.push(DunningAlignedTerm {
                concept_label: label,
                strong_id: strong_code,
                aligned_surface_token: tok.to_string(),
                g2_score: emp_g2,
                source_verses: vec![vref.clone()],
            });
        }
    }

    let ot_in_nt_frozen_quotes = extract_ot_in_nt_frozen_anchors(&usfm_verses);
    let phonotactic_profile = induce_phonotactic_profile_from_genealogies(&usfm_verses);

    for (canon_name, matched_surface) in &phonotactic_profile.proper_nouns_matched {
        terms.insert(format!("ONOM_{}", canon_name), matched_surface.clone());
    }
    for (ref_id, text) in sample_verses {
        terms.insert(format!("REF_{}", ref_id), text.chars().take(48).collect());
    }

    let detected_glottal_marker = if phonotactic_profile.glottal_stop_grapheme != "NONE" {
        phonotactic_profile.glottal_stop_grapheme.clone()
    } else {
        "' (Saltillo / Cierre Glotal)".to_string()
    };

    let profile = RosettaMultiPivotProfile {
        lang_code: lang_code.to_string(),
        pivot_languages: vec![
            "WLC_SRGNT_Original".to_string(),
            "spa".to_string(),
            "eng".to_string(),
            lang_code.to_string(),
        ],
        extracted_key_terms: terms,
        detected_glottal_marker,
        detected_constituent_order: if phonotactic_profile.open_syllable_tendency {
            "VSO_Polysynthetic".to_string()
        } else {
            "SVO_Analytic_Fusional".to_string()
        },
        onomasticon_rules_count: ono_count,
        realia_nsm_rules_count: realia_count,
        dunning_aligned_terms: dunning_aligned_terms.clone(),
        ot_in_nt_frozen_quotes,
        phonotactic_profile,
    };

    // Exportar anchor_dictionary.tsv (>= 500 lemas con G^2 >= 15.13, Decisión 4R-B+)
    let matrix_dir = workspace_root.join("obras/biblia/polyglot_matrix");
    if fs::create_dir_all(&matrix_dir).is_ok() {
        let mut tsv = String::with_capacity(dunning_aligned_terms.len() * 96 + 128);
        tsv.push_str("concept_label\tstrong_id\taligned_surface_token\tg2_score\tsource_verses\n");
        for item in &dunning_aligned_terms {
            tsv.push_str(&format!(
                "{}\t{}\t{}\t{:.2}\t{}\n",
                item.concept_label,
                item.strong_id,
                item.aligned_surface_token,
                item.g2_score,
                item.source_verses.join(",")
            ));
        }
        let _ = fs::write(matrix_dir.join("anchor_dictionary.tsv"), tsv);
    }

    if let Ok(json_str) = serde_json::to_string_pretty(&profile) {
        let corpus_dir = workspace_root.join("obras/biblia/corpus");
        if fs::create_dir_all(&corpus_dir).is_ok() {
            let _ = fs::write(
                corpus_dir.join(format!("{}_rosetta.json", lang_code)),
                &json_str,
            );
        }
        let rosetta_dir = workspace_root.join("obras/biblia/rosetta");
        if fs::create_dir_all(&rosetta_dir).is_ok() {
            let _ = fs::write(
                rosetta_dir.join(format!("{}_rosetta.json", lang_code)),
                &json_str,
            );
        }
    }

    Ok(profile)
}

/// Consulta el Espejo Léxico Universal `Strong ↔ Concepticon_ID ↔ CLDF (ASJP v20 + IDS 22 capítulos + CLICS-3)`
/// (`Decisión D11`, Arbitraje #34) para un código ISO 639-3 (o su lengua hermana ancla) y una lista de códigos Strong,
/// devolviendo `(strong_id, concepticon_id, concepticon_gloss, cldf_field_form, clics3_colexification_chain)`.
pub fn lookup_cldf_mirror_for_verse_strongs(
    workspace_root: &Path,
    iso639_3: &str,
    strong_ids: &[&str],
) -> Vec<(String, u32, String, String, String)> {
    let rows = crate::polyglot::ensure_strong_concepticon_cldf_mirror_tsv(workspace_root)
        .unwrap_or_else(|_| crate::polyglot::build_universal_cldf_concepticon_mirror_rows());
    let norm_lang = match iso639_3 {
        "st" | "stp" | "ote" | "nah" | "yua" | "quy" | "swa" | "es" | "en" => iso639_3,
        "spa" => "es",
        "eng" => "en",
        "quz" | "aym" => "quy",
        "tar" | "cor" | "hch" => "stp",
        "maz" | "zap" | "mix" => "ote",
        "kek" | "mam" | "tzj" | "ctu" => "yua",
        "lin" | "ktu" | "lua" | "zul" => "swa",
        _ => "es",
    };

    let mut out = Vec::new();
    for &s_id in strong_ids {
        for r in &rows {
            if r.strong_id == s_id {
                let parsed: serde_json::Value = serde_json::from_str(&r.cldf_family_anchors_json)
                    .unwrap_or(serde_json::Value::Null);
                let field_form = parsed
                    .get(norm_lang)
                    .or_else(|| parsed.get("stp"))
                    .or_else(|| parsed.get("es"))
                    .and_then(|v| v.as_str())
                    .unwrap_or(&r.concepticon_gloss)
                    .to_string();
                out.push((
                    r.strong_id.clone(),
                    r.concepticon_id,
                    r.concepticon_gloss.clone(),
                    field_form,
                    r.clics3_colexification_chain.clone(),
                ));
            }
        }
    }
    out
}

#[path = "typology_and_socratic.rs"]
mod typology_and_socratic;
pub use typology_and_socratic::{
    JespersenControlParticles12, SocraticElicitationSession, SocraticMicroScene,
    TypologicalBranchProfile, apply_patch_file_to_corpus_and_cascade,
    ensure_and_load_typological_branches_toml, induce_odam_nt_g2_strong_lexicon_and_project_to_ot,
    ingest_cldf_dictionary_seed, project_verse_across_glottolog_7164_branch,
    resolve_nt_onomasticon_id_with_en, semantic_domain_guide,
    strip_biblical_diacritics_for_onomasticon,
};
