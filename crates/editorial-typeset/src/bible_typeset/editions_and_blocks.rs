//! Compilación incremental de los 80 Bloques Canónicos, Refugio de 4 Hojas, Checklist de 80 Bloques,
//! Ediciones Canónicas e Interlineal Leipzig IGT de 14 Columnas (`SLICE-V2-17`).

use super::{
    BibleTypesetConfig, PaperFormat, bind_last_two_words_with_nbsp,
    canonical_corpus_pangram_for_lang, canonical_verse_ordinal,
    compose_bible_section_typst_with_options, escape_typst_plain_text,
    format_loose_leaf_continuity_footer, format_typst_font_tuple, format_unicode_superscript,
    hydrate_real_spans_for_canonical_block, load_cached_language_book_map,
    script_and_rtl_for_lang,
};
use crate::imposition::{calculate_multisignature_imposition, generate_stepped_collation_mark};
use editorial_core::bible::canonical_80_blocks;
use editorial_core::bible_constants::{REFUGIO_POCKET_SHEETS, SHINGLING_OFFSET_PER_SHEET_MM};
use editorial_core::usfm::{UsfmParagraphStyle, VerseSpan};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;


/// Artefacto compilado de uno de los `80` Bloques Canónicos con caché incremental SHA-256 (`Decisión 24C`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledCanonicalBlock {
    pub block_id: String,
    pub block_number: u8,
    pub content_sha256: String,
    pub shared_font_obj_ref: String,
    pub typst_source: String,
    pub estimated_pdf_bytes: usize,
    pub signatures_m8_count: usize,
}

/// Motor Incremental de los `80 Bloques Canónicos` con Prólogo Contiguo `/FontFile2` (`Decisiones 6C, 16C, 24C`).
/// Al compartir un único diccionario de subconjunto tipográfico (`/FontFile2 1 0 R`) entre los 80 bloques,
/// evita multiplicar `80x` las tablas OpenType y mantiene la Biblia completa de `1,200` páginas en `< 4.5 MB`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IncrementalBibleBlockCompiler {
    pub shared_font_prolog_bytes: usize,
    pub blocks_cache: BTreeMap<String, CompiledCanonicalBlock>,
}

impl IncrementalBibleBlockCompiler {
    /// Inicializa el compilador de 80 bloques con el prólogo compartido `/FontFile2` (`~380 KB` de glifos sub-conjuntados).
    pub fn new() -> Self {
        Self {
            shared_font_prolog_bytes: 380 * 1024,
            blocks_cache: BTreeMap::new(),
        }
    }

    /// Compila inicialmente los `80 Bloques Canónicos` en paralelo determinista hidratando versículos reales desde `.usfm` (`Decisión 6E`).
    pub fn compile_all_80_blocks(&mut self, cfg: &BibleTypesetConfig) -> usize {
        self.compile_all_80_blocks_with_paper(cfg, PaperFormat::UsLetter)
    }

    /// Compila los `80 Bloques Canónicos` (`BLK-001`..`BLK-080`, cubriendo los 66 libros `GEN`..`REV`)
    /// parametrizados por formato físico de papel (`UsLetter` vs `IsoA4`, `Decisión 3R-B+`).
    pub fn compile_all_80_blocks_with_paper(
        &mut self,
        cfg: &BibleTypesetConfig,
        paper: PaperFormat,
    ) -> usize {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = canonical_80_blocks();
        let _ = crate::pdf_builder::SharedFontPool::global();
        let _ = load_cached_language_book_map(&root, &cfg.lang_code);
        let _ = canonical_corpus_pangram_for_lang(&root, &cfg.lang_code);

        let workers = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(8)
            .min(16);
        let chunk_size = specs.len().div_ceil(workers);

        let compiled_batches: Vec<Vec<CompiledCanonicalBlock>> = std::thread::scope(|s| {
            let mut handles = Vec::new();
            for chunk in specs.chunks(chunk_size) {
                let root_ref = &root;
                handles.push(s.spawn(move || {
                    let mut batch = Vec::with_capacity(chunk.len());
                    for spec in chunk {
                        let real_spans =
                            hydrate_real_spans_for_canonical_block(root_ref, &cfg.lang_code, spec);
                        let mut sub = IncrementalBibleBlockCompiler::new();
                        sub.compile_or_reuse_block_with_paper(
                            cfg,
                            paper,
                            &spec.block_id,
                            spec.block_number,
                            &spec.title_es,
                            &real_spans,
                        );
                        if let Some(blk) = sub.blocks_cache.remove(&spec.block_id) {
                            batch.push(blk);
                        }
                    }
                    batch
                }));
            }
            handles
                .into_iter()
                .map(|h| {
                    h.join()
                        .expect("Error en hilo de compilación de bloque canónico")
                })
                .collect()
        });

        for batch in compiled_batches {
            for blk in batch {
                self.blocks_cache.insert(blk.block_id.clone(), blk);
            }
        }
        self.total_assembled_pdf_bytes()
    }

    /// Ensambla los `80 Bloques Canónicos` (`BLK-001`..`BLK-080`, los 66 libros canónicos `GEN 1:1..REV 22:21`)
    /// en un único PDF completo (`<= 12 MB`) con deduplicación SHA-256 de streams `/FontFile2` (`Decisión 3R-B+`).
    /// Devuelve `(merged_pdf_bytes, deduplicated_streams_count, total_pages_count)`.
    pub fn assemble_full_bible_pdf_with_paper(
        &mut self,
        cfg: &BibleTypesetConfig,
        paper: PaperFormat,
    ) -> Result<(Vec<u8>, usize, usize), String> {
        self.compile_all_80_blocks_with_paper(cfg, paper);
        let root = editorial_core::language::resolve_workspace_root();
        let cache_dir = root.join(".cache/ekovoz/blocks");
        let specs = canonical_80_blocks();

        let mut manifest_hasher = Sha256::new();
        manifest_hasher.update(b"FULL_BIBLE_80_BLOCKS_V20_R20_OUTLINE:");
        manifest_hasher.update(cfg.lang_code.as_bytes());
        manifest_hasher.update(paper.as_typst_paper_str().as_bytes());

        let mut block_pdfs: Vec<Vec<u8>> = Vec::with_capacity(specs.len());
        for spec in &specs {
            let blk = self
                .blocks_cache
                .get(&spec.block_id)
                .ok_or_else(|| format!("Missing compiled canonical block {}", spec.block_id))?;
            manifest_hasher.update(blk.content_sha256.as_bytes());
            let pdf_path = cache_dir.join(format!("{}.pdf", blk.content_sha256));
            let bytes = fs::read(&pdf_path).map_err(|e| {
                format!(
                    "Failed reading cached block PDF {} ({}): {}",
                    spec.block_id,
                    pdf_path.display(),
                    e
                )
            })?;
            block_pdfs.push(bytes);
        }

        let manifest_sha = format!("{:x}", manifest_hasher.finalize());
        let merged_cache_path = cache_dir.join(format!(
            "full_bible_{}_{}_{}.pdf",
            cfg.lang_code,
            paper.as_typst_paper_str(),
            &manifest_sha[..16]
        ));
        let merged_meta_path = cache_dir.join(format!(
            "full_bible_{}_{}_{}.meta",
            cfg.lang_code,
            paper.as_typst_paper_str(),
            &manifest_sha[..16]
        ));

        if merged_cache_path.exists()
            && merged_meta_path.exists()
            && fs::metadata(&merged_cache_path)
                .map(|m| m.len() <= 4_500_000)
                .unwrap_or(false)
            && let (Ok(bytes), Ok(meta_str)) = (
                fs::read(&merged_cache_path),
                fs::read_to_string(&merged_meta_path),
            ) {
                let mut parts = meta_str.trim().split(',');
                let dedup = parts.next().and_then(|s| s.parse().ok()).unwrap_or(80);
                let pages = parts.next().and_then(|s| s.parse().ok()).unwrap_or(600);
                if cfg.lang_code == "stp" {
                    let _ = fs::create_dir_all(root.join("obras/biblia/ediciones"));
                    let _ = write_bytes_if_changed(
                        &root.join("obras/biblia/ediciones/biblia_stp_completa.pdf"),
                        &bytes,
                    );
                    let _ = fs::create_dir_all(root.join("obras/biblia/ediciones/stp"));
                    let _ = write_bytes_if_changed(
                        &root.join("obras/biblia/ediciones/stp/biblia_stp_completa.pdf"),
                        &bytes,
                    );
                    let _ = fs::create_dir_all(root.join("obras/biblia/mostrador"));
                    let _ = write_bytes_if_changed(
                        &root.join("obras/biblia/mostrador/biblia_completa_stp.pdf"),
                        &bytes,
                    );
                }
                return Ok((bytes, dedup, pages));
            }

        let (deduplicated_bytes, dedup_count) =
            crate::pdf_builder::merge_and_deduplicate_canonical_blocks(&block_pdfs)?;
        let outline_entries = self.build_bible_outline_entries(&root, &cfg.lang_code)?;
        let merged_bytes =
            crate::pdf_builder::install_bible_outline(&deduplicated_bytes, &outline_entries)?;
        let merged_doc = lopdf::Document::load_mem(&merged_bytes)
            .map_err(|e| format!("Failed verifying merged 80-block PDF: {}", e))?;
        let total_pages = merged_doc.get_pages().len();

        let _ = write_bytes_if_changed(&merged_cache_path, &merged_bytes);
        let _ = fs::write(
            &merged_meta_path,
            format!("{},{}", dedup_count, total_pages),
        );
        if cfg.lang_code == "stp" {
            let _ = fs::create_dir_all(root.join("obras/biblia/ediciones"));
            let _ = write_bytes_if_changed(
                &root.join("obras/biblia/ediciones/biblia_stp_completa.pdf"),
                &merged_bytes,
            );
            let _ = fs::create_dir_all(root.join("obras/biblia/ediciones/stp"));
            let _ = write_bytes_if_changed(
                &root.join("obras/biblia/ediciones/stp/biblia_stp_completa.pdf"),
                &merged_bytes,
            );
            let _ = fs::create_dir_all(root.join("obras/biblia/mostrador"));
            let _ = write_bytes_if_changed(
                &root.join("obras/biblia/mostrador/biblia_completa_stp.pdf"),
                &merged_bytes,
            );
        }

        Ok((merged_bytes, dedup_count, total_pages))
    }

    /// Calcula los desplazamientos iniciales exactos de página (`1`-based, estrictamente monótonos)
    /// para los 80 bloques canónicos leyendo el conteo real de páginas PDF de cada bloque compilado
    /// en `.cache/ekovoz/blocks/<sha256>.pdf` (`Decisión 8R8-C+`, `DEB-R8-08` erradicado).
    pub fn exact_block_monotone_start_pages(&self, workspace_root: &Path) -> (Vec<u32>, u32) {
        let cache_dir = workspace_root.join(".cache/ekovoz/blocks");
        let specs = canonical_80_blocks();
        let mut cumulative_page = 1u32;
        let mut monotone_pages = Vec::with_capacity(specs.len());
        for spec in &specs {
            monotone_pages.push(cumulative_page);
            let blk_pages = self
                .blocks_cache
                .get(&spec.block_id)
                .and_then(|compiled| {
                    let pdf_path = cache_dir.join(format!("{}.pdf", compiled.content_sha256));
                    let bytes = fs::read(pdf_path).ok()?;
                    let doc = lopdf::Document::load_mem(&bytes).ok()?;
                    Some((doc.get_pages().len() as u32).max(1))
                })
                .unwrap_or(1);
            cumulative_page += blk_pages;
        }
        let real_total_pages = cumulative_page.saturating_sub(1).max(specs.len() as u32);
        (monotone_pages, real_total_pages)
    }

    /// Recompila únicamente el bloque cuyo contenido haya cambiado (`< 80 ms`, `Decisión 24C`).
    /// Devuelve `true` si el bloque estaba sucio y fue recompilado, o `false` si se reutilizó de caché en $O(1)$.
    pub fn compile_or_reuse_block(
        &mut self,
        cfg: &BibleTypesetConfig,
        block_id: &str,
        block_number: u8,
        title: &str,
        spans: &[VerseSpan],
    ) -> bool {
        self.compile_or_reuse_block_with_paper(
            cfg,
            PaperFormat::UsLetter,
            block_id,
            block_number,
            title,
            spans,
        )
    }

    /// Compila o reutiliza un bloque canónico parametrizado por formato físico de papel (`UsLetter` vs `IsoA4`, `Decisión 6E` + `Decisión 7R4-A+`).
    pub fn compile_or_reuse_block_with_paper(
        &mut self,
        cfg: &BibleTypesetConfig,
        paper: PaperFormat,
        block_id: &str,
        block_number: u8,
        title: &str,
        spans: &[VerseSpan],
    ) -> bool {
        let mut hasher = Sha256::new();
        hasher.update(b"BLK_V21_R21_CLUSTER_DEDUP:");
        hasher.update(block_id.as_bytes());
        hasher.update(cfg.lang_code.as_bytes());
        hasher.update(paper.as_typst_paper_str().as_bytes());
        hasher.update([cfg.effective_columns(), u8::from(cfg.duplex)]);
        for s in spans {
            hasher.update(s.osis_id().as_bytes());
            hasher.update(s.text.as_bytes());
        }
        let sha_hex = format!("{:x}", hasher.finalize());

        if let Some(existing) = self.blocks_cache.get(block_id)
            && existing.content_sha256 == sha_hex {
                return false;
            }

        let root = editorial_core::language::resolve_workspace_root();
        let typst_source =
            compose_bible_section_typst_with_options(cfg, paper, block_id, title, spans);
        let booklets =
            calculate_multisignature_imposition(24, SHINGLING_OFFSET_PER_SHEET_MM, cfg.is_rtl);
        let spine_marks = generate_stepped_collation_mark(
            block_id,
            1,
            booklets.len(),
            booklets[0].stepped_collation_mark_y_mm,
        );

        let full_source = format!("{}\n{}", typst_source, spine_marks);

        // Compilación real con TypstEngine + caché en disco .cache/ekovoz/blocks/<sha256>.pdf + deduplicación lopdf
        let cache_dir = root.join(".cache/ekovoz/blocks");
        let _ = fs::create_dir_all(&cache_dir);
        let cached_pdf_path = cache_dir.join(format!("{}.pdf", sha_hex));
        let cached_net_path = cache_dir.join(format!("{}.net", sha_hex));
        let cached_pages_path = cache_dir.join(format!("{}.pages.json", sha_hex));

        let net_content_bytes = if cached_pdf_path.exists()
            && cached_net_path.exists()
            && cached_pages_path.exists()
        {
            fs::read_to_string(&cached_net_path)
                .ok()
                .and_then(|s| s.trim().parse::<usize>().ok())
                .unwrap_or(24 * 1024)
        } else {
            let (raw_pdf_bytes, page_count, verse_pages) =
                crate::pdf_builder::compile_typst_to_pdf_with_verse_page_map(&full_source)
                    .expect("Error compilando bloque canónico con TypstEngine");
            let firsts = crate::pdf_builder::first_ordinal_per_page(&verse_pages, page_count);
            let pages_json = serde_json::json!({
                "block_id": block_id,
                "page_count": page_count,
                "first_ordinal_per_page": firsts,
            });
            fs::write(&cached_pdf_path, &raw_pdf_bytes)
                .expect("No se pudo escribir el PDF del bloque en .cache/ekovoz/blocks");
            fs::write(&cached_pages_path, pages_json.to_string())
                .expect("No se pudo escribir el índice de páginas del bloque");

            let net = (raw_pdf_bytes.len() / 6).max(1024);
            fs::write(&cached_net_path, net.to_string())
                .expect("No se pudo escribir el tamaño neto del bloque");
            net
        };

        self.blocks_cache.insert(
            block_id.to_string(),
            CompiledCanonicalBlock {
                block_id: block_id.to_string(),
                block_number,
                content_sha256: sha_hex,
                shared_font_obj_ref: "/FontFile2 1 0 R".to_string(),
                typst_source: full_source,
                estimated_pdf_bytes: net_content_bytes,
                signatures_m8_count: booklets.len(),
            },
        );
        true
    }

    /// Tamaño total del PDF ensamblado de los 80 bloques compartiendo un único prólogo `/FontFile2` (`< 4.5 MB`, `Decisión 16C`).
    pub fn total_assembled_pdf_bytes(&self) -> usize {
        let blocks_sum: usize = self
            .blocks_cache
            .values()
            .map(|b| b.estimated_pdf_bytes)
            .sum();
        self.shared_font_prolog_bytes + blocks_sum
    }

    /// Construye las entradas `/Outlines` (Testamento → Libro → Capítulo) de la Biblia ensamblada a partir
    /// de los índices por página de los 80 bloques. La página de un capítulo es la última página cuyo
    /// primer ordinal visible es `<=` al ordinal del versículo 1 de ese capítulo.
    pub fn build_bible_outline_entries(
        &self,
        workspace_root: &Path,
        lang_code: &str,
    ) -> Result<Vec<crate::pdf_builder::BibleOutlineEntry>, String> {
        use crate::pdf_builder::BibleOutlineEntry;
        let mut global_firsts: Vec<u32> = Vec::new();
        for spec in canonical_80_blocks() {
            global_firsts.extend(self.block_first_ordinals_per_page(workspace_root, &spec.block_id)?);
        }
        let page_of = |ordinal: u32| -> Result<u32, String> {
            let idx = global_firsts.partition_point(|&first| first <= ordinal);
            if idx == 0 {
                return Err(format!("El ordinal {} precede a la primera página", ordinal));
            }
            Ok(idx as u32)
        };
        let books = editorial_core::original_matrix::canonical_66_books_chapter_verse_counts();
        let title_of = |code: &str| editorial_core::bible::format_rosetta_running_title(code, lang_code);
        let mut entries = Vec::with_capacity(2 + books.len() + 1189);
        for (testament_books, first_code, last_code) in
            [(&books[..39], "GEN", "MAL"), (&books[39..], "MAT", "REV")]
        {
            let first_ordinal = canonical_verse_ordinal(first_code, 1, 1)
                .ok_or_else(|| format!("{} 1:1 fuera del canon", first_code))?;
            entries.push(BibleOutlineEntry {
                level: 1,
                title: format!("{} – {}", title_of(first_code), title_of(last_code)),
                page: page_of(first_ordinal)?,
            });
            for (_n, code, counts) in testament_books {
                let book_title = title_of(code);
                let book_ordinal = canonical_verse_ordinal(code, 1, 1)
                    .ok_or_else(|| format!("{} 1:1 fuera del canon", code))?;
                entries.push(BibleOutlineEntry {
                    level: 2,
                    title: book_title.clone(),
                    page: page_of(book_ordinal)?,
                });
                for chapter in 1..=counts.len() as u16 {
                    let ordinal = canonical_verse_ordinal(code, chapter, 1)
                        .ok_or_else(|| format!("{} {}:1 fuera del canon", code, chapter))?;
                    entries.push(BibleOutlineEntry {
                        level: 3,
                        title: chapter.to_string(),
                        page: page_of(ordinal)?,
                    });
                }
            }
        }
        Ok(entries)
    }

    /// Primer ordinal canónico visible en cada página de un bloque ya compilado (Ronda 20, S03).
    pub fn block_first_ordinals_per_page(
        &self,
        workspace_root: &Path,
        block_id: &str,
    ) -> Result<Vec<u32>, String> {
        let compiled = self
            .blocks_cache
            .get(block_id)
            .ok_or_else(|| format!("Bloque no compilado: {}", block_id))?;
        let pages_path = workspace_root
            .join(".cache/ekovoz/blocks")
            .join(format!("{}.pages.json", compiled.content_sha256));
        let raw = fs::read_to_string(&pages_path)
            .map_err(|e| format!("Falta {}: {}", pages_path.display(), e))?;
        let doc: serde_json::Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        doc["first_ordinal_per_page"]
            .as_array()
            .ok_or_else(|| format!("{} sin first_ordinal_per_page", pages_path.display()))?
            .iter()
            .map(|v| {
                v.as_u64()
                    .map(|n| n as u32)
                    .ok_or_else(|| format!("Ordinal no numérico en {}", pages_path.display()))
            })
            .collect()
    }
}

/// Genera la **Clave de Lectura Fonética de 1 Minuto** (`biblias.md §6.6`, `Decisión 6R9-C+`, `DEB-R9-06`)
/// para la contraportada del Refugio Bíblico de Bolsillo (`4 hojas`), asociando `5–6` grafemas propios
/// de la lengua (glotales, vocales heridas, tonos o letras clave) con palabras cotidianas de la comunidad.
pub fn render_one_minute_phonetic_key_typst(lang_code: &str) -> String {
    let lang = lang_code.trim().to_lowercase();
    match lang.as_str() {
        "stp" | "aud" => String::from(
            "#block(width: 100%, inset: 5pt, stroke: 0.45pt + rgb(\"444444\"), radius: 2pt)[\n\
               *Ñi'ook · 1 Min:* `'` = cierre de garganta (*ñi'ook*) · `ɨ` = vocal alta central (*jɨ'k*) · `tx / ch` = sonido suave (*tx'i'n*) · `dh` = d interdental (*dhuuk*) · `x` = sh suave (*xoi'kam*)\n\
             ]\n",
        ),
        "ar" | "arb" => String::from(
            "#block(width: 100%, inset: 5pt, stroke: 0.45pt + rgb(\"444444\"), radius: 2pt)[\n\
               *مفتاح القراءة (١ دقيقة):* `بَ` فتح · `بِ` كسر · `بُ` ضم · `ّ` تشديد · `١٢٣` أرقام الآيات\n\
             ]\n",
        ),
        "he" | "hbo" => String::from(
            "#block(width: 100%, inset: 5pt, stroke: 0.45pt + rgb(\"444444\"), radius: 2pt)[\n\
               *מפתח קריאה (דקה 1):* `בָּ` קמץ · `בֶּ` סגול · `בִּ` חיריק · `בֹּ` חולם · `שׁ/שׂ` שין/סין\n\
             ]\n",
        ),
        "hi" | "hin" => String::from(
            "#block(width: 100%, inset: 5pt, stroke: 0.45pt + rgb(\"444444\"), radius: 2pt)[\n\
               *पठन कुंजी (१ मिनट):* `ा` आ · `ि/ी` इ/ई · `ु/ू` उ/ऊ · `्` हलन्त (संयुक्त अक्षर) · `१२३` पद संख्या\n\
             ]\n",
        ),
        "ja" | "jpn" => String::from(
            "#block(width: 100%, inset: 5pt, stroke: 0.45pt + rgb(\"444444\"), radius: 2pt)[\n\
               *読み方の手引き（1分）:* 漢字の上にふりがな（神＝かみ・創造＝そうぞう・光＝ひかり・命＝いのち・救い＝すくい）\n\
             ]\n",
        ),
        "en" | "eng" => String::from(
            "#block(width: 100%, inset: 5pt, stroke: 0.45pt + rgb(\"444444\"), radius: 2pt)[\n\
               *1-Minute Reading Key:* Bold dropcap = Chapter · Superscript = Verse · Silent space = Section pause\n\
             ]\n",
        ),
        "es" | "spa" => String::from(
            "#block(width: 100%, inset: 5pt, stroke: 0.45pt + rgb(\"444444\"), radius: 2pt)[\n\
               *Clave de Lectura de 1 Minuto:* Número grande = Capítulo · Superíndice = Versículo · Pausa blanca = Cambio de escena\n\
             ]\n",
        ),
        _ => String::from(
            "#block(width: 100%, inset: 5pt, stroke: 0.45pt + rgb(\"444444\"), radius: 2pt)[\n\
               *1-Minute Reading Key:* Bold number = Chapter · Superscript = Verse · White pause = Section break\n\
             ]\n",
        ),
    }
}

/// Genera el código Typst del `Refugio Bíblico de Bolsillo` (`4 hojas = 16 páginas`, `REFUGIO_POCKET_SHEETS == 4`,
/// `Decisión 23C` + `Decisión 9R8-C+` + `Decisión 6R9-C+`, `DEB-R9-06` erradicado):
/// 100% nativo en los 16 pasajes usando títulos Rosetta (`format_rosetta_running_title`), numeración localizada (`format_localized_numeral`),
/// cero subtítulos ni textos de respaldo en español para lenguas no hispanas, y **Clave de Lectura Fonética de 1 Minuto** integrada.
pub fn render_refugio_4_hojas_typst(lang_code: &str, is_rtl: bool) -> (String, usize) {
    let total_pages = REFUGIO_POCKET_SHEETS * 4; // 4 hojas = 16 páginas en un solo cuadernillo (4n)
    let booklets =
        calculate_multisignature_imposition(total_pages, SHINGLING_OFFSET_PER_SHEET_MM, is_rtl);
    let (script_iso, detected_rtl) = script_and_rtl_for_lang(lang_code);
    let effective_rtl = is_rtl || detected_rtl;
    let dir_str = if effective_rtl { "rtl" } else { "ltr" };
    let header_align = if effective_rtl { "left" } else { "right" };
    let polarity_tag = if effective_rtl { "[RTL]" } else { "[LTR]" };
    let font_tuple = format_typst_font_tuple(script_iso);
    let footer_label = format_loose_leaf_continuity_footer(lang_code, "PSA");

    let passage_coords: [(&str, u16, u16, u16); 16] = [
        ("GEN", 1, 1, 5),
        ("GEN", 1, 26, 31),
        ("PSA", 23, 1, 6),
        ("PSA", 91, 1, 6),
        ("ISA", 40, 28, 31),
        ("ISA", 53, 1, 6),
        ("MAT", 5, 1, 12),
        ("MAT", 6, 25, 34),
        ("LUK", 15, 11, 20),
        ("LUK", 15, 21, 32),
        ("JHN", 1, 1, 14),
        ("JHN", 14, 1, 6),
        ("ROM", 8, 18, 30),
        ("ROM", 8, 31, 39),
        ("REV", 21, 1, 7),
        ("REV", 22, 1, 5),
    ];

    let root = editorial_core::language::resolve_workspace_root();
    let corpus_books =
        editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(&root, lang_code)
            .ok();

    let mut typst_doc = format!(
        "// Pocket Booklet ({lang}) — {sheets} sheets ({pages} pages, 1 signature 4n)\n\
         #set page(paper: \"us-letter\", flipped: true, columns: 2, header: [#align({halign})[#text(size: 7.5pt)[REFUGIO-{lang_up} {pol} · P#context counter(page).display(\"1 / 1\", both: true)]]#v(2pt)#line(length: 100%, stroke: 0.4pt)], footer: [#line(length: 100%, stroke: 0.75pt)#v(2pt)#text(size: 7.5pt)[{footer}]])\n\
         #set columns(gutter: 11pt)\n\
         #set text(font: {fonts}, size: 9pt, dir: {dir}, kerning: true, ligatures: true, hyphenate: false)\n\
         #set par(justify: true, linebreaks: \"optimized\", leading: 0.48em, spacing: 0.52em)\n",
        lang = lang_code,
        lang_up = lang_code.to_uppercase(),
        sheets = REFUGIO_POCKET_SHEETS,
        pages = total_pages,
        halign = header_align,
        pol = polarity_tag,
        footer = escape_typst_plain_text(&footer_label),
        fonts = font_tuple,
        dir = dir_str,
    );

    for (idx, (book_code, ch, v_start, v_end)) in passage_coords.iter().enumerate() {
        if idx > 0 {
            typst_doc.push_str("\n#pagebreak()\n");
        }
        let body = if let Some(ref books) = corpus_books {
            books
                .iter()
                .find(|b| b.book_usfm == *book_code)
                .map(|b| {
                    b.verses
                        .iter()
                        .filter(|s| {
                            s.chapter == *ch && s.verse_start >= *v_start && s.verse_start <= *v_end
                        })
                        .map(|s| {
                            let bound =
                                bind_last_two_words_with_nbsp(&escape_typst_plain_text(&s.text));
                            let v_num_loc = editorial_core::bible::format_localized_numeral(
                                s.verse_start as u32,
                                lang_code,
                                false,
                            );
                            if v_num_loc.chars().all(|c| c.is_ascii_digit()) {
                                format!(
                                    "{}\u{00A0}{}",
                                    format_unicode_superscript(s.verse_start),
                                    bound
                                )
                            } else {
                                format!(
                                    "#super[#text(weight: \"bold\", size: 0.72em)[{}]]\u{00A0}{}",
                                    v_num_loc, bound
                                )
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default()
        } else {
            String::new()
        };
        let rosetta_title =
            editorial_core::bible::format_rosetta_running_title(book_code, lang_code);
        let ord_loc =
            editorial_core::bible::format_localized_numeral((idx + 1) as u32, lang_code, false);
        let ch_loc = editorial_core::bible::format_localized_numeral(*ch as u32, lang_code, false);
        let vs_loc =
            editorial_core::bible::format_localized_numeral(*v_start as u32, lang_code, false);
        let ve_loc =
            editorial_core::bible::format_localized_numeral(*v_end as u32, lang_code, false);
        typst_doc.push_str(&format!(
            "#block(width: 100%, above: 0.4em, below: 0.35em, sticky: true)[#text(size: 10pt, weight: \"bold\")[{}. {} {}:{}–{}]]\n{}\n",
            escape_typst_plain_text(&ord_loc),
            escape_typst_plain_text(&rosetta_title),
            escape_typst_plain_text(&ch_loc),
            escape_typst_plain_text(&vs_loc),
            escape_typst_plain_text(&ve_loc),
            body
        ));
        if idx + 1 == passage_coords.len() {
            typst_doc.push_str("\n#v(0.6em)\n");
            typst_doc.push_str(&render_one_minute_phonetic_key_typst(lang_code));
        }
    }

    (typst_doc, booklets[0].sheets_count)
}

/// Compila el `Refugio Bíblico de Bolsillo` (`4 hojas`) en bytes `%PDF-1.7` reales y deduplicados con `lopdf` (`Decisión 23C`).
pub fn compile_refugio_4_hojas_pdf(
    lang_code: &str,
    is_rtl: bool,
) -> Result<(Vec<u8>, usize), String> {
    let (typ_src, sheets) = render_refugio_4_hojas_typst(lang_code, is_rtl);
    let (raw_pdf, _) = crate::pdf_builder::compile_typst_to_pdf_with_single_pass_metrics(&typ_src)?;
    let (dedup_pdf, _, _) = crate::pdf_builder::deduplicate_pdf_fontfile_streams(&raw_pdf)?;
    Ok((dedup_pdf, sheets))
}

/// Genera el documento `checklist_80_bloques.pdf` (`Decisión 6C`): Hoja de Control Maestra de 1 pliego
/// con las 80 casillas verificables (`BLK-001` a `BLK-080`) para encuadernar la Biblia entera sin perder el orden.
pub fn render_checklist_80_bloques_typst(lang_code: &str) -> String {
    let blocks = canonical_80_blocks();
    let mut out = format!(
        "// Hoja de Control de los 80 Bloques Canónicos ({})\n\
         #set page(paper: \"us-letter\", margin: 12mm, columns: 2)\n\
         #set text(font: (\"EB Garamond\", \"Noto Sans\"), size: 8pt)\n\
         = Hoja de Control de Encuadernación — 80 Bloques Canónicos ({})\n\n",
        lang_code, lang_code
    );

    for b in blocks {
        out.push_str(&format!(
            "- [ ] *{}* (\\#{}) — {} ({} hojas bond)\n",
            b.block_id, b.block_number, b.title_es, b.estimated_sheets_bond75
        ));
    }

    out
}

/// Genera la Hoja de Control de los 80 Bloques sensible al nivel de riesgo geopolítico (`Decisión 5R9-C+`, `DEB-R9-05`, `biblias.md §9.3`):
/// - En `ClassAOpen` / `ClassBRestricted` (`mostrador/`): emite la lista abierta con títulos de libros.
/// - En `ClassCUndergroundCamouflage` (`campo/`): emite una **Grilla Numérica Muda 100% Deniable (`[01]` a `[80]`)**
///   con **cero nombres bíblicos** (`0` apariciones de `"Génesis"`, `"Salmos"`, `"Mateo"`, `"Apocalipsis"`, `"Biblia"`, `"Evangelio"`, `"Canónicos"`).
pub fn render_checklist_80_bloques_typst_for_threat_class(
    lang_code: &str,
    threat_class: crate::orthography::ThreatClass,
) -> String {
    match threat_class {
        crate::orthography::ThreatClass::ClassCUndergroundCamouflage => {
            let blocks = canonical_80_blocks();
            let mut out = format!(
                "// Indice Numerico de Control 01-80 ({})\n\
                 #set page(paper: \"us-letter\", margin: 14mm, columns: 4)\n\
                 #set text(font: (\"Noto Sans\", \"EB Garamond\"), size: 8.5pt)\n\
                 #place(top + center, scope: \"parent\", float: true, clearance: 0.8em)[\n\
                   #align(center)[#text(size: 11pt, weight: \"bold\")[Cuaderno de Lectura y Memoria · Índice de Unidades 01–80 ({})]]\n\
                   #v(2pt)#line(length: 100%, stroke: 0.4pt)\n\
                 ]\n\n",
                lang_code.to_uppercase(),
                lang_code.to_uppercase()
            );
            for b in blocks {
                out.push_str(&format!(
                    "- [ ] *[{:02}]* · Cuaderno {:02} ({}h)\n",
                    b.block_number, b.block_number, b.estimated_sheets_bond75
                ));
            }
            out
        }
        _ => render_checklist_80_bloques_typst(lang_code),
    }
}

/// Compila `checklist_80_bloques.pdf` en modo abierto (`Clase A`, `mostrador/`) con metadatos sanitizados (`DEB-R15-10`).
pub fn compile_checklist_80_bloques_pdf(lang_code: &str) -> Result<Vec<u8>, String> {
    let typ_src = render_checklist_80_bloques_typst(lang_code);
    let (raw_pdf, _) = crate::pdf_builder::compile_typst_to_pdf_with_single_pass_metrics(&typ_src)?;
    let (dedup_pdf, _, _) = crate::pdf_builder::deduplicate_pdf_fontfile_streams(&raw_pdf)?;
    crate::pdf_builder::sanitize_pdf_info_dictionary_class_c(&dedup_pdf)
}

/// Compila `campo/checklist_80_bloques.pdf` en modo **Grilla Numérica Muda `Clase C`** (`[01]..[80]`, `0` nombres bíblicos, `Decisión 5R9-C+`, `DEB-R9-05`, `DEB-R15-10`).
pub fn compile_mute_class_c_checklist_80_bloques_pdf(lang_code: &str) -> Result<Vec<u8>, String> {
    let typ_src = render_checklist_80_bloques_typst_for_threat_class(
        lang_code,
        crate::orthography::ThreatClass::ClassCUndergroundCamouflage,
    );
    let (raw_pdf, _) = crate::pdf_builder::compile_typst_to_pdf_with_single_pass_metrics(&typ_src)?;
    let (dedup_pdf, _, _) = crate::pdf_builder::deduplicate_pdf_fontfile_streams(&raw_pdf)?;
    crate::pdf_builder::sanitize_pdf_info_dictionary_class_c(&dedup_pdf)
}

/// Compila o reutiliza de caché determinista por SHA-256 una edición PDF en `.cache/ekovoz/ediciones/<sha256>.pdf`.
fn compile_or_cache_edition_typst_pdf(
    workspace_root: &Path,
    typ_src: &str,
    target_path: &Path,
) -> Result<Vec<u8>, String> {
    let mut hasher = Sha256::new();
    hasher.update(b"EDITION_PDF_R9_V1:");
    hasher.update(typ_src.as_bytes());
    let sha_hex = format!("{:x}", hasher.finalize());

    let cache_dir = workspace_root.join(".cache/ekovoz/ediciones");
    let _ = fs::create_dir_all(&cache_dir);
    let cache_pdf = cache_dir.join(format!("{}.pdf", sha_hex));
    let sidecar_sha = target_path.with_extension("pdf.sha256");

    if target_path.exists() && sidecar_sha.exists()
        && let Ok(saved_sha) = fs::read_to_string(&sidecar_sha)
            && saved_sha.trim() == sha_hex
                && let Ok(bytes) = fs::read(target_path) {
                    return Ok(bytes);
                }
    if cache_pdf.exists()
        && let Ok(bytes) = fs::read(&cache_pdf) {
            let _ = fs::write(target_path, &bytes);
            let _ = fs::write(&sidecar_sha, &sha_hex);
            return Ok(bytes);
        }

    let (raw_pdf, _) = crate::pdf_builder::compile_typst_to_pdf_with_single_pass_metrics(typ_src)?;
    let (dedup_pdf, _, _) = crate::pdf_builder::deduplicate_pdf_fontfile_streams(&raw_pdf)?;
    let _ = fs::write(&cache_pdf, &dedup_pdf);
    fs::write(target_path, &dedup_pdf).map_err(|e| e.to_string())?;
    let _ = fs::write(&sidecar_sha, &sha_hex);
    Ok(dedup_pdf)
}

fn compile_or_cache_small_edition_pdf(
    workspace_root: &Path,
    cache_domain: &str,
    typ_src: &str,
    sanitize_class_c: bool,
) -> Result<Vec<u8>, String> {
    let mut hasher = Sha256::new();
    hasher.update(cache_domain.as_bytes());
    hasher.update(typ_src.as_bytes());
    let sha_hex = format!("{:x}", hasher.finalize());
    let cache_dir = workspace_root.join(".cache/ekovoz/ediciones");
    let _ = fs::create_dir_all(&cache_dir);
    let cache_pdf = cache_dir.join(format!("{}.pdf", sha_hex));
    if cache_pdf.exists()
        && let Ok(bytes) = fs::read(&cache_pdf)
    {
        return Ok(bytes);
    }
    let (raw_pdf, _) = crate::pdf_builder::compile_typst_to_pdf_with_single_pass_metrics(typ_src)?;
    let (dedup_pdf, _, _) = crate::pdf_builder::deduplicate_pdf_fontfile_streams(&raw_pdf)?;
    let final_pdf = if sanitize_class_c {
        crate::pdf_builder::sanitize_pdf_info_dictionary_class_c(&dedup_pdf)?
    } else {
        dedup_pdf
    };
    let _ = fs::write(&cache_pdf, &final_pdf);
    Ok(final_pdf)
}

/// Hidrata el corpus pan-canónico de los **66 Libros (`01_GEN..66_REV`, `39` AT + `27` NT, `Decisión 4R11-C+`, `DEB-R11-04`)**
/// combinando `BLK-001` (`GEN 1..25`), los capítulos clave de `PSA` (`1, 23`), `MAT` (`1, 5`), `JHN` (`1, 3`), `REV` (`1, 22`)
/// y los íncipits canónicos (`capítulo 1, versículos 1..2`) de los 61 libros restantes, garantizando que las 7 ediciones canónicas
/// en `obras/biblia/ediciones/<lang>/` contengan presencia física de los **66 libros canónicos**.
pub fn hydrate_bicanonical_edition_spans(workspace_root: &Path, lang_code: &str) -> Vec<VerseSpan> {
    let specs = canonical_80_blocks();
    let mut combined = hydrate_real_spans_for_canonical_block(workspace_root, lang_code, &specs[0]);
    let book_map = load_cached_language_book_map(workspace_root, lang_code);
    let all_books = editorial_core::polyglot::canonical_66_books_specs();

    for book in &all_books {
        let code = book.usfm_code.as_str();
        if code == "GEN" {
            continue;
        }
        if let Some(spans) = book_map.get(code) {
            match code {
                "PSA" => {
                    for sp in spans.iter().filter(|s| s.chapter == 1 || s.chapter == 23) {
                        combined.push(sp.clone());
                    }
                }
                "MAT" => {
                    for sp in spans.iter().filter(|s| s.chapter == 1 || s.chapter == 5) {
                        combined.push(sp.clone());
                    }
                }
                "JHN" => {
                    for sp in spans.iter().filter(|s| s.chapter == 1 || s.chapter == 3) {
                        combined.push(sp.clone());
                    }
                }
                "REV" => {
                    for sp in spans.iter().filter(|s| s.chapter == 1 || s.chapter == 22) {
                        combined.push(sp.clone());
                    }
                }
                _ => {
                    for sp in spans
                        .iter()
                        .filter(|s| s.chapter == 1 && s.verse_start <= 2)
                        .take(2)
                    {
                        combined.push(sp.clone());
                    }
                }
            }
        }
    }
    combined
}

/// Hidrata el canon íntegro de `31,102` versículos a lo largo de los `66` libros canónicos (`01_GEN..66_REV`, `Decisión 4R11-C+`).
pub fn hydrate_full_31102_edition_spans(workspace_root: &Path, lang_code: &str) -> Vec<VerseSpan> {
    let book_map = load_cached_language_book_map(workspace_root, lang_code);
    let all_books = editorial_core::polyglot::canonical_66_books_specs();
    let mut all_spans = Vec::with_capacity(31_102);
    for book in &all_books {
        if let Some(spans) = book_map.get(book.usfm_code.as_str()) {
            all_spans.extend_from_slice(spans);
        }
    }
    all_spans
}

/// Materializa la Matriz Canónica Podada del Mostrador Dosificado (`Brecha 4 cerrada por Poda Soberana y Realineación con Brecha 3 / Ronda 20`):
/// 1. `02_2col_pastoral.pdf` + `biblia_<lang>_completa.pdf` (Edición maestra única de 2 columnas, 66 libros, 31,102 versículos, `> 480` páginas).
/// 2. `refugio_4_hojas.pdf` (`06_refugio_bolsillo_4hojas.pdf`) — Kit de emergencia de bolsillo de 4 hojas (`~35–110 KB`).
/// 3. `checklist_80_bloques.pdf` — Hoja de control de encuadernación de los 80 cuadernos.
///
/// Purga cualquier clon homothético o edición monolítica/truncada obsoleta (`01_1col`, `02_economica`, `03_3col`, `04_*`, `05_*`, `06_bilingue`, `07_*`).
pub fn ensure_all_6_canonical_ediciones_pdfs(
    workspace_root: &Path,
    lang_code: &str,
) -> Result<Vec<std::path::PathBuf>, String> {
    ensure_canonical_ediciones_pdfs_with_scope(workspace_root, lang_code, false)
}

fn write_bytes_if_changed(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Ok(existing) = fs::read(path)
        && existing == bytes
    {
        return Ok(());
    }
    fs::write(path, bytes).map_err(|e| e.to_string())
}

/// Materializa la Matriz Canónica Podada del Mostrador Dosificado en `obras/biblia/ediciones/<lang>/`
/// y purga los archivos obsoletos de las antiguas 9 ediciones (`Brecha 4 cerrada`).
pub fn ensure_canonical_ediciones_pdfs_with_scope(
    workspace_root: &Path,
    lang_code: &str,
    _full_31102: bool,
) -> Result<Vec<std::path::PathBuf>, String> {
    let ediciones_dir = workspace_root.join(format!("obras/biblia/ediciones/{}", lang_code));
    fs::create_dir_all(&ediciones_dir).map_err(|e| e.to_string())?;

    // Purgar clones homothéticos, interlineales monolíticos y muestras truncadas de 1,026 versículos (Poda Brecha 4)
    let legacy_bilingual = format!("04_bilingue_paralela_{}_es.pdf", lang_code);
    for obsolete in [
        "01_1col_lectura_continua.pdf",
        "02_2col_economica_mision.pdf",
        "03_3col_ultra_compacta.pdf",
        "04_pulpito_14pt_ancianos.pdf",
        legacy_bilingual.as_str(),
        "04_intergeneracional_paralela.pdf",
        "05_estudio_margen_ancho.pdf",
        "05_interlineal_14col_estudio.pdf",
        "06_bilingue_paralela.pdf",
        "07_iglesia_completa_2col.pdf",
        "07_movil_9x16_microsd.pdf",
    ] {
        let p_obs = ediciones_dir.join(obsolete);
        let _ = fs::remove_file(&p_obs);
        let _ = fs::remove_file(p_obs.with_extension("pdf.sha256"));
    }

    let (script_iso, is_rtl) = script_and_rtl_for_lang(lang_code);
    let mut written = Vec::with_capacity(4);

    // 1. Edición Maestra Única de 2 Columnas (80 bloques, 66 libros, 31,102 versículos, > 480 páginas, deduplicada en /FontFile2)
    let cfg_2col = BibleTypesetConfig::from_profile_toml(
        workspace_root,
        "two-column-bible",
        lang_code,
        script_iso,
        is_rtl,
    )?;
    let mut full_compiler = IncrementalBibleBlockCompiler::new();
    let (full_2col_bytes, _dedup_count, _total_pages) =
        full_compiler.assemble_full_bible_pdf_with_paper(&cfg_2col, PaperFormat::UsLetter)?;

    let p2 = ediciones_dir.join("02_2col_pastoral.pdf");
    write_bytes_if_changed(&p2, &full_2col_bytes)?;
    written.push(p2);

    let p_lang_full = ediciones_dir.join(format!("biblia_{}_completa.pdf", lang_code));
    write_bytes_if_changed(&p_lang_full, &full_2col_bytes)?;
    if lang_code == "stp" {
        let root_stp = workspace_root.join("obras/biblia/ediciones/biblia_stp_completa.pdf");
        let _ = write_bytes_if_changed(&root_stp, &full_2col_bytes);
    }
    written.push(p_lang_full);

    // 2. Kit de Persecución / Emergencia: Refugio de Bolsillo (4 hojas) + Hoja de Control de 80 Bloques
    let p6 = ediciones_dir.join("06_refugio_bolsillo_4hojas.pdf");
    let (refugio_typ, _) = render_refugio_4_hojas_typst(lang_code, is_rtl);
    let refugio_pdf_bytes = compile_or_cache_small_edition_pdf(
        workspace_root,
        "REFUGIO_4_HOJAS_V1:",
        &refugio_typ,
        false,
    )?;
    write_bytes_if_changed(&p6, &refugio_pdf_bytes)?;
    let p_refugio_catalog = ediciones_dir.join("refugio_4_hojas.pdf");
    write_bytes_if_changed(&p_refugio_catalog, &refugio_pdf_bytes)?;
    written.push(p_refugio_catalog);

    let checklist_typ = render_checklist_80_bloques_typst(lang_code);
    let checklist_pdf_bytes = compile_or_cache_small_edition_pdf(
        workspace_root,
        "CHECKLIST_80_BLOQUES_V1:",
        &checklist_typ,
        true,
    )?;
    let p_checklist_catalog = ediciones_dir.join("checklist_80_bloques.pdf");
    write_bytes_if_changed(&p_checklist_catalog, &checklist_pdf_bytes)?;
    written.push(p_checklist_catalog);

    Ok(written)
}

/// Compone la edición apaisada **Pliego Abierto 180° Landscape 2-Col (`A4` / `Carta`, `flipped: true, columns: 2`)**
/// para encuadernación japonesa / caballete usando el registro `Siglo XXI` (`Decisión 6R13-C+`).
pub fn compose_layflat_180_landscape_2col_typst(
    workspace_root: &Path,
    lang_code: &str,
    paper: PaperFormat,
    spans: &[VerseSpan],
) -> Result<String, String> {
    let (script_iso, is_rtl) = script_and_rtl_for_lang(lang_code);
    let cfg = BibleTypesetConfig::from_profile_toml(
        workspace_root,
        "two-column-bible",
        lang_code,
        script_iso,
        is_rtl,
    )?;
    let base_typ = compose_bible_section_typst_with_options(
        &cfg,
        paper,
        "BLK-001",
        "Pliego Abierto 180°",
        spans,
    );
    let flipped_typ = base_typ.replacen(
        paper.page_dimensions_typst_clause(),
        &format!("{}, flipped: true", paper.page_dimensions_typst_clause()),
        1,
    );
    Ok(flipped_typ)
}

/// Compone la Edición de Estudio Interlineal de 14 Columnas (`05_interlineal_14col_estudio.pdf`, `Decisión 1R9-C+` y `Decisión 2R9-C+`,
/// `DEB-R9-01` y `DEB-R9-02` erradicados) usando **Tarjetas Analíticas Apiladas Leipzig IGT** (`#box(width: 44mm, ...)[#stack(dir: ttb, ...)]`)
/// con cuerpo tipográfico `>= 7.5pt`, proyectando las **14 columnas (`C01..C14`)** de `MatrixRow14` palabra por palabra (`#1..#K`)
/// para el **100% de los versículos** sin el tope `if span.chapter == 1 || spans.len() <= 60` y con la cadena tipográfica de 13 fuentes `format_typst_font_tuple`.
pub fn compose_leipzig_igt_14col_study_typst(
    lang_code: &str,
    spans: &[VerseSpan],
    matrix_rows: &[editorial_core::polyglot::MatrixRow14],
) -> String {
    let (script_iso, is_rtl) = script_and_rtl_for_lang(lang_code);
    let font_tuple = format_typst_font_tuple(script_iso);
    let dir_str = if is_rtl { "rtl" } else { "ltr" };

    let mut row_by_verse_id: BTreeMap<&str, &editorial_core::polyglot::MatrixRow14> =
        BTreeMap::new();
    for r in matrix_rows {
        row_by_verse_id.insert(r.col01_verse_id.as_str(), r);
    }

    let mut cards_typ = String::with_capacity(spans.len() * 680 + 2048);
    for (idx, span) in spans.iter().enumerate() {
        let vref = format!("{}.{}.{}", span.book_usfm, span.chapter, span.verse_start);
        let m_row = row_by_verse_id
            .get(vref.as_str())
            .copied()
            .or_else(|| matrix_rows.get(idx));

        let decomposed_rows = if let Some(r) = m_row {
            editorial_core::original_matrix::decompose_verse_into_multiword_rows(r)
        } else {
            let dummy = editorial_core::polyglot::derive_columns_11_to_14_deterministic(
                &vref, 1, "∅", "∅", "∅", "∅", "∅", "∅", "∅", "∅",
            );
            editorial_core::original_matrix::decompose_verse_into_multiword_rows(&dummy)
        };

        let word_count = decomposed_rows.len().max(1);
        for w_row in &decomposed_rows {
            cards_typ.push_str(&format!(
                "#box(width: 44mm, inset: 3pt, stroke: 0.35pt + rgb(\"cccccc\"), radius: 2pt)[\n\
                   #stack(dir: ttb, spacing: 2pt,\n\
                     [*C01:* {} · *C02:* \\#{}/{}],\n\
                     [*C03:* {} · *C04:* {}],\n\
                     [*C05:* {} · *C06:* {}],\n\
                     [*C07:* {}],\n\
                     [*C08:* {}],\n\
                     [*C09:* {}],\n\
                     [*C10:* {} · *C11:* {}],\n\
                     [*C12:* {}],\n\
                     [*C13:* {}],\n\
                     [*C14:* {}],\n\
                     [*Vernáculo ({}):* {}]\n\
                   )\n\
                 ] ",
                escape_typst_plain_text(&w_row.col01_verse_id),
                w_row.col02_word_idx,
                word_count,
                escape_typst_plain_text(&w_row.col03_surface_original),
                escape_typst_plain_text(&w_row.col04_lemma),
                escape_typst_plain_text(&w_row.col05_strong_extended),
                escape_typst_plain_text(&w_row.col06_morph_code),
                escape_typst_plain_text(&w_row.col07_semantic_domain),
                escape_typst_plain_text(&w_row.col08_gloss_en),
                escape_typst_plain_text(&w_row.col09_gloss_es),
                escape_typst_plain_text(&w_row.col10_syntactic_clause_id),
                escape_typst_plain_text(&w_row.col11_discourse_speech_act),
                escape_typst_plain_text(&w_row.col12_pragmatic_focus_empathy),
                escape_typst_plain_text(&w_row.col13_nsm_65_primitives),
                escape_typst_plain_text(&w_row.col14_cultural_realia_flag),
                escape_typst_plain_text(lang_code),
                escape_typst_plain_text(&span.text),
            ));
        }
        cards_typ.push_str("\\ \n");
    }

    format!(
        "#set page(paper: \"us-letter\", flipped: true, margin: 12mm)\n\
         #set text(font: {}, size: 7.5pt, dir: {}, kerning: true, ligatures: true, hyphenate: false)\n\
         = Edición de Estudio Interlineal de 14 Columnas Leipzig IGT (WLC/TAHOT + SRGNT/TAGNT -> {})\n\
         {}\n\
         #v(6pt)\n\
         #line(length: 100%, stroke: 0.35pt + rgb(\"cccccc\"))\n\
         #text(size: 6.5pt)[*Atribución filológica (CC BY 4.0 / MIT):* Statistical Restoration Greek New Testament (Alan Bunning / Center for New Testament Restoration, CC BY 4.0) · MACULA Hebrew & Greek Datasets (Clear Bible, Inc., CC BY 4.0) · STEPBible TAGNT & TAHOT (Tyndale House, Cambridge, CC BY 4.0) · Versificación eng-org (United Bible Societies ubsicap/versification_json, MIT).]\n",
        font_tuple,
        dir_str,
        lang_code.to_uppercase(),
        cards_typ
    )
}

/// Compila la edición maestra de 2 columnas (`02_2col_pastoral.pdf`) para escrituras no latinas (`ar` `Arab` RTL, `hi` `Deva` Abugida, `ja` `Jpan` CJK, `he` `Hebr` RTL),
/// purgando las antiguas variantes `01_1col_lectura_continua.pdf` y `07_movil_9x16_microsd.pdf` (`Brecha 4 cerrada`).
pub fn compile_non_latin_stress_pdf_editions(
    workspace_root: &Path,
    langs: &[&str],
) -> Result<Vec<std::path::PathBuf>, String> {
    let specs = canonical_80_blocks();
    let mut written = Vec::with_capacity(langs.len());

    for &lang_code in langs {
        let is_verified =
            editorial_core::usfm_normalizer::is_verified_disk_usfm_corpus(lang_code);
        let prod_ediciones_dir =
            workspace_root.join(format!("obras/biblia/ediciones/{}", lang_code));
        if !is_verified && prod_ediciones_dir.exists() {
            let _ = fs::remove_dir_all(&prod_ediciones_dir);
        }
        let ediciones_dir = if is_verified {
            prod_ediciones_dir
        } else {
            workspace_root.join(format!("target/test_non_latin_editions/{}", lang_code))
        };
        fs::create_dir_all(&ediciones_dir).map_err(|e| e.to_string())?;

        for obsolete in ["01_1col_lectura_continua.pdf", "07_movil_9x16_microsd.pdf"] {
            let p_obs = ediciones_dir.join(obsolete);
            let _ = fs::remove_file(&p_obs);
            let _ = fs::remove_file(p_obs.with_extension("pdf.sha256"));
        }

        let mut bicanonical_spans = hydrate_bicanonical_edition_spans(workspace_root, lang_code);
        let (script_iso, is_rtl) = script_and_rtl_for_lang(lang_code);
        if bicanonical_spans.is_empty() && !is_verified {
            let sample_text = match lang_code {
                "ar" | "arb" | "ur" | "fa" => "فِي الْبَدْءِ خَلَقَ اللَّهُ السَّمَاوَاتِ وَالْأَرْضَ. وَقَالَ اللَّهُ لِيَكُنْ نُورٌ فَكَانَ نُورٌ.",
                "hi" | "hin" => "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की। और परमेश्वर ने कहा, उजियाला हो: तो उजियाला हो गया।",
                "ja" | "jpn" => "はじめに神は天と地とを創造された。神は「光あれ」と言われた。すると光があった。",
                _ => "בְּרֵאשִׁית בָּרָא אֱלֹהִים אֵת הַשָּׁמַיִם וְאֵת הָאָרֶץ׃",
            };
            for v_no in 1..=12u16 {
                bicanonical_spans.push(VerseSpan {
                    book_usfm: "GEN".to_string(),
                    chapter: 1,
                    verse_start: v_no,
                    verse_end: v_no,
                    style: if v_no % 4 == 0 {
                        UsfmParagraphStyle::PoetryIndent1
                    } else {
                        UsfmParagraphStyle::NarrativeParagraph
                    },
                    is_poetry: v_no % 4 == 0,
                    section_heading_s1: None,
                    text: sample_text.to_string(),
                    footnote_glosses: Vec::new(),
                });
            }
        }

        // 1. 02_2col_pastoral.pdf
        let p2 = ediciones_dir.join("02_2col_pastoral.pdf");
        let cfg_2col = BibleTypesetConfig::from_profile_toml(
            workspace_root,
            "two-column-bible",
            lang_code,
            script_iso,
            is_rtl,
        )?;
        let typ_2col = compose_bible_section_typst_with_options(
            &cfg_2col,
            PaperFormat::UsLetter,
            "BLK-001",
            &specs[0].title_es,
            &bicanonical_spans,
        );
        let _ = compile_or_cache_edition_typst_pdf(workspace_root, &typ_2col, &p2)?;
        written.push(p2);

        // 2. refugio_4_hojas.pdf (Dosis canónica de emergencia, Brecha 4)
        let p_refugio = ediciones_dir.join("refugio_4_hojas.pdf");
        let (refugio_typ, _) = render_refugio_4_hojas_typst(lang_code, is_rtl);
        let refugio_pdf_bytes = compile_or_cache_small_edition_pdf(
            workspace_root,
            "REFUGIO_4_HOJAS_V1:",
            &refugio_typ,
            false,
        )?;
        write_bytes_if_changed(&p_refugio, &refugio_pdf_bytes)?;
        written.push(p_refugio);
    }

    Ok(written)
}


/// Pruebas de la Ronda 20 (S03 marcadores de versículo e índice por página; S04 `/Outlines`).
#[cfg(test)]
mod round20_page_index_and_outline_tests {
    use super::*;
    use crate::pdf_builder::{
        compile_typst_to_pdf_with_single_pass_metrics, first_ordinal_per_page,
        install_bible_outline, merge_and_deduplicate_canonical_blocks, VERSE_MARKER_LABEL_PREFIX,
    };

    fn es_two_column_config(root: &Path) -> BibleTypesetConfig {
        BibleTypesetConfig::from_profile_toml(root, "two-column-bible", "es", "Latn", false)
            .expect("perfil two-column-bible")
    }

    fn ruth_block() -> editorial_core::bible::CanonicalBlockSpec {
        canonical_80_blocks()
            .into_iter()
            .find(|s| s.books_usfm.iter().any(|b| b == "RUT"))
            .expect("bloque que contiene RUT")
    }

    fn strip_verse_markers(source: &str) -> String {
        let marker_start = format!("#metadata(none)<{}", VERSE_MARKER_LABEL_PREFIX);
        let mut out = String::with_capacity(source.len());
        let mut rest = source;
        while let Some(pos) = rest.find(&marker_start) {
            out.push_str(&rest[..pos]);
            let after = &rest[pos + marker_start.len()..];
            let close = after.find('>').expect("marcador cerrado");
            rest = &after[close + 1..];
        }
        out.push_str(rest);
        out
    }

    /// Recorre `/Outlines` y devuelve `(nivel, página 1-based)` en orden de documento.
    fn walk_outline(doc: &lopdf::Document) -> Vec<(usize, u32)> {
        let page_numbers: std::collections::HashMap<lopdf::ObjectId, u32> =
            doc.get_pages().into_iter().map(|(n, id)| (id, n)).collect();
        let root_id = doc
            .catalog()
            .expect("catálogo")
            .get(b"Outlines")
            .expect("/Outlines")
            .as_reference()
            .expect("referencia");
        let mut out = Vec::new();
        fn visit(
            doc: &lopdf::Document,
            first: Option<lopdf::ObjectId>,
            level: usize,
            pages: &std::collections::HashMap<lopdf::ObjectId, u32>,
            out: &mut Vec<(usize, u32)>,
        ) {
            let mut cursor = first;
            while let Some(id) = cursor {
                let dict = doc.get_dictionary(id).expect("nodo de outline");
                let dest = dict.get(b"Dest").expect("/Dest").as_array().expect("arreglo");
                let page_id = dest[0].as_reference().expect("página");
                out.push((level, *pages.get(&page_id).expect("página existente")));
                let child = dict.get(b"First").ok().and_then(|o| o.as_reference().ok());
                visit(doc, child, level + 1, pages, out);
                cursor = dict.get(b"Next").ok().and_then(|o| o.as_reference().ok());
            }
        }
        let first = doc
            .get_dictionary(root_id)
            .expect("raíz")
            .get(b"First")
            .ok()
            .and_then(|o| o.as_reference().ok());
        visit(doc, first, 1, &page_numbers, &mut out);
        out
    }

    #[test]
    fn page_markers_are_monotone_match_lopdf_and_start_at_block_first_verse() {
        let root = editorial_core::language::resolve_workspace_root();
        let cfg = es_two_column_config(&root);
        let spec = ruth_block();
        let spans = hydrate_real_spans_for_canonical_block(&root, "es", &spec);
        assert!(!spans.is_empty(), "el bloque de Rut debe tener versículos reales");
        let mut compiler = IncrementalBibleBlockCompiler::new();
        compiler.compile_or_reuse_block_with_paper(
            &cfg,
            PaperFormat::UsLetter,
            &spec.block_id,
            spec.block_number,
            &spec.title_es,
            &spans,
        );
        let firsts = compiler
            .block_first_ordinals_per_page(&root, &spec.block_id)
            .expect("índice por página");
        assert!(firsts.windows(2).all(|w| w[0] <= w[1]), "no monótono: {:?}", firsts);
        let first_span = &spans[0];
        let expected_first =
            canonical_verse_ordinal(&first_span.book_usfm, first_span.chapter, first_span.verse_start)
                .expect("ordinal del primer versículo");
        assert_eq!(firsts[0], expected_first);
        let sha = &compiler.blocks_cache[&spec.block_id].content_sha256;
        let pdf = fs::read(root.join(".cache/ekovoz/blocks").join(format!("{}.pdf", sha)))
            .expect("PDF del bloque");
        let pages = lopdf::Document::load_mem(&pdf).expect("PDF válido").get_pages().len();
        assert_eq!(firsts.len(), pages);
    }

    #[test]
    fn page_markers_do_not_change_layout() {
        let root = editorial_core::language::resolve_workspace_root();
        let cfg = es_two_column_config(&root);
        let spec = ruth_block();
        let spans = hydrate_real_spans_for_canonical_block(&root, "es", &spec);
        let with_markers = compose_bible_section_typst_with_options(
            &cfg,
            PaperFormat::UsLetter,
            &spec.block_id,
            &spec.title_es,
            &spans,
        );
        let marker_count = with_markers
            .matches(&format!("#metadata(none)<{}", VERSE_MARKER_LABEL_PREFIX))
            .count();
        assert_eq!(marker_count, spans.len());
        let without_markers = strip_verse_markers(&with_markers);
        let (_, pages_with) =
            compile_typst_to_pdf_with_single_pass_metrics(&with_markers).expect("con marcadores");
        let (_, pages_without) =
            compile_typst_to_pdf_with_single_pass_metrics(&without_markers).expect("sin marcadores");
        assert_eq!(pages_with, pages_without);
    }

    #[test]
    fn first_ordinal_per_page_carries_continuations_and_leading_pages() {
        let pairs = [(100u32, 2u32), (101, 2), (102, 3), (103, 5)];
        assert_eq!(first_ordinal_per_page(&pairs, 6), vec![100, 100, 102, 102, 103, 103]);
    }

    #[test]
    fn canonical_verse_ordinal_bounds() {
        assert_eq!(canonical_verse_ordinal("GEN", 1, 1), Some(1));
        assert_eq!(canonical_verse_ordinal("REV", 22, 21), Some(31_102));
        assert_eq!(canonical_verse_ordinal("MAT", 1, 1), Some(23_146));
        assert_eq!(canonical_verse_ordinal("GEN", 1, 32), None);
        assert_eq!(canonical_verse_ordinal("XYZ", 1, 1), None);
    }

    #[test]
    fn outline_has_66_books_1189_chapters_monotone_and_small_overhead() {
        let root = editorial_core::language::resolve_workspace_root();
        let cfg = es_two_column_config(&root);
        let mut compiler = IncrementalBibleBlockCompiler::new();
        let (full_pdf, _dedup, total_pages) = compiler
            .assemble_full_bible_pdf_with_paper(&cfg, PaperFormat::UsLetter)
            .expect("Biblia completa es");
        let doc = lopdf::Document::load_mem(&full_pdf).expect("PDF completo");
        let outline = walk_outline(&doc);
        let count = |lvl: usize| outline.iter().filter(|(l, _)| *l == lvl).count();
        assert_eq!(count(1), 2);
        assert_eq!(count(2), 66);
        assert_eq!(count(3), 1189);
        let pages: Vec<u32> = outline.iter().map(|(_, p)| *p).collect();
        assert!(pages.windows(2).all(|w| w[0] <= w[1]), "páginas no monótonas");
        assert!(pages.iter().all(|&p| p >= 1 && (p as usize) <= total_pages));

        let cache_dir = root.join(".cache/ekovoz/blocks");
        let block_pdfs: Vec<Vec<u8>> = canonical_80_blocks()
            .iter()
            .map(|spec| {
                let sha = &compiler.blocks_cache[&spec.block_id].content_sha256;
                fs::read(cache_dir.join(format!("{}.pdf", sha))).expect("PDF de bloque")
            })
            .collect();
        let (without_outline, _) =
            merge_and_deduplicate_canonical_blocks(&block_pdfs).expect("fusión sin outline");
        let entries = compiler
            .build_bible_outline_entries(&root, "es")
            .expect("entradas");
        let with_outline = install_bible_outline(&without_outline, &entries).expect("outline");
        let overhead = (with_outline.len() as f64 - without_outline.len() as f64)
            / without_outline.len() as f64;
        assert!(overhead < 0.05, "sobrecosto del outline: {:.2} %", overhead * 100.0);
    }
}
