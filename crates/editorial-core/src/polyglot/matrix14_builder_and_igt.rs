use crate::polyglot::{
    BasicWordOrder, MatrixRow14, TypologySynthGrammarProfile, canonical_66_books_pericopes,
    canonical_66_books_specs, ensure_canonical_indices_part1, ensure_canonical_indices_part2,
    ensure_vertical_slice_seed_110, load_polyglot_static_tables_v2, write_bytes_idempotent_atomic,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

// ============================================================================
// Parte 5 (`MS-34`): `fetch_or_verify_canonical_sources` y `build_all_66_books_matrix_files`
// Emisión de los 66 archivos `tsv/01_Gen.tsv..66_Rev.tsv` y `md/01_Gen.md..66_Rev.md`
// ============================================================================

/// Reporte de verificación de las fuentes canónicas en `obras/biblia/polyglot_matrix/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanonicalSourcesReport {
    pub verified_files: Vec<(String, String)>,
    pub total_living_languages: usize,
    pub onomasticon_entries: usize,
    pub realia_entries: usize,
    pub vertical_slice_verses: usize,
}

/// Artefacto generado para uno de los 66 libros canónicos en `tsv/` y `md/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookMatrixArtifact {
    pub book_number: u8,
    pub usfm_code: String,
    pub file_stem: String,
    pub tsv_rel_path: String,
    pub md_rel_path: String,
    pub rows_count: usize,
    pub tsv_sha256: String,
}

/// Devuelve el nombre base canónico (`01_Gen` .. `66_Rev`) según `biblias.md §11 Fase 1`.
pub fn canonical_book_file_stem(book_number: u8, usfm_code: &str) -> String {
    let mut chars = usfm_code.chars();
    let slug = match chars.next() {
        Some(first) if first.is_ascii_digit() => {
            let second = chars.next().map(|c| c.to_ascii_uppercase()).unwrap_or('X');
            let rest: String = chars.map(|c| c.to_ascii_lowercase()).collect();
            format!("{}{}{}", first, second, rest)
        }
        Some(first) => {
            let rest: String = chars.map(|c| c.to_ascii_lowercase()).collect();
            format!("{}{}", first.to_ascii_uppercase(), rest)
        }
        None => "Unk".to_string(),
    };
    format!("{:02}_{}", book_number, slug)
}

pub type AnchorClauseTuple10 = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

/// Tabla de incipits y anclas léxicas originales (`WLC/TAHOT` para AT 1..39 y `SRGNT/TAGNT` para NT 40..66)
/// para asegurar que los 66 libros tengan filas reales de 14 columnas con texto hebreo/griego auténtico.
pub fn canonical_66_books_anchor_clauses() -> &'static [AnchorClauseTuple10] {
    load_polyglot_static_tables_v2().anchor_clauses_66
}

/// Verifica y garantiza que todas las tablas e índices fuente canónicos estén presentes en `obras/biblia/polyglot_matrix/`
/// con sus respectivos hashes `SHA-256` (`ekovoz-cli fetch-sources`, `biblias.md §11 Fase 1`).
pub fn fetch_or_verify_canonical_sources(
    workspace_root: &Path,
) -> Result<CanonicalSourcesReport, String> {
    use crate::language::MasterLanguageCatalog;
    use crate::rosetta::ensure_onomasticon_3100_and_realia_1800;

    let catalog = MasterLanguageCatalog::ensure_and_load(workspace_root)?;
    let _ = ensure_canonical_indices_part1(workspace_root)?;
    let _ = ensure_canonical_indices_part2(workspace_root)?;
    let (seed_rows, _) = ensure_vertical_slice_seed_110(workspace_root)?;
    let (onomasticon_entries, realia_entries) =
        ensure_onomasticon_3100_and_realia_1800(workspace_root)?;

    let dir = workspace_root.join("obras/biblia/polyglot_matrix");
    let required_files = [
        "iso639_3_living_7164.tsv",
        "languages_g12_master.tsv",
        "biblical_onomasticon_3100.tsv",
        "biblical_realia_nsm.tsv",
        "canon_manifest.json",
        "versification_map.json",
        "pericopes_map.json",
        "cultural_glosses.tsv",
        "formulaic_index.json",
        "elicitation_25_seed.json",
        "strong_nsm_lexicon.tsv",
        "archaic_to_intergenerational_core.tsv",
        "seed_110_matrix_14col.tsv",
    ];

    let mut verified_files = Vec::with_capacity(required_files.len());
    for file_name in required_files {
        let p = dir.join(file_name);
        let bytes = fs::read(&p)
            .map_err(|e| format!("Missing canonical source file {}: {}", p.display(), e))?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let sha_hex = format!("{:x}", hasher.finalize());
        verified_files.push((file_name.to_string(), sha_hex));
    }

    Ok(CanonicalSourcesReport {
        verified_files,
        total_living_languages: catalog.total_living_languages(),
        onomasticon_entries,
        realia_entries,
        vertical_slice_verses: seed_rows.len(),
    })
}

/// Construye los `66` archivos `.tsv` de 14 columnas (`obras/biblia/polyglot_matrix/tsv/01_Gen.tsv..66_Rev.tsv`)
/// con las **`31,102` filas canónicas reales (`23,145` AT + `7,957` NT)** hidratadas desde `polyglot_31102.pack.zst`
/// (`Decisión 1D`, `GOLD-506`), y los `66` espejos interlineales Markdown (`obras/biblia/polyglot_matrix/md/01_Gen.md..66_Rev.md`)
/// (`ekovoz-cli build-matrix`, `biblias.md §11 Fase 1`).
pub fn build_all_66_books_matrix_files(
    workspace_root: &Path,
) -> Result<Vec<BookMatrixArtifact>, String> {
    let _ = fetch_or_verify_canonical_sources(workspace_root)?;
    let seed_pack =
        crate::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(workspace_root)?;

    let matrix_dir = workspace_root.join("obras/biblia/polyglot_matrix");
    let tsv_dir = matrix_dir.join("tsv");
    let md_dir = matrix_dir.join("md");
    fs::create_dir_all(&tsv_dir).map_err(|e| format!("Failed creating tsv dir: {}", e))?;
    fs::create_dir_all(&md_dir).map_err(|e| format!("Failed creating md dir: {}", e))?;

    let legacy_stamp1 = tsv_dir.join(".r11_1nf_artifacts.json");
    let legacy_stamp2 = matrix_dir.join(".r11_1nf_artifacts.json");
    if legacy_stamp1.exists() {
        let _ = fs::remove_file(&legacy_stamp1);
    }
    if legacy_stamp2.exists() {
        let _ = fs::remove_file(&legacy_stamp2);
    }
    let legacy_stamp3 = tsv_dir.join(".r15_matrix_1nf_witness.json");
    if legacy_stamp3.exists() {
        let _ = fs::remove_file(&legacy_stamp3);
    }
    let legacy_stamp4 = tsv_dir.join(".r18_matrix_1nf_witness.json");
    if legacy_stamp4.exists() {
        let _ = fs::remove_file(&legacy_stamp4);
    }
    let legacy_stamp5 = tsv_dir.join(".r19_matrix_1nf_witness.json");
    if legacy_stamp5.exists() {
        let _ = fs::remove_file(&legacy_stamp5);
    }

    let legacy_stamp6 = tsv_dir.join(".v2r_tier0_parity_witness.json");
    if legacy_stamp6.exists() {
        let _ = fs::remove_file(&legacy_stamp6);
    }
    let legacy_stamp7 = tsv_dir.join(".v2f_tier0_parity_witness.json");
    if legacy_stamp7.exists() {
        let _ = fs::remove_file(&legacy_stamp7);
    }
    let stamp_path = tsv_dir.join(".v2k_tier0_parity_witness.json");
    if stamp_path.exists()
        && tsv_dir.join("01_Gen.tsv").exists()
        && tsv_dir.join("19_Psa.tsv").exists()
        && tsv_dir.join("40_Mat.tsv").exists()
        && tsv_dir.join("66_Rev.tsv").exists()
        && md_dir.join("01_Gen.md").exists()
        && md_dir.join("66_Rev.md").exists()
        && matrix_dir.join("original_matrix_66.tsv.zst").exists()
        && let Ok(stamp_json) = fs::read_to_string(&stamp_path)
            && let Ok(cached) = serde_json::from_str::<Vec<BookMatrixArtifact>>(&stamp_json)
                && cached.len() == 66
                    && let (Ok(gen_txt), Ok(psa_txt), Ok(mat_txt)) = (
                        fs::read_to_string(tsv_dir.join("01_Gen.tsv")),
                        fs::read_to_string(tsv_dir.join("19_Psa.tsv")),
                        fs::read_to_string(tsv_dir.join("40_Mat.tsv")),
                    ) {
                        let has_1nf = gen_txt
                            .lines()
                            .nth(1)
                            .map(|r| {
                                let cols: Vec<&str> = r.split('\t').collect();
                                cols.len() == 15
                                    && cols[1] == "1"
                                    && !cols[3].contains('|')
                                    && !cols[14].trim().is_empty()
                            })
                            .unwrap_or(false);
                        let zero_collisions_in_gen = !gen_txt.contains("\tH0871\t")
                            && !gen_txt.contains("\tH3807\t")
                            && !gen_txt.contains("\tH2050\t")
                            && !gen_txt.contains("+H2050\t")
                            && !gen_txt.contains("\tH3062\t");
                        let has_mat1_1_biblos = mat_txt.lines().nth(1).is_some_and(|l| {
                            l.starts_with("MAT.1.1\t1\tΒίβλος\t") && l.contains("\tG0976\t")
                        });
                        let has_psa23_precision = psa_txt
                            .lines()
                            .any(|l| l.starts_with("PSA.23.1\t1\t") && l.contains("\tH4210\t"));
                        if has_1nf
                            && zero_collisions_in_gen
                            && has_mat1_1_biblos
                            && has_psa23_precision
                        {
                            return Ok(cached);
                        }
                    }

    let books = canonical_66_books_specs();
    let pericopes = canonical_66_books_pericopes();

    let mut rows_map: std::collections::HashMap<u8, Vec<MatrixRow14>> =
        std::collections::HashMap::with_capacity(66);
    for (b_num, _b_code, b_rows) in seed_pack.rows_by_book {
        rows_map.insert(b_num, b_rows);
    }

    let mut artifacts = Vec::with_capacity(66);
    let mut full_66_tsv = String::with_capacity(31_102 * 260);
    full_66_tsv.push_str("col01_verse_id\tcol02_word_idx\tcol03_surface_original\tcol04_lemma\tcol05_strong_extended\tcol06_morph_code\tcol07_semantic_domain\tcol08_gloss_en\tcol09_gloss_es\tcol10_syntactic_clause_id\tcol11_discourse_speech_act\tcol12_pragmatic_focus_empathy\tcol13_nsm_65_primitives\tcol14_cultural_realia_flag\tcol15_translit\n");
    for book in &books {
        let stem = canonical_book_file_stem(book.book_number, &book.usfm_code);
        let book_rows = rows_map.remove(&book.book_number).ok_or_else(|| {
            format!(
                "Missing canonical rows in 31102 seed pack for book {} ({})",
                book.book_number, book.usfm_code
            )
        })?;

        if book_rows.len() != book.verses {
            return Err(format!(
                "Book {} ({}) verse count mismatch: expected {}, got {}",
                book.book_number,
                book.usfm_code,
                book.verses,
                book_rows.len()
            ));
        }

        // 1. Escribir obras/biblia/polyglot_matrix/tsv/<NN_Book>.tsv en Primera Forma Normal (1NF) 1:1 con `matrix_tier0.ekpack` (`SLICE-V2R-20`)
        let mut tsv = String::with_capacity(book_rows.len() * 1400 + 256);
        tsv.push_str("col01_verse_id\tcol02_word_idx\tcol03_surface_original\tcol04_lemma\tcol05_strong_extended\tcol06_morph_code\tcol07_semantic_domain\tcol08_gloss_en\tcol09_gloss_es\tcol10_syntactic_clause_id\tcol11_discourse_speech_act\tcol12_pragmatic_focus_empathy\tcol13_nsm_65_primitives\tcol14_cultural_realia_flag\tcol15_translit\n");
        let mut by_chapter: std::collections::BTreeMap<u16, Vec<MatrixRow14>> =
            std::collections::BTreeMap::new();
        for r in &book_rows {
            full_66_tsv.push_str(&r.as_15_array().join("\t"));
            full_66_tsv.push('\n');
            let ch_num: u16 = r
                .col01_verse_id
                .split('.')
                .nth(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(1);
            by_chapter.entry(ch_num).or_default().extend(
                crate::original_matrix::decompose_verse_into_multiword_rows(r),
            );
        }
        for (ch_num, raw_ch_rows) in by_chapter {
            let clean_rows = crate::web_shards::sanitize_and_enrich_matrix_chapter_rows(
                &book.usfm_code,
                ch_num,
                raw_ch_rows,
            );
            for w in &clean_rows {
                tsv.push_str(&w.as_15_array().join("\t"));
                tsv.push('\n');
            }
        }
        let tsv_rel = format!("obras/biblia/polyglot_matrix/tsv/{}.tsv", stem);
        let tsv_path = tsv_dir.join(format!("{}.tsv", stem));
        write_bytes_idempotent_atomic(&tsv_path, tsv.as_bytes())?;

        let mut hasher = Sha256::new();
        hasher.update(tsv.as_bytes());
        let tsv_sha256 = format!("{:x}", hasher.finalize());

        // 2. Escribir espejo interlineal Markdown obras/biblia/polyglot_matrix/md/<NN_Book>.md con el 100% de los versículos y celdas libres de pipes '|'
        let mut md = String::with_capacity(book_rows.len() * 180 + 4096);
        md.push_str(&format!(
            "# {:02}. {} ({}) — Matriz Original Interlineal de 15 Columnas\n\n",
            book.book_number, book.title_es, book.usfm_code
        ));
        md.push_str(&format!(
            "- **Testamento:** `{}` | **Capítulos:** `{}` | **Versículos Canónicos Poblando el TSV y MD:** `{}` / `{}` (`100%`) | **Bloques:** `{}`\n",
            book.testament,
            book.chapters,
            book_rows.len(),
            book.verses,
            book.canonical_blocks.join(", ")
        ));
        md.push_str(&format!(
            "- **Huella SHA-256 (`{}.tsv`):** `{}`\n\n",
            stem, tsv_sha256
        ));

        md.push_str("## Delimitación Estructural de Perícopas (`Petuhah [פ] / Setumah [ס]` · `Decisión 2C` + `Decisión 5R2`)\n\n");
        for p in pericopes.iter().filter(|p| p.book_usfm == book.usfm_code) {
            md.push_str(&format!(
                "- **`{}` (`{}:{}-{}`):** `{}` · Sendero: `{}`\n",
                p.ref_id,
                p.chapter,
                p.verse_start,
                p.verse_end,
                p.title_es,
                p.life_trail_id.as_deref().unwrap_or("NONE")
            ));
        }
        md.push_str("\n## Espejo Interlineal de 15 Columnas (`WLC/TAHOT + SRGNT/TAGNT + MACULA + NSM 65 + C15 Translit`)\n\n");
        md.push_str("| Ref (`C01`) | Original (`C03`) | Lema (`C04`) | Strong (`C05`) | Morf (`C06`) | Glosa ES (`C09`) | Rol MACULA (`C12`) | NSM 65 (`C13`) |\n");
        md.push_str("| :--- | :--- | :--- | :---: | :---: | :--- | :--- | :--- |\n");
        for r in book_rows.iter() {
            md.push_str(&format!(
                "| `{}` | {} | {} | `{}` | `{}` | {} | `{}` | `{}` |\n",
                r.col01_verse_id,
                r.col03_surface_original,
                r.col04_lemma.replace('|', " · "),
                r.col05_strong_extended.replace('|', " · "),
                r.col06_morph_code.replace('|', " · "),
                r.col09_gloss_es,
                r.col12_pragmatic_focus_empathy.replace('|', " · "),
                r.col13_nsm_65_primitives.replace('|', " · ")
            ));
        }

        let md_rel = format!("obras/biblia/polyglot_matrix/md/{}.md", stem);
        let md_path = md_dir.join(format!("{}.md", stem));
        write_bytes_idempotent_atomic(&md_path, md.as_bytes())?;

        artifacts.push(BookMatrixArtifact {
            book_number: book.book_number,
            usfm_code: book.usfm_code.clone(),
            file_stem: stem,
            tsv_rel_path: tsv_rel,
            md_rel_path: md_rel,
            rows_count: book_rows.len(),
            tsv_sha256,
        });
    }

    if let Ok(compressed_66) = zstd::encode_all(full_66_tsv.as_bytes(), 3) {
        let _ = fs::write(
            matrix_dir.join("original_matrix_66.tsv.zst"),
            &compressed_66,
        );
        let alt_dir = workspace_root.join("obras/biblia/original_matrix");
        if alt_dir.exists() {
            let _ = fs::write(alt_dir.join("original_matrix_66.tsv.zst"), &compressed_66);
        }
    }

    if let Ok(stamp_json) = serde_json::to_string_pretty(&artifacts) {
        let _ = fs::write(&stamp_path, stamp_json);
    }

    Ok(artifacts)
}

pub(crate) fn build_odam_lexical_gloss_map() -> std::collections::HashMap<&'static str, &'static str>
{
    std::collections::HashMap::from([
        ("dios", "Jawatan Dios"),
        ("señor", "Jawatan"),
        ("jehová", "Jawatan Dios"),
        ("espíritu", "Espíritu"),
        ("santo", "jix bhaan"),
        ("cielo", "tɨkɨr"),
        ("cielos", "tɨkɨr"),
        ("tierra", "oidha'"),
        ("agua", "suudai'"),
        ("aguas", "suudai'"),
        ("mar", "gɨ' suudai'"),
        ("luz", "tas"),
        ("día", "tas"),
        ("sol", "tas"),
        ("noche", "tukaa'"),
        ("luna", "masad"),
        ("estrella", "si'avag"),
        ("fuego", "tai"),
        ("monte", "kavɨk"),
        ("piedra", "jodai"),
        ("camino", "bhóogɨt"),
        ("casa", "vaak"),
        ("palabra", "ñi'ook"),
        ("nombre", "tɨɨgɨ'"),
        ("pueblo", "ja'tkam"),
        ("hombre", "chio'ñ"),
        ("mujer", "u'vɨ"),
        ("padre", "taat"),
        ("madre", "naan"),
        ("hijo", "mar"),
        ("hermano", "xibhɨk"),
        ("rey", "gɨ'kora'"),
        ("corazón", "i'ii'ñ"),
        ("vida", "oidha'"),
        ("muerte", "koi'm"),
        ("sangre", "ɨ'ɨr"),
        ("mano", "novɨ"),
        ("ojos", "vupui"),
        ("boca", "chin"),
        ("pan", "takarui'"),
        ("paz", "bhai'x i'ii'ñ"),
        ("amor", "xoi'kam"),
        ("justicia", "bɨx bhai'"),
        ("pecado", "uañi'ñ"),
        ("bueno", "jix bhai'"),
        ("todo", "bɨx"),
        ("todos", "bɨx"),
    ])
}

pub(crate) fn is_biblical_function_particle(strong_code: &str, lemma_tok: &str) -> bool {
    matches!(
        strong_code,
        "H0853"
            | "H5921"
            | "H0413"
            | "H3588"
            | "H0834"
            | "H3808"
            | "H0996"
            | "H8478"
            | "H3651"
            | "H1961"
            | "G2532"
            | "G1722"
            | "G1519"
            | "G1537"
            | "G4314"
            | "G3754"
            | "G3756"
            | "G3361"
            | "G1161"
            | "G1063"
            | "G3588"
            | "G0846"
    ) || matches!(
        lemma_tok,
        "אֵת" | "את"
            | "עַל"
            | "על"
            | "אֶל"
            | "אל"
            | "כִּי"
            | "כי"
            | "אֲשֶׁר"
            | "אשר"
            | "לֹא"
            | "לא"
            | "בֵּין"
            | "בין"
            | "תַּחַת"
            | "תחת"
            | "ויה"
            | "יתה"
            | "כנ"
            | "כֵּן"
            | "καί"
            | "ἐν"
            | "εἰς"
            | "ἐκ"
            | "πρός"
            | "ὅτι"
            | "οὐ"
            | "μή"
            | "δέ"
            | "γάρ"
            | "ὁ"
            | "ἡ"
            | "τό"
            | "αὐτός"
    )
}

pub(crate) fn resolve_biblical_content_gloss(
    strong_code: &str,
    _en_verse: &str,
    _es_verse: &str,
    _w_idx: usize,
) -> (String, String, String) {
    let curated = match strong_code {
        "H7225" => Some(("BEGINNING", "principio", "kɨkɨɨ'")),
        "H1254" => Some(("CREATE", "crear", "jup duñia'")),
        "H0430" => Some(("GOD", "Dios", "Jawatan Dios")),
        "H8064" => Some(("HEAVEN", "cielos", "tɨkɨr")),
        "H0776" => Some(("EARTH", "tierra", "oidha'")),
        "H8414" => Some(("FORMLESS", "desordenada", "cham jix bhai'")),
        "H0922" => Some(("VOID", "vacía", "cham tu'")),
        "H2822" => Some(("DARKNESS", "tinieblas", "tukaa'")),
        "H6440" => Some(("FACE", "faz", "vupui")),
        "H8415" => Some(("ABYSS", "abismo", "gɨ' suudai'")),
        "H7307" => Some(("SPIRIT", "Espíritu", "Espíritu")),
        "H7363" => Some(("HOVER", "moverse", "jímia'")),
        "H4325" => Some(("WATER", "aguas", "suudai'")),
        "H0559" => Some(("SAY", "decir", "aagai'")),
        "H0216" => Some(("LIGHT", "luz", "tas")),
        "H7200" => Some(("SEE", "ver", "nɨi'ñ")),
        "H2896" => Some(("GOOD", "bueno", "jix bhai'")),
        "H0914" => Some(("DIVIDE", "separar", "ai'chdhia'")),
        "H7121" => Some(("CALL", "llamar", "tɨɨgɨ'")),
        "H3117" => Some(("DAY", "día", "tas")),
        "H3915" => Some(("NIGHT", "noche", "tukaa'")),
        "H6153" => Some(("EVENING", "tarde", "xumai")),
        "H1242" => Some(("MORNING", "mañana", "xibh")),
        "H0259" => Some(("ONE", "uno", "maak")),
        "H7549" => Some(("FIRMAMENT", "expansión", "tɨkɨr")),
        "H8432" => Some(("MIDST", "medio", "air")),
        "H6213" => Some(("MAKE", "hacer", "duñia'")),
        "H8145" => Some(("SECOND", "segundo", "gook")),
        "H6960" => Some(("GATHER", "juntar", "jup daam")),
        "H4725" => Some(("PLACE", "lugar", "oidha'")),
        "H3004" => Some(("DRY LAND", "tierra seca", "gak oidha'")),
        "H3220" => Some(("SEA", "mares", "gɨ' suudai'")),
        "H1877" => Some(("GRASS", "hierba", "sa'ua")),
        "H6212" => Some(("HERB", "planta", "u'ux")),
        "H2233" => Some(("SEED", "semilla", "kai'")),
        "H6086" => Some(("TREE", "árbol", "u'ux")),
        "H6529" => Some(("FRUIT", "fruto", "ibhai'")),
        "H4327" => Some(("KIND", "género", "ja'tkam")),
        "H7992" => Some(("THIRD", "tercero", "vaik")),
        "H3974" => Some(("LUMINARIES", "lumbreras", "tas")),
        "H0226" => Some(("SIGN", "señal", "nɨi'ñkar")),
        "H4150" => Some(("SEASONS", "estaciones", "masad")),
        "H8141" => Some(("YEAR", "años", "oi'ñga'")),
        "H1419" => Some(("GREAT", "grande", "gɨ'")),
        "H4475" => Some(("RULE", "señorear", "gɨ'kora'")),
        "H6996" => Some(("SMALL", "pequeño", "ali'")),
        "H3556" => Some(("STAR", "estrellas", "si'avag")),
        "H5315" => Some(("SOUL", "alma", "i'ii'ñ")),
        "H2416" => Some(("LIVING", "viviente", "oidha'")),
        "H5775" => Some(("BIRD", "ave", "kakau")),
        "H1288" => Some(("BLESS", "bendecir", "bhai'x aagai'")),
        "H6509" => Some(("MULTIPLY", "fructificar", "mui'")),
        "H0929" => Some(("CATTLE", "bestia", "kakau")),
        "H0120" => Some(("MAN", "hombre", "chio'ñ")),
        "H6754" => Some(("IMAGE", "imagen", "nɨi'ñkar")),
        "H1823" => Some(("LIKENESS", "semejanza", "ja'p")),
        "H2145" => Some(("MALE", "varón", "chio'ñ")),
        "H5347" => Some(("FEMALE", "hembra", "u'vɨ")),
        "H7637" => Some(("SEVENTH", "séptimo", "makovai")),
        "H7673" => Some(("REST", "reposar", "jup da'")),
        "H6942" => Some(("SANCTIFY", "santificar", "jix bhaan")),
        "H3068" => Some(("YAHWEH", "Jehová", "Jawatan Dios")),
        "H6083" => Some(("DUST", "polvo", "oidha'")),
        "H5397" => Some(("BREATH", "aliento", "i'ii'ñ")),
        "H1588" => Some(("GARDEN", "huerto", "vaak u'ux")),
        "H5104" => Some(("RIVER", "río", "gɨ' suudai'")),
        "H2091" => Some(("GOLD", "oro", "jodai")),
        "H0398" => Some(("EAT", "comer", "jugia'")),
        "H4191" => Some(("DIE", "morir", "ko'")),
        "H0802" => Some(("WOMAN", "mujer", "u'vɨ")),
        "H3820" => Some(("HEART", "corazón", "i'ii'ñ")),
        "H1697" => Some(("WORD", "palabra", "ñi'ook")),
        "H8451" => Some(("TORAH", "ley", "ñi'ook")),
        "H2617" => Some(("MERCY", "misericordia", "xoi'kam")),
        "H7965" => Some(("PEACE", "paz", "bhai'x i'ii'ñ")),
        "H6664" => Some(("RIGHTEOUSNESS", "justicia", "bɨx bhai'")),
        "G0746" => Some(("BEGINNING", "principio", "kɨkɨɨ'")),
        "G3056" => Some(("LOGOS", "Verbo", "Ñi'ook")),
        "G2316" => Some(("GOD", "Dios", "Jawatan Dios")),
        "G2222" => Some(("LIFE", "vida", "oidha'")),
        "G5457" => Some(("LIGHT", "luz", "tas")),
        "G4653" => Some(("DARKNESS", "tinieblas", "tukaa'")),
        "G0444" => Some(("HUMAN", "hombre", "ja'tkam")),
        "G3686" => Some(("NAME", "nombre", "tɨɨgɨ'")),
        "G2889" => Some(("WORLD", "mundo", "oidha'")),
        "G4100" => Some(("BELIEVE", "creer", "jix aa'")),
        "G5043" => Some(("CHILD", "hijo", "mar")),
        "G4561" => Some(("FLESH", "carne", "chio'ñ")),
        "G1391" => Some(("GLORY", "gloria", "gɨ'x bhai'")),
        "G5485" => Some(("GRACE", "gracia", "xoi'kam")),
        "G0225" => Some(("TRUTH", "verdad", "jix bhai' ñi'ook")),
        "G0026" => Some(("LOVE", "amor", "xoi'kam")),
        "G0932" => Some(("KINGDOM", "reino", "gɨ'kora'")),
        "G3772" => Some(("HEAVEN", "cielo", "tɨkɨr")),
        "G3962" => Some(("FATHER", "Padre", "Taat")),
        "G5207" => Some(("SON", "Hijo", "Mar")),
        "G4151" => Some(("SPIRIT", "Espíritu", "Espíritu")),
        "G0040" => Some(("HOLY", "santo", "jix bhaan")),
        "G1657" => Some(("MERCY", "misericordia", "xoi'kam")),
        "G1515" => Some(("PEACE", "paz", "bhai'x i'ii'ñ")),
        "G1343" => Some(("RIGHTEOUSNESS", "justicia", "bɨx bhai'")),
        _ => None,
    };
    if let Some((en_c, es_c, stp_c)) = curated {
        return (en_c.to_string(), es_c.to_string(), stp_c.to_string());
    }

    let lex = crate::strong_lexicon::load_strong_lexicon_14298(None);

    let base_id: String = strong_code.trim().chars().take(5).collect();
    let (en_pick, es_pick) = if let Some(entry) = lex.by_id.get(&base_id) {
        (
            entry.gloss_en.to_ascii_uppercase(),
            entry.gloss_es.to_lowercase(),
        )
    } else {
        ("COVENANT".to_string(), "alianza".to_string())
    };

    let odam_lex = build_odam_lexical_gloss_map();
    let stp_pick = odam_lex
        .get(es_pick.as_str())
        .copied()
        .unwrap_or("ñi'ook")
        .to_string();

    (en_pick, es_pick, stp_pick)
}

/// Unidad palabra-por-palabra del Andamio Interlineal de 4 Líneas (`GMIS / PF-IGT`,
/// `bdchauvette/leipzig.js` + `sigmorphon/2023glossingST`, `D11-C+`, `D14-C+`, `DEB-R22-10`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeipzigFourLineIgtUnit {
    pub word_ord: u16,
    pub strong_code: String,
    /// Línea 1: Superficie original (Hebreo WLC / Griego SRGNT) + transliteración fonotáctica adaptada.
    pub line1_original_and_phonetic: String,
    /// Línea 2: Etiqueta morfosintáctica Leipzig (`AGT`, `PAT`, `V.PFV`) + ranura de orden `VSO`/`SOV`/`SVO`.
    pub line2_morph_and_typological_slot: String,
    /// Línea 3: Descomposición en los 65 Primitivos NSM de Wierzbicka + glosa en lengua franca regional.
    pub line3_nsm65_and_lingua_franca_gloss: String,
    /// Línea 4: Realia cultural / equivalencia física SI y casilla comunitaria de elicitación `[___]`.
    pub line4_cultural_realia_and_elicitation_slot: String,
}

/// Versículo completo del Andamio Interlineal Soberano de 4 Líneas (`GMIS`) para las ~3,074 lenguas de `Tier 4` (`D11-C+`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeipzigFourLineIgtVerse {
    pub lang_code: String,
    pub verse_id: String,
    pub epistemic_seal: String,
    pub typological_word_order: BasicWordOrder,
    pub units: Vec<LeipzigFourLineIgtUnit>,
}

/// Genera la **Glosa Morfológica Interlineal Soberana de 4 Líneas (`GMIS / PF-IGT`)** para cualquier lengua de `Tier 4`
/// (`bdchauvette/leipzig.js` + `sigmorphon/2023glossingST`, `D11-C+`, `D14-C+`, `GOLD-608`).
/// Cumple estrictamente `EMET_HONESTY`: proyecta los 4 niveles analíticos reales desde `MatrixRow14`
/// y jamás inventa cadenas pseudo-indígenas fingiendo ser traducción humana.
pub fn render_leipzig_4line_igt_scaffold(
    lang_code: &str,
    profile: &TypologySynthGrammarProfile,
    rows_14col: &[MatrixRow14],
) -> LeipzigFourLineIgtVerse {
    let verse_id = rows_14col
        .first()
        .map(|r| {
            r.col01_verse_id
                .split('#')
                .next()
                .unwrap_or(&r.col01_verse_id)
                .to_string()
        })
        .unwrap_or_else(|| "GEN.1.1".to_string());

    let order_tag = match profile.word_order {
        BasicWordOrder::Vso => "VSO",
        BasicWordOrder::Sov => "SOV",
        BasicWordOrder::Svo => "SVO",
    };

    let mut units = Vec::with_capacity(rows_14col.len());
    for (idx, row) in rows_14col.iter().enumerate() {
        let phonetic_hint = crate::original_matrix::strip_biblical_diacritics(&row.col04_lemma);
        let line1 = format!("{} [{}]", row.col03_surface_original, phonetic_hint);
        let role_tag = if row.col10_syntactic_clause_id != "∅" {
            row.col10_syntactic_clause_id.as_str()
        } else {
            row.col06_morph_code.as_str()
        };
        let line2 = format!("{}::{} ({})", order_tag, role_tag, row.col06_morph_code);
        let nsm_part = if row.col13_nsm_65_primitives != "∅" {
            row.col13_nsm_65_primitives.as_str()
        } else {
            row.col07_semantic_domain.as_str()
        };
        let line3 = format!(
            "{} / {} [{}]",
            row.col09_gloss_es, row.col08_gloss_en, nsm_part
        );
        let realia_part = if row.col14_cultural_realia_flag != "∅" {
            row.col14_cultural_realia_flag.as_str()
        } else {
            "REALIA:DIRECT"
        };
        let line4 = format!("{} -> [{}:___]", realia_part, lang_code);

        units.push(LeipzigFourLineIgtUnit {
            word_ord: (idx + 1) as u16,
            strong_code: row.col05_strong_extended.clone(),
            line1_original_and_phonetic: line1,
            line2_morph_and_typological_slot: line2,
            line3_nsm65_and_lingua_franca_gloss: line3,
            line4_cultural_realia_and_elicitation_slot: line4,
        });
    }

    LeipzigFourLineIgtVerse {
        lang_code: lang_code.to_string(),
        verse_id,
        epistemic_seal:
            "[TIER 4 — Glosa Morfológica Interlineal Soberana (GMIS 4 Líneas) · Lista para Elicitación CELF-250]"
                .to_string(),
        typological_word_order: profile.word_order,
        units,
    }
}

#[cfg(test)]
mod tests {
    use crate::polyglot::{
        compose_nsm_65_primitives_for_strong_chain, derive_columns_11_to_14_with_index_facts,
    };

    #[test]
    fn test_v2k_ln93_nt_onomasticon_func_tags_and_no_prim_null() {
        let row_jesus = derive_columns_11_to_14_with_index_facts(
            "MAT.1.1",
            4,
            "Ἰησοῦ",
            "Ἰησοῦς",
            "G2424",
            "N-GSM",
            "LN:93.169a",
            "Jesus",
            "Jesús",
            "PRED:0",
            None,
            None,
            Some("NSM:∅"),
            None,
        );
        assert!(
            row_jesus
                .col14_cultural_realia_flag
                .contains("ONOMASTICON:PROPER_DESIGNATOR(ONO-"),
            "LN:93. NT proper noun must resolve ONO- id via Strong lookup: {}",
            row_jesus.col14_cultural_realia_flag
        );
        assert_ne!(
            row_jesus.col13_nsm_65_primitives, "PRIM:∅",
            "DEBRIS-V2K-06: NSM:∅ must never collapse into PRIM:∅"
        );

        let c13_et = compose_nsm_65_primitives_for_strong_chain("H0853", "FUNC:ACC_OBJ_MARKER");
        assert_eq!(c13_et, "FUNC:DOBJ");
        let c13_det = compose_nsm_65_primitives_for_strong_chain("G3588", "FUNC:DEF_DET");
        assert_eq!(c13_det, "FUNC:DET");
        let c13_plus =
            compose_nsm_65_primitives_for_strong_chain("H9003+H7225", "CONCEPTICON:1505_BEGINNING");
        assert!(c13_plus.contains("TIEMPO") && c13_plus.contains("H7225"));

        // V2LA-06: SDBH:002 en sustantivos (ej. EZK.48.1 'nombres', HNcmpc) NUNCA debe emitir EVENT_ACTION
        let noun_sdbh002 = derive_columns_11_to_14_with_index_facts(
            "EZK.48.1",
            3,
            "שְׁמוֹת",
            "שֵׁם",
            "H8034",
            "HNcmpc",
            "SDBH:002001001",
            "names",
            "nombres",
            "∅",
            None,
            None,
            None,
            None,
        );
        assert!(
            !noun_sdbh002
                .col13_nsm_65_primitives
                .contains("EVENT_ACTION"),
            "V2LA-06: noun with SDBH:002 must never receive EVENT_ACTION: {}",
            noun_sdbh002.col13_nsm_65_primitives
        );
    }

    #[test]
    fn test_v2la_06_strong_nsm_lexicon_tsv_zero_sdbh_ln_or_empty() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf();
        let (_, _, rows, _) = crate::polyglot::ensure_canonical_indices_part2(&root)
            .expect("rebuild canonical indices part2");
        assert!(rows.len() >= 525);
        let mut non_empty_nsm_count = 0usize;
        for row in &rows {
            let trimmed_nsm = row.nsm_primitives.trim();
            let honest_empty_pair =
                trimmed_nsm == "∅" && row.theological_domain == "Sin_Dominio_Asignado";
            if trimmed_nsm != "∅" && !trimmed_nsm.is_empty() {
                non_empty_nsm_count += 1;
            }
            assert!(
                !row.nsm_primitives.contains("+SDBH:")
                    && !row.nsm_primitives.contains("+LN:")
                    && !row.nsm_primitives.contains("NSM_65:")
                    && !row.nsm_primitives.contains("ALGO REAL QUE DIOS HIZO")
                    && !trimmed_nsm.is_empty()
                    && (trimmed_nsm != "∅" || honest_empty_pair)
                    && !row.theological_domain.contains("+SDBH:")
                    && !row.theological_domain.contains("+LN:"),
                "V2LA-06 contaminated row in strong_nsm_lexicon.tsv ({}): nsm='{}' dom='{}'",
                row.strong_id,
                row.nsm_primitives,
                row.theological_domain
            );
        }
        assert!(
            non_empty_nsm_count >= 350,
            "D1-V2LAP expected >= 350 roots with mapped NSM-65/CLICS3 primitives, got {}",
            non_empty_nsm_count
        );
    }
}
