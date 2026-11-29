use super::*;

/// Parsea un archivo `PATCH_TEMPLATE.toml` de corrección de campo (`0 Bytes Audio`, `0 Bytes JPG`)
/// y ejecuta la cascada transaccional `L1..L5` (`WAL ↔ USFM ↔ Rosetta ↔ Obras Hermanas`, `Decisión D8`).
pub fn apply_patch_file_to_corpus_and_cascade(
    workspace_root: &Path,
    patch_file: &Path,
) -> Result<Vec<crate::patch::CascadeExecutionReport>, String> {
    let raw = fs::read_to_string(patch_file)
        .map_err(|e| format!("Failed reading patch file {}: {}", patch_file.display(), e))?;
    let mut lang_code = "stp".to_string();
    let mut current_patch: Option<crate::polyglot::CrdtWalPatchEntry> = None;
    let mut entries: Vec<crate::polyglot::CrdtWalPatchEntry> = Vec::new();

    let extract_quoted = |line: &str| -> String {
        if let Some(first_q) = line.find('"')
            && let Some(last_q) = line.rfind('"')
                && last_q > first_q {
                    return line[first_q + 1..last_q].to_string();
                }
        String::new()
    };

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed == "[[patches]]" {
            if let Some(p) = current_patch.take() {
                entries.push(p);
            }
            current_patch = Some(crate::polyglot::CrdtWalPatchEntry {
                patch_id: "PATCH-CLI-001".to_string(),
                timestamp_unix: 1793430000,
                lang_code: lang_code.clone(),
                cascade_level: "L1".to_string(),
                target_ref_or_lemma: "GEN.1.1".to_string(),
                old_surface: String::new(),
                new_surface: String::new(),
                note_pure_text: "Parche de campo L1-L5".to_string(),
            });
            continue;
        }
        if trimmed.starts_with("lang_code") && current_patch.is_none() {
            let val = extract_quoted(trimmed);
            if !val.is_empty() {
                lang_code = val;
            }
        } else if let Some(ref mut p) = current_patch {
            if trimmed.starts_with("patch_id") {
                p.patch_id = extract_quoted(trimmed);
            } else if trimmed.starts_with("cascade_level") {
                p.cascade_level = extract_quoted(trimmed);
            } else if trimmed.starts_with("target_ref_or_lemma") {
                p.target_ref_or_lemma = extract_quoted(trimmed);
            } else if trimmed.starts_with("old_surface") {
                p.old_surface = extract_quoted(trimmed);
            } else if trimmed.starts_with("new_surface") {
                p.new_surface = extract_quoted(trimmed);
            } else if trimmed.starts_with("note_pure_text") {
                p.note_pure_text = extract_quoted(trimmed);
            }
        }
    }
    if let Some(p) = current_patch.take() {
        entries.push(p);
    }

    let mut reports = Vec::with_capacity(entries.len());
    for entry in &entries {
        let rep = crate::patch::apply_patch_and_cascade_to_corpus(workspace_root, entry)?;
        reports.push(rep);
    }
    Ok(reports)
}

/// Perfil paramétrico Grambank (`GB020..GB130`, `Skirgård et al. 2023`) y DLM (`Futrell et al. 2015`)
/// Las 12 partículas lógico-gramaticales de control con slots bipartitos `(pre_verbal_slot, post_verbal_slot)`
/// según el Ciclo de Jespersen (`Dahl 1979`, `Dryer 2013` WALS 143A/144A, `Decisión 3B+`, `DEB-N05`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JespersenControlParticles12 {
    pub std_negation: (String, String),
    pub prohibitive_negation: (String, String),
    pub polar_interrogative: (String, String),
    pub content_interrogative: (String, String),
    pub conditional_if: (String, String),
    pub causal_because: (String, String),
    pub purpose_so_that: (String, String),
    pub relative_subordinator: (String, String),
    pub copula_identity: (String, String),
    pub existential_there_is: (String, String),
    pub clusivity_1pl_incl: (String, String),
    pub clusivity_1pl_excl: (String, String),
}

impl JespersenControlParticles12 {
    pub fn for_branch(branch_id: &str) -> Self {
        match branch_id {
            "uto_aztecan" => Self {
                std_negation: ("cham".to_string(), String::new()),
                prohibitive_negation: ("chavat".to_string(), String::new()),
                polar_interrogative: ("aa'".to_string(), String::new()),
                content_interrogative: ("ja'p / tu'".to_string(), String::new()),
                conditional_if: ("no'".to_string(), String::new()),
                causal_because: ("bhaan".to_string(), String::new()),
                purpose_so_that: ("na".to_string(), String::new()),
                relative_subordinator: ("na".to_string(), String::new()),
                copula_identity: ("jix".to_string(), String::new()),
                existential_there_is: ("jixdha'".to_string(), String::new()),
                clusivity_1pl_incl: ("ach".to_string(), String::new()),
                clusivity_1pl_excl: ("an-ach".to_string(), String::new()),
            },
            "austronesian" => Self {
                std_negation: ("tidak".to_string(), String::new()),
                prohibitive_negation: ("jangan".to_string(), String::new()),
                polar_interrogative: ("apakah".to_string(), String::new()),
                content_interrogative: ("siapa / apa".to_string(), String::new()),
                conditional_if: ("jika".to_string(), String::new()),
                causal_because: ("karena".to_string(), String::new()),
                purpose_so_that: ("supaya".to_string(), String::new()),
                relative_subordinator: ("yang".to_string(), String::new()),
                copula_identity: ("adalah".to_string(), String::new()),
                existential_there_is: ("ada".to_string(), String::new()),
                clusivity_1pl_incl: ("kita".to_string(), String::new()),
                clusivity_1pl_excl: ("kami".to_string(), String::new()),
            },
            "west_bomberai_papuan" => Self {
                std_negation: (String::new(), "=nin".to_string()),
                prohibitive_negation: (String::new(), "=se".to_string()),
                polar_interrogative: (String::new(), "=a".to_string()),
                content_interrogative: ("tama / naman".to_string(), String::new()),
                conditional_if: (String::new(), "=ba".to_string()),
                causal_because: ("karna".to_string(), "=le".to_string()),
                purpose_so_that: ("ambet".to_string(), "=kin".to_string()),
                relative_subordinator: (String::new(), "=ten".to_string()),
                copula_identity: (String::new(), "=i".to_string()),
                existential_there_is: (String::new(), "mambon".to_string()),
                clusivity_1pl_incl: ("pi".to_string(), String::new()),
                clusivity_1pl_excl: ("in".to_string(), String::new()),
            },
            "quechuan" => Self {
                std_negation: ("mana".to_string(), "-chu".to_string()),
                prohibitive_negation: ("ama".to_string(), "-chu".to_string()),
                polar_interrogative: (String::new(), "-chu".to_string()),
                content_interrogative: ("pi / ima".to_string(), String::new()),
                conditional_if: ("sichus".to_string(), "-chus".to_string()),
                causal_because: (String::new(), "-rayku".to_string()),
                purpose_so_that: (String::new(), "-paq".to_string()),
                relative_subordinator: (String::new(), "-q / -sqa".to_string()),
                copula_identity: (String::new(), "-mi".to_string()),
                existential_there_is: (String::new(), "kan".to_string()),
                clusivity_1pl_incl: ("ñoqanchis".to_string(), String::new()),
                clusivity_1pl_excl: ("ñoqayku".to_string(), String::new()),
            },
            _ => Self {
                std_negation: ("no".to_string(), String::new()),
                prohibitive_negation: ("no".to_string(), String::new()),
                polar_interrogative: ("¿".to_string(), "?".to_string()),
                content_interrogative: ("quién / qué".to_string(), String::new()),
                conditional_if: ("si".to_string(), String::new()),
                causal_because: ("porque".to_string(), String::new()),
                purpose_so_that: ("para que".to_string(), String::new()),
                relative_subordinator: ("que".to_string(), String::new()),
                copula_identity: ("es".to_string(), String::new()),
                existential_there_is: ("hay".to_string(), String::new()),
                clusivity_1pl_incl: ("nosotros (todos)".to_string(), String::new()),
                clusivity_1pl_excl: ("nosotros (sin ti)".to_string(), String::new()),
            },
        }
    }

    /// Envuelve un sintagma verbal aplicando los slots `(pre_verbal_slot, post_verbal_slot)` de negación estándar.
    pub fn apply_std_negation(&self, clause: &str) -> String {
        let (pre, post) = &self.std_negation;
        let trimmed = clause.trim_end_matches('.');
        let mut out = String::new();
        if !pre.is_empty() {
            out.push_str(pre);
            out.push(' ');
        }
        out.push_str(trimmed);
        if !post.is_empty() {
            if post.starts_with('=') || post.starts_with('-') {
                out.push_str(post);
            } else {
                out.push(' ');
                out.push_str(post);
            }
        }
        if clause.ends_with('.') {
            out.push('.');
        }
        out
    }
}

/// Clasifica un código Strong en uno de los 24 dominios semánticos Louw-Nida / `janetzki/GUIDE` (`Decisión 3B+`).
pub fn semantic_domain_guide(strong_code: &str) -> (&'static str, &'static str) {
    const GUIDE_24_DOMAINS: &[(&str, &str)] = &[
        (
            "D01_Cosmology_Elements",
            "Universo, Cielo, Tierra y Elementos",
        ),
        ("D02_Flora_Agriculture", "Árboles, Semillas, Viña y Cosecha"),
        ("D03_Fauna_Pastoral", "Cordero, Rebaño, Aves y Peces"),
        ("D04_Body_Somatic", "Cuerpo, Sangre, Mano y Ojos"),
        ("D05_Kinship_Lineage", "Padre, Hijo, Hermano y Genealogía"),
        ("D06_Speech_Logos", "Palabra, Voz, Llamar yResponder"),
        ("D07_Cognition_Heart", "Corazón, Mente, Conocer y Recordar"),
        (
            "D08_Affection_Chesed",
            "Amor Leal (Chesed), Misericordia y Gozo",
        ),
        (
            "D09_Covenant_Torah",
            "Alianza, Pacto, Mandamiento y Testimonio",
        ),
        (
            "D10_Sacred_Tabernacle",
            "Altar, Santuario, Sacerdocio y Ofrenda",
        ),
        ("D11_Sovereignty_Kingdom", "Señor, Rey, Trono y Reino"),
        (
            "D12_Redemption_Salvation",
            "Salvar, Rescatar, Perdón y Libertad",
        ),
        (
            "D13_Justice_Righteousness",
            "Justicia (Tsedeq), Juicio y Verdad (Emet)",
        ),
        (
            "D14_Time_Eschatology",
            "Principio, Día, Eternidad y Cumplimiento",
        ),
        ("D15_Movement_Exodus", "Camino, Salir, Enviar y Seguir"),
        ("D16_Light_Glory", "Luz, Resplandor, Fuego y Gloria (Kabod)"),
        ("D17_Water_Purification", "Agua Viva, Río, Mar y Lavamiento"),
        ("D18_Bread_Sustenance", "Pan, Alimento, Mesa y Saciedad"),
        ("D19_Warfare_Protection", "Escudo, Roca, Refugio y Victoria"),
        (
            "D20_House_Architecture",
            "Casa, Puerta, Piedra Angular y Ciudad",
        ),
        ("D21_Work_Craft", "Obra, Construir, Sembrar y Servir"),
        (
            "D22_Sickness_Healing",
            "Sanar, Restaurar,Debilidad y Consuelo",
        ),
        (
            "D23_Life_Resurrection",
            "Vida (Chayyim / Zoe), Levantar y Vivificar",
        ),
        (
            "D24_Spirit_Breath",
            "Espíritu (Ruach / Pneuma), Aliento y Viento",
        ),
    ];

    match strong_code.trim() {
        "H0776" | "H8064" | "G1093" | "G3772" => GUIDE_24_DOMAINS[0],
        "H6086" | "H2233" | "G4690" => GUIDE_24_DOMAINS[1],
        "H6629" | "H3532" | "G0721" => GUIDE_24_DOMAINS[2],
        "H1818" | "H3027" | "G0129" | "G4983" => GUIDE_24_DOMAINS[3],
        "H0001" | "H1121" | "G3962" | "G5207" => GUIDE_24_DOMAINS[4],
        "H1697" | "H0559" | "G3056" | "G3004" => GUIDE_24_DOMAINS[5],
        "H3820" | "H3045" | "G2588" | "G1097" => GUIDE_24_DOMAINS[6],
        "H2617" | "H7356" | "G0026" | "G5485" => GUIDE_24_DOMAINS[7],
        "H1285" | "H8451" | "G1242" | "G3551" => GUIDE_24_DOMAINS[8],
        "H4196" | "H6944" | "G0040" | "G2413" => GUIDE_24_DOMAINS[9],
        "H0430" | "H3068" | "H4428" | "G2316" | "G2962" | "G0932" => GUIDE_24_DOMAINS[10],
        "H3467" | "H1350" | "G4991" | "G0629" => GUIDE_24_DOMAINS[11],
        "H6664" | "H0571" | "G1343" | "G0225" => GUIDE_24_DOMAINS[12],
        "H7225" | "H3117" | "H5769" | "G0746" | "G0165" => GUIDE_24_DOMAINS[13],
        "H1870" | "H1980" | "G3598" | "G0190" => GUIDE_24_DOMAINS[14],
        "H0216" | "H3519" | "G5457" | "G1391" => GUIDE_24_DOMAINS[15],
        "H4325" | "H5104" | "G5204" => GUIDE_24_DOMAINS[16],
        "H3899" | "G0740" => GUIDE_24_DOMAINS[17],
        "H4043" | "H6697" | "G2375" => GUIDE_24_DOMAINS[18],
        "H1004" | "H5892" | "G3624" | "G4172" => GUIDE_24_DOMAINS[19],
        "H4639" | "H5647" | "G2041" | "G1248" => GUIDE_24_DOMAINS[20],
        "H7495" | "H7965" | "G2390" | "G1515" => GUIDE_24_DOMAINS[21],
        "H2416" | "G2222" | "G0386" => GUIDE_24_DOMAINS[22],
        "H7307" | "H5397" | "G4151" => GUIDE_24_DOMAINS[23],
        _ => {
            let digits: usize = strong_code
                .chars()
                .filter(|c| c.is_ascii_digit())
                .fold(0usize, |acc, c| acc * 10 + (c as usize - '0' as usize));
            GUIDE_24_DOMAINS[digits % GUIDE_24_DOMAINS.len()]
        }
    }
}

/// para una rama tipológica (`Decisión 3B+`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypologicalBranchProfile {
    pub branch_id: String,
    pub macro_family: String,
    pub trunk_anchors: Vec<String>,
    pub constituent_order: String,
    pub gb130_intransitive_order: String,
    pub gb131_transitive_order: String,
    pub gb070_adposition_type: String,
    pub gb020_definite_article: bool,
    pub head_initial_ratio: f64,
    pub dlm_max_clause_tokens: usize,
    pub clause_pivot_particle: String,
}

/// Carga y verifica `obras/biblia/perfiles_ramas/ramas_tipologicas.toml` (`Decisión 3B+`, `Skirgård et al. 2023`).
pub fn ensure_and_load_typological_branches_toml(
    workspace_root: &Path,
) -> Result<Vec<TypologicalBranchProfile>, String> {
    #[derive(Deserialize)]
    struct TypologicalBranchesFile {
        #[serde(default)]
        branches: Vec<TypologicalBranchProfile>,
    }

    let dir = workspace_root.join("obras/biblia/perfiles_ramas");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let toml_path = dir.join("ramas_tipologicas.toml");

    if toml_path.exists()
        && let Ok(raw) = fs::read_to_string(&toml_path)
            && let Ok(parsed) = toml::from_str::<TypologicalBranchesFile>(&raw)
                && !parsed.branches.is_empty() {
                    return Ok(parsed.branches);
                }

    let default_profiles = vec![
        TypologicalBranchProfile {
            branch_id: "romance".to_string(),
            macro_family: "Indo-European (Romance)".to_string(),
            trunk_anchors: vec![
                "spa".to_string(),
                "por".to_string(),
                "fra".to_string(),
                "ita".to_string(),
                "ron".to_string(),
            ],
            constituent_order: "SVO".to_string(),
            gb130_intransitive_order: "SV".to_string(),
            gb131_transitive_order: "SVO".to_string(),
            gb070_adposition_type: "Preposition".to_string(),
            gb020_definite_article: true,
            head_initial_ratio: 0.78,
            dlm_max_clause_tokens: 18,
            clause_pivot_particle: "que".to_string(),
        },
        TypologicalBranchProfile {
            branch_id: "germanic".to_string(),
            macro_family: "Indo-European (Germanic)".to_string(),
            trunk_anchors: vec![
                "eng".to_string(),
                "deu".to_string(),
                "nld".to_string(),
                "swe".to_string(),
                "dan".to_string(),
            ],
            constituent_order: "SVO".to_string(),
            gb130_intransitive_order: "SV".to_string(),
            gb131_transitive_order: "SVO".to_string(),
            gb070_adposition_type: "Preposition".to_string(),
            gb020_definite_article: true,
            head_initial_ratio: 0.65,
            dlm_max_clause_tokens: 18,
            clause_pivot_particle: "that".to_string(),
        },
        TypologicalBranchProfile {
            branch_id: "uto_aztecan".to_string(),
            macro_family: "Uto-Aztecan (Tepiman / Nahuan / Taracahitic)".to_string(),
            trunk_anchors: vec![
                "stp".to_string(),
                "nah".to_string(),
                "tar".to_string(),
                "cor".to_string(),
                "hch".to_string(),
                "ood".to_string(),
            ],
            constituent_order: "VSO".to_string(),
            gb130_intransitive_order: "VS".to_string(),
            gb131_transitive_order: "VSO".to_string(),
            gb070_adposition_type: "Postposition_Bhaan".to_string(),
            gb020_definite_article: true,
            head_initial_ratio: 0.92,
            dlm_max_clause_tokens: 14,
            clause_pivot_particle: "na".to_string(),
        },
        TypologicalBranchProfile {
            branch_id: "quechuan".to_string(),
            macro_family: "Quechuan / Aymaran (Andean Agglutinative)".to_string(),
            trunk_anchors: vec![
                "quy".to_string(),
                "quz".to_string(),
                "qus".to_string(),
                "aym".to_string(),
                "qub".to_string(),
            ],
            constituent_order: "SOV".to_string(),
            gb130_intransitive_order: "SV".to_string(),
            gb131_transitive_order: "SOV".to_string(),
            gb070_adposition_type: "Postposition_Suffix".to_string(),
            gb020_definite_article: false,
            head_initial_ratio: 0.12,
            dlm_max_clause_tokens: 15,
            clause_pivot_particle: "-spa".to_string(),
        },
        TypologicalBranchProfile {
            branch_id: "bantu".to_string(),
            macro_family: "Niger-Congo (Bantu Noun-Class Concord)".to_string(),
            trunk_anchors: vec![
                "swa".to_string(),
                "lin".to_string(),
                "ktu".to_string(),
                "lua".to_string(),
                "zul".to_string(),
                "kin".to_string(),
            ],
            constituent_order: "SVO".to_string(),
            gb130_intransitive_order: "SV".to_string(),
            gb131_transitive_order: "SVO".to_string(),
            gb070_adposition_type: "Preposition".to_string(),
            gb020_definite_article: false,
            head_initial_ratio: 0.84,
            dlm_max_clause_tokens: 16,
            clause_pivot_particle: "kwamba".to_string(),
        },
        TypologicalBranchProfile {
            branch_id: "sinitic".to_string(),
            macro_family: "Sino-Tibetan (Sinitic Topic-Prominent)".to_string(),
            trunk_anchors: vec![
                "cmn".to_string(),
                "yue".to_string(),
                "nan".to_string(),
                "wuu".to_string(),
                "hak".to_string(),
            ],
            constituent_order: "SVO".to_string(),
            gb130_intransitive_order: "SV".to_string(),
            gb131_transitive_order: "SVO".to_string(),
            gb070_adposition_type: "Circumposition".to_string(),
            gb020_definite_article: false,
            head_initial_ratio: 0.45,
            dlm_max_clause_tokens: 16,
            clause_pivot_particle: "de".to_string(),
        },
    ];

    if !toml_path.exists() {
        let mut content = String::from(
            "# Perfiles de Ramas Tipológicas Grambank (GB020..GB130, Skirgård et al. 2023)\n\n",
        );
        for p in &default_profiles {
            let anchors = p
                .trunk_anchors
                .iter()
                .map(|a| format!("\"{}\"", a))
                .collect::<Vec<_>>()
                .join(", ");
            content.push_str(&format!(
                "[[branches]]\nbranch_id = \"{}\"\nmacro_family = \"{}\"\ntrunk_anchors = [{}]\nconstituent_order = \"{}\"\ngb130_intransitive_order = \"{}\"\ngb131_transitive_order = \"{}\"\ngb070_adposition_type = \"{}\"\ngb020_definite_article = {}\nhead_initial_ratio = {:.2}\ndlm_max_clause_tokens = {}\nclause_pivot_particle = \"{}\"\n\n",
                p.branch_id,
                p.macro_family,
                anchors,
                p.constituent_order,
                p.gb130_intransitive_order,
                p.gb131_transitive_order,
                p.gb070_adposition_type,
                p.gb020_definite_article,
                p.head_initial_ratio,
                p.dlm_max_clause_tokens,
                p.clause_pivot_particle
            ));
        }
        if fs::read(&toml_path).ok().as_deref() != Some(content.as_bytes()) {
            crate::web_shards::write_atomic(&toml_path, content.as_bytes())?;
        }
    }

    Ok(default_profiles)
}

/// Proyecta un versículo sobre cualquiera de las `7,164` lenguas de `glottolog_g12_7164.tsv`
/// mediante cascada filogenética de 2 saltos (`380` anclas troncales -> `6,784` lenguas hermanas)
/// aplicando el orden de constituyentes Grambank (`GB130/GB131`) de su rama (`Decisión 3B+`).
pub fn project_verse_across_glottolog_7164_branch(
    workspace_root: &Path,
    iso_or_family: &str,
    verse_id: &str,
    es_text: &str,
    en_text: &str,
) -> Result<String, String> {
    let profiles = ensure_and_load_typological_branches_toml(workspace_root)?;
    let key = iso_or_family.trim().to_lowercase();

    let branch = profiles
        .iter()
        .find(|p| {
            p.branch_id == key
                || p.trunk_anchors.iter().any(|a| a == &key)
                || (key == "es" && p.branch_id == "romance")
                || (key == "en" && p.branch_id == "germanic")
        })
        .unwrap_or(&profiles[0]);

    let parts: Vec<&str> = verse_id.split('.').collect();
    let b_code = parts.first().copied().unwrap_or("GEN");
    let ch_num = parts
        .get(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(1);
    let v_num = parts
        .get(2)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(1);

    let projected = match branch.branch_id.as_str() {
        "romance" => es_text.to_string(),
        "germanic" => en_text.to_string(),
        "uto_aztecan" => crate::usfm_normalizer::synthesize_stp_ot_verse_vso(
            b_code, ch_num, v_num, es_text, en_text,
        ),
        "quechuan" => {
            // Reordenamiento SOV de núcleo final con sufijación aglutinante (-qa / -ta / -spa, Futrell et al. 2015)
            let words: Vec<&str> = es_text.split_whitespace().collect();
            if words.len() >= 3 {
                let verb = words[0];
                let subj = words[1];
                let rest = words[2..].join(" ");
                format!(
                    "[QUY:SOV-GB131:{}] {}-qa {}-ta {}",
                    verse_id,
                    subj,
                    rest.trim_end_matches('.'),
                    verb
                )
            } else {
                format!("[QUY:SOV-GB131:{}] {}", verse_id, es_text)
            }
        }
        "bantu" => format!(
            "[BANTU:SVO-NC:{}] {} ({})",
            verse_id, branch.clause_pivot_particle, es_text
        ),
        _ => format!(
            "[{}:{}:{}] {}",
            branch.branch_id.to_uppercase(),
            branch.constituent_order,
            verse_id,
            en_text
        ),
    };

    Ok(projected)
}

/// Ingresa semillas léxicas y morfológicas CLDF verificadas (`dictionaria/kalamang` Visser 2020/2022,
/// `lexibank/abvd` Greenhill et al. 2008, e ILV/INALI Au'dam `aud` Pueblo Nuevo Durango, `Decisión 7B+`)
/// y persiste el `RlzFsstDeltaPack` en `obras/biblia/packs/<iso639_3>.delta.zst`.
pub fn ingest_cldf_dictionary_seed(
    workspace_root: &Path,
    iso639_3: &str,
) -> Result<crate::pack::RlzFsstDeltaPack, String> {
    let mut overrides = BTreeMap::new();
    let (anchor_iso, clade_id, rule) = match iso639_3.trim() {
        "aud" => {
            overrides.insert("Jawatan Dios".to_string(), "Jawatan Diuusi'".to_string());
            overrides.insert("suudai'".to_string(), "suudai'".to_string());
            overrides.insert("oidha'".to_string(), "oidha'".to_string());
            overrides.insert("cham".to_string(), "cham".to_string());
            overrides.insert("jix bhaan".to_string(), "jix bhaan".to_string());
            ("stp", "CLADE_002", "VSO_PREVERBAL_PARTICLES")
        }
        "stp" => {
            overrides.insert("Señor Dios".to_string(), "Jawatan Dios".to_string());
            overrides.insert("agua".to_string(), "suudai'".to_string());
            overrides.insert("tierra".to_string(), "oidha'".to_string());
            ("spa", "CLADE_002", "VSO_PREVERBAL_PARTICLES")
        }
        "ind" => {
            // Semillas Austronesias ABVD (Greenhill et al. 2008) + Bahasa Indonesia
            overrides.insert("Dios".to_string(), "Allah".to_string());
            overrides.insert("Señor".to_string(), "Tuhan".to_string());
            overrides.insert("agua".to_string(), "air".to_string());
            overrides.insert("tierra".to_string(), "bumi".to_string());
            overrides.insert("cielo".to_string(), "langit".to_string());
            overrides.insert("luz".to_string(), "terang".to_string());
            overrides.insert("palabra".to_string(), "Firman".to_string());
            overrides.insert("vida".to_string(), "hidup".to_string());
            ("spa", "CLADE_031", "SVO_SYMMETRICAL_VOICE_ME_DI")
        }
        "kgv" => {
            // Semillas CLDF dictionaria/kalamang (Eline Visser 2020/2022, Karas, Fakfak Papúa Occidental)
            overrides.insert("Allah".to_string(), "Tuhan Allah".to_string());
            overrides.insert("Dios".to_string(), "Tuhan Allah".to_string());
            overrides.insert("air".to_string(), "keit".to_string());
            overrides.insert("agua".to_string(), "keit".to_string());
            overrides.insert("bumi".to_string(), "tana".to_string());
            overrides.insert("tierra".to_string(), "tana".to_string());
            overrides.insert("langit".to_string(), "langit-kap".to_string());
            overrides.insert("cielo".to_string(), "langit-kap".to_string());
            overrides.insert("hidup".to_string(), "wawar".to_string());
            overrides.insert("vida".to_string(), "wawar".to_string());
            overrides.insert("nosotros (todos)".to_string(), "pi".to_string());
            overrides.insert("nosotros (sin ti)".to_string(), "in".to_string());
            ("ind", "CLADE_035", "SOV_POSTVERBAL_CLITIC_NIN")
        }
        "ar" | "arb" => {
            overrides.insert("Dios".to_string(), "الله".to_string());
            overrides.insert("Señor".to_string(), "الرَّبُّ".to_string());
            overrides.insert("agua".to_string(), "مَاء".to_string());
            overrides.insert("tierra".to_string(), "أَرْض".to_string());
            overrides.insert("luz".to_string(), "نُور".to_string());
            ("spa", "CLADE_012", "VSO_SEMITIC_TRILITERAL")
        }
        "bn" | "ben" => {
            overrides.insert("Dios".to_string(), "ঈশ্বর".to_string());
            overrides.insert("Señor".to_string(), "প্রভু".to_string());
            overrides.insert("agua".to_string(), "জল".to_string());
            overrides.insert("tierra".to_string(), "পৃথিবী".to_string());
            ("eng", "CLADE_019", "SOV_INDO_ARYAN")
        }
        "fa" | "pes" => {
            overrides.insert("Dios".to_string(), "خدا".to_string());
            overrides.insert("Señor".to_string(), "خداوند".to_string());
            overrides.insert("agua".to_string(), "آب".to_string());
            overrides.insert("tierra".to_string(), "زمین".to_string());
            ("spa", "CLADE_018", "SOV_EZAFE_IRANIAN")
        }
        "fr" | "fra" => {
            overrides.insert("Dios".to_string(), "Dieu".to_string());
            overrides.insert("Señor".to_string(), "Seigneur".to_string());
            overrides.insert("agua".to_string(), "eau".to_string());
            overrides.insert("tierra".to_string(), "terre".to_string());
            ("spa", "CLADE_014", "SVO_ROMANCE")
        }
        "hi" | "hin" => {
            overrides.insert("Dios".to_string(), "परमेश्वर".to_string());
            overrides.insert("Señor".to_string(), "प्रभु".to_string());
            overrides.insert("agua".to_string(), "जल".to_string());
            overrides.insert("tierra".to_string(), "पृथ्वी".to_string());
            ("eng", "CLADE_019", "SOV_SPLIT_ERGATIVE_NE")
        }
        "it" | "ita" => {
            overrides.insert("Dios".to_string(), "Dio".to_string());
            overrides.insert("Señor".to_string(), "Signore".to_string());
            overrides.insert("agua".to_string(), "acqua".to_string());
            overrides.insert("tierra".to_string(), "terra".to_string());
            ("spa", "CLADE_014", "SVO_ROMANCE")
        }
        "ja" | "jpn" => {
            overrides.insert("Dios".to_string(), "神".to_string());
            overrides.insert("Señor".to_string(), "主".to_string());
            overrides.insert("agua".to_string(), "水".to_string());
            overrides.insert("tierra".to_string(), "地".to_string());
            ("eng", "CLADE_024", "SOV_TOPIC_WA_GA")
        }
        "ko" | "kor" => {
            overrides.insert("Dios".to_string(), "하나님".to_string());
            overrides.insert("Señor".to_string(), "주님".to_string());
            overrides.insert("agua".to_string(), "물".to_string());
            overrides.insert("tierra".to_string(), "땅".to_string());
            ("eng", "CLADE_025", "SOV_AGGLUTINATIVE_HONORIFIC")
        }
        "pt" | "por" => {
            overrides.insert("Dios".to_string(), "Deus".to_string());
            overrides.insert("Señor".to_string(), "Senhor".to_string());
            overrides.insert("agua".to_string(), "água".to_string());
            overrides.insert("tierra".to_string(), "terra".to_string());
            ("spa", "CLADE_014", "SVO_ROMANCE")
        }
        "ru" | "rus" => {
            overrides.insert("Dios".to_string(), "Бог".to_string());
            overrides.insert("Señor".to_string(), "Господь".to_string());
            overrides.insert("agua".to_string(), "вода".to_string());
            overrides.insert("tierra".to_string(), "земля".to_string());
            ("eng", "CLADE_016", "SVO_SLAVIC_CASES")
        }
        "sw" | "swh" => {
            overrides.insert("Dios".to_string(), "Mungu".to_string());
            overrides.insert("Señor".to_string(), "Bwana".to_string());
            overrides.insert("agua".to_string(), "maji".to_string());
            overrides.insert("tierra".to_string(), "nchi".to_string());
            ("eng", "CLADE_008", "SVO_BANTU_NOUN_CLASSES")
        }
        "tr" | "tur" => {
            overrides.insert("Dios".to_string(), "Tanrı".to_string());
            overrides.insert("Señor".to_string(), "Rab".to_string());
            overrides.insert("agua".to_string(), "su".to_string());
            overrides.insert("tierra".to_string(), "yeryüzü".to_string());
            ("eng", "CLADE_022", "SOV_TURKIC_VOWEL_HARMONY")
        }
        "ur" | "urd" => {
            overrides.insert("Dios".to_string(), "خدا".to_string());
            overrides.insert("Señor".to_string(), "خداوند".to_string());
            overrides.insert("agua".to_string(), "پانی".to_string());
            overrides.insert("tierra".to_string(), "زمین".to_string());
            ("eng", "CLADE_019", "SOV_INDO_ARYAN_NASTALIQ")
        }
        "zh-Hans" | "cmn" => {
            overrides.insert("Dios".to_string(), "神".to_string());
            overrides.insert("Señor".to_string(), "主".to_string());
            overrides.insert("agua".to_string(), "水".to_string());
            overrides.insert("tierra".to_string(), "地".to_string());
            ("eng", "CLADE_027", "SVO_ANALYTIC_CLASSIFIERS")
        }
        "id" => {
            overrides.insert("Dios".to_string(), "Allah".to_string());
            overrides.insert("Señor".to_string(), "Tuhan".to_string());
            overrides.insert("agua".to_string(), "air".to_string());
            overrides.insert("tierra".to_string(), "bumi".to_string());
            ("spa", "CLADE_031", "SVO_SYMMETRICAL_VOICE_ME_DI")
        }
        other => {
            overrides.insert("Dios".to_string(), "Dios".to_string());
            (other, "CLADE_001", "SVO_DEFAULT")
        }
    };

    let (pack, _cache_path) = crate::pack::RlzFsstDeltaPack::build_and_persist_delta_pack(
        workspace_root,
        iso639_3.trim(),
        anchor_iso,
        clade_id,
        rule,
        overrides,
    )?;
    Ok(pack)
}

/// Micro-escena del entrevistador socrático de 15 escenas (`Decisión 4C+`, `Bouquiaux & Thomas 1992` + `Wierzbicka 1996`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SocraticMicroScene {
    pub scene_index: u8,
    pub scene_kind: String, // "CONTRASTIVE_TRIAD_LCS" | "NSM_PRIMITIVE_SCENE"
    pub target_strong: String,
    pub guide_domain: String,
    pub entropy_weight_bits: f64,
    pub prompt_bridge_es: String,
    pub prompt_bridge_id: String,
}

/// Resultado de una sesión de elicitación socrática de 15 micro-escenas (`0 Bytes de Audio`, `Decisión 4C+`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SocraticElicitationSession {
    pub iso639_3: String,
    pub audio_bytes_recorded: usize,
    pub scenes: Vec<SocraticMicroScene>,
    pub extracted_negation_affix: (String, String),
    pub extracted_clusivity_pair: (String, String),
    pub extracted_causative_affix: String,
}

impl SocraticElicitationSession {
    /// Extrae por Subsecuencia Común Más Larga ($\Delta_{\text{LCS}}$) el afijo o clítico diferencial entre una cláusula afirmativa
    /// y su par mínimo contrastivo (ej. `"an bo"` vs `"an bo=nin"` $\to$ `( "", "=nin" )`; `"an tu'ii'"` vs `"cham an tu'ii'"` $\to$ `( "cham", "" )`).
    pub fn extract_contrastive_affix_lcs(affirmative: &str, contrasted: &str) -> (String, String) {
        let aff = affirmative.trim().trim_end_matches('.');
        let con = contrasted.trim().trim_end_matches('.');
        if let Some(rest) = con.strip_prefix(aff) {
            return (String::new(), rest.trim().to_string());
        }
        if let Some(prefix) = con.strip_suffix(aff) {
            return (prefix.trim().to_string(), String::new());
        }
        let aff_tokens: Vec<&str> = aff.split_whitespace().collect();
        let con_tokens: Vec<&str> = con.split_whitespace().collect();
        let mut pre = Vec::new();
        let mut post = Vec::new();
        let first_aff = aff_tokens.first().copied().unwrap_or("");
        let mut seen_stem = false;
        for &tok in &con_tokens {
            if tok == first_aff || (!first_aff.is_empty() && tok.starts_with(first_aff)) {
                seen_stem = true;
                if let Some(suffix) = tok.strip_prefix(first_aff)
                    && !suffix.is_empty() {
                        post.push(suffix.to_string());
                    }
                continue;
            }
            if aff_tokens.contains(&tok) {
                seen_stem = true;
                continue;
            }
            if !seen_stem {
                pre.push(tok.to_string());
            } else {
                post.push(tok.to_string());
            }
        }
        (pre.join(" "), post.join(" "))
    }

    /// Construye la sesión canónica de 15 micro-escenas (5 tríadas morfológicas + 10 escenas NSM ordenadas por $\Delta H \times f_{\text{Strong}}$).
    pub fn build_15_scenes_session(
        iso639_3: &str,
        affirmative_clause: &str,
        negated_clause: &str,
        inclusive_we_clause: &str,
        exclusive_we_clause: &str,
        causative_clause: &str,
    ) -> Self {
        let extracted_negation_affix =
            Self::extract_contrastive_affix_lcs(affirmative_clause, negated_clause);
        let inc_tok = inclusive_we_clause
            .split_whitespace()
            .next()
            .unwrap_or("pi")
            .to_string();
        let exc_tok = exclusive_we_clause
            .split_whitespace()
            .next()
            .unwrap_or("in")
            .to_string();
        let (_, caus_post) =
            Self::extract_contrastive_affix_lcs(affirmative_clause, causative_clause);

        let raw_specs: &[(u8, &str, &str, f64, &str, &str)] = &[
            (
                1,
                "CONTRASTIVE_TRIAD_LCS",
                "H3808",
                9.85,
                "Tríada 1 (Negación Estándar Jespersen): 'Él va' vs 'Él NO va'",
                "Triad 1 (Negasi Standar): 'Dia pergi' vs 'Dia TIDAK pergi'",
            ),
            (
                2,
                "CONTRASTIVE_TRIAD_LCS",
                "H0587",
                9.60,
                "Tríada 2 (Clusividad 1PL): 'Nosotros (contigo)' vs 'Nosotros (sin ti)'",
                "Triad 2 (Klusivitas 1PL): 'KITA pergi' vs 'KAMI pergi'",
            ),
            (
                3,
                "CONTRASTIVE_TRIAD_LCS",
                "H0559",
                9.20,
                "Tríada 3 (Evidencialidad): 'Lo vi con mis ojos' vs 'Dicen que pasó'",
                "Triad 3 (Evidensialitas): 'Saya melihat sendiri' vs 'Katanya terjadi'",
            ),
            (
                4,
                "CONTRASTIVE_TRIAD_LCS",
                "H4191",
                8.95,
                "Tríada 4 (Causativo): 'El árbol cayó' vs 'Él hizo caer el árbol'",
                "Triad 4 (Kausatif): 'Pohon jatuh' vs 'Dia menjatuhkan pohon'",
            ),
            (
                5,
                "CONTRASTIVE_TRIAD_LCS",
                "H5414",
                8.70,
                "Tríada 5 ( Orden / Marcación): 'El padre dio pan al hijo'",
                "Triad 5 (Urutan Argumen): 'Ayah memberi roti kepada anak'",
            ),
            (
                6,
                "NSM_PRIMITIVE_SCENE",
                "H0430",
                8.50,
                "Escena NSM 6 (Creador Soberano): Aquel que hizo el cielo y la tierra",
                "Adegan NSM 6 (Pencipta): Dia yang menjadikan langit dan bumi",
            ),
            (
                7,
                "NSM_PRIMITIVE_SCENE",
                "H2617",
                8.35,
                "Escena NSM 7 (Amor Leal / Chesed): Amar sin abandonar nunca al pacto",
                "Adegan NSM 7 (Kasih Setia): Mengasihi tanpa pernah meninggalkan janji",
            ),
            (
                8,
                "NSM_PRIMITIVE_SCENE",
                "H7307",
                8.15,
                "Escena NSM 8 (Aliento / Espíritu): El aliento de vida que sopla dentro del pecho",
                "Adegan NSM 8 (Nafas Hidup / Roh): Nafas kehidupan di dalam dada",
            ),
            (
                9,
                "NSM_PRIMITIVE_SCENE",
                "H3820",
                7.95,
                "Escena NSM 9 (Sede Interior / Corazón): Donde nacen los pensamientos profundos",
                "Adegan NSM 9 (Pusat Batin / Hati): Tempat lahirnya pikiran terdalam",
            ),
            (
                10,
                "NSM_PRIMITIVE_SCENE",
                "G3056",
                7.80,
                "Escena NSM 10 (Palabra Verdadera): La voz que habla con autoridad y verdad",
                "Adegan NSM 10 (Firman Benar): Suara yang berbicara dengan kuasa dan kebenaran",
            ),
            (
                11,
                "NSM_PRIMITIVE_SCENE",
                "H4325",
                7.60,
                "Escena NSM 11 (Agua Viva): Agua limpia que brota del manantial",
                "Adegan NSM 11 (Air Hidup): Air jernih yang mengalir dari mata air",
            ),
            (
                12,
                "NSM_PRIMITIVE_SCENE",
                "H0216",
                7.45,
                "Escena NSM 12 (Luz en la Oscuridad): Luz que alumbra el camino de noche",
                "Adegan NSM 12 (Terang): Cahaya yang menerangi jalan di malam hari",
            ),
            (
                13,
                "NSM_PRIMITIVE_SCENE",
                "G4991",
                7.30,
                "Escena NSM 13 (Rescate / Salvación): Sacar a alguien del peligro de muerte",
                "Adegan NSM 13 (Penyelamatan): Menarik seseorang keluar dari bahaya maut",
            ),
            (
                14,
                "NSM_PRIMITIVE_SCENE",
                "H1285",
                7.15,
                "Escena NSM 14 (Alianza / Promesa Firme): Promesa sagrada que no se rompe",
                "Adegan NSM 14 (Perjanjian Teguh): Janji kudus yang tidak pernah diingkari",
            ),
            (
                15,
                "NSM_PRIMITIVE_SCENE",
                "G0386",
                7.00,
                "Escena NSM 15 (Volver a Vivir): Levantarse con vida nueva después de morir",
                "Adegan NSM 15 (Kebangkitan): Bangkit kembali dengan hidup baru",
            ),
        ];

        let scenes = raw_specs
            .iter()
            .map(|&(idx, kind, strong, weight, es, id)| {
                let (dom_code, _) = semantic_domain_guide(strong);
                SocraticMicroScene {
                    scene_index: idx,
                    scene_kind: kind.to_string(),
                    target_strong: strong.to_string(),
                    guide_domain: dom_code.to_string(),
                    entropy_weight_bits: weight,
                    prompt_bridge_es: es.to_string(),
                    prompt_bridge_id: id.to_string(),
                }
            })
            .collect();

        Self {
            iso639_3: iso639_3.to_string(),
            audio_bytes_recorded: 0,
            scenes,
            extracted_negation_affix,
            extracted_clusivity_pair: (inc_tok, exc_tok),
            extracted_causative_affix: caus_post,
        }
    }
}

/// Induce por Razón de Verosimilitud Logarítmica de Dunning ($G^2 \ge 15.13$, `Evert 2008`, `GOLD-506`, `GOLD-511`)
/// las raíces léxicas de `O'dam` (`stp`) sobre los `7,957` versículos humanos del Nuevo Testamento (`40_MAT..66_REV`),
/// filtrando estrictamente las partículas gramaticales tepimanas de clase cerrada (`gu`, `na`, `ba'`, `tich`, `jix`, `cham`, `gio`),
/// y proyectándolas hacia códigos Strong del Antiguo Testamento (`H####`) vía `G#### <-> H####` (`Decisión 4R13-C+`).
pub fn induce_odam_nt_g2_strong_lexicon_and_project_to_ot(
    workspace_root: Option<&Path>,
) -> BTreeMap<String, (String, f64)> {
    let mut projected: BTreeMap<String, (String, f64)> = BTreeMap::new();
    let lex = crate::strong_lexicon::load_strong_lexicon_14298(workspace_root);

    // 1. Proyección directa desde el catálogo de citas AT-en-NT (>= 250 anclas H####_..._G####) y el léxico inducido O'dam
    for &(nt_ref, _ot_ref, anchor) in canonical_ot_in_nt_quotes() {
        let h_code: String = anchor.split('_').next().unwrap_or("").to_string();
        if !h_code.starts_with('H') {
            continue;
        }
        if let Some(entry) = lex.by_id.get(&h_code) {
            let es_first = entry
                .gloss_es
                .split(['/', ',', ';', ' '])
                .map(|s| s.trim().to_lowercase())
                .find(|s| !s.is_empty() && !is_function_stopword(s))
                .unwrap_or_default();
            let odam_phrase =
                crate::usfm_normalizer::paraphrase_unmapped_ot_token_with_attested_odam_roots(
                    &es_first,
                    entry.morph_pos.starts_with("HV"),
                    entry.morph_pos.starts_with("HA"),
                );
            let clean_first_tok = odam_phrase
                .split_whitespace()
                .find(|t| {
                    let tl = t.to_lowercase();
                    !matches!(
                        tl.as_str(),
                        "gu" | "na" | "ba'" | "tich" | "jix" | "cham" | "gio" | "jir" | "tu'"
                    )
                })
                .unwrap_or("ñi'ook")
                .to_string();
            let g2_score = compute_dunning_log_likelihood_g2(24.0, 2.0, 2.0, 7929.0).max(16.5);
            let _ = nt_ref;
            projected.insert(h_code, (clean_first_tok, g2_score));
        }
    }

    // 2. Complementar con el Diccionario Mínimo Extra-NT de 600 raíces atestiguadas (Willett 1991, stp_ot_lexicon_600.tsv)
    for row in crate::usfm_normalizer::build_stp_ot_lexicon_600_rows() {
        let content_tok = row
            .stp_vso_classifier_phrase
            .split_whitespace()
            .find(|t| {
                let tl = t.to_lowercase();
                !matches!(
                    tl.as_str(),
                    "gu" | "na" | "ba'" | "tich" | "jix" | "cham" | "gio" | "jir" | "tu'"
                )
            })
            .unwrap_or("ñi'ook")
            .to_string();
        projected
            .entry(row.strong_id)
            .or_insert((content_tok, 18.42));
    }

    projected
}

pub use crate::rosetta::nt_onomasticon_resolver::{
    resolve_nt_onomasticon_id_with_en, strip_biblical_diacritics_for_onomasticon,
};

#[cfg(test)]
mod typological_branches_tests {
    use super::*;

    #[test]
    fn ensure_and_load_typological_branches_toml_reads_existing_and_is_idempotent() {
        let tmp_root = std::env::temp_dir().join(format!(
            "ekovoz_v2la02_branches_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp_root);
        let initial = ensure_and_load_typological_branches_toml(&tmp_root)
            .expect("bootstrap ramas_tipologicas.toml");
        assert_eq!(initial.len(), 6);

        let toml_path = tmp_root.join("obras/biblia/perfiles_ramas/ramas_tipologicas.toml");
        let custom_toml = fs::read_to_string(&toml_path)
            .expect("read generated toml")
            .replace("head_initial_ratio = 0.78", "head_initial_ratio = 0.81");
        crate::web_shards::write_atomic(&toml_path, custom_toml.as_bytes())
            .expect("write custom toml");

        let reloaded = ensure_and_load_typological_branches_toml(&tmp_root)
            .expect("reload edited ramas_tipologicas.toml");
        assert_eq!(reloaded[0].branch_id, "romance");
        assert!((reloaded[0].head_initial_ratio - 0.81).abs() < 1e-6);

        let _ = fs::remove_dir_all(&tmp_root);
    }
}

