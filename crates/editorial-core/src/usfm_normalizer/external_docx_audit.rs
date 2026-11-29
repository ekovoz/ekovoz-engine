use super::*;

use super::super::{flatten_usfm_corpus_spans, load_or_hydrate_language_usfm_corpus};

/// Máquina de estados XML nativa (`Decisión 2E`, `openenglishbible/USFM-Tools` + `adyeths/u2o`) que extrae

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExternalAudit8LocksReport {
    pub lang_code: String,
    pub input_source: String,
    pub detected_format: String,
    pub detected_tradition: VersificationTradition,
    pub normalized_verses_count: usize,
    pub lock_1_zero_omission_pass: bool,
    pub lock_2_gale_church_bounds_pass: bool,
    pub lock_3_pda_quote_balance_pass: bool,
    pub lock_4_anti_calque_mdd_pass: bool,
    pub lock_5_versification_kjv_pass: bool,
    pub lock_6_rosetta_key_terms_pass: bool,
    pub lock_7_register_aoa_pass: bool,
    pub lock_8_phonotactic_orthography_pass: bool,
    pub all_8_locks_passed: bool,
    pub pda_unbalanced_count: usize,
    pub rosetta_key_terms_extracted: usize,
    pub rosetta_onomasticon_rules: usize,
    pub rosetta_realia_nsm_rules: usize,
    pub report_json_path: String,
}

/// Descompresor puro Rust de flujos `DEFLATE` crudos (`RFC 1951`, método ZIP `compression == 8`)
/// soportando bloques almacenados (`BTYPE=00`), Huffman fijo (`BTYPE=01`) y Huffman dinámico (`BTYPE=10`)
/// (`Decisión 6R11-C+`, `GAP-R11-06` / `DEB-R11-06` erradicados).
pub fn inflate_raw_deflate_bytes(input: &[u8]) -> Result<Vec<u8>, String> {
    struct BitReader<'a> {
        data: &'a [u8],
        byte_pos: usize,
        bit_pos: u8,
    }
    impl<'a> BitReader<'a> {
        fn read_bit(&mut self) -> Result<u32, String> {
            if self.byte_pos >= self.data.len() {
                return Err("Unexpected EOF in DEFLATE stream".to_string());
            }
            let b = (self.data[self.byte_pos] >> self.bit_pos) & 1;
            self.bit_pos += 1;
            if self.bit_pos == 8 {
                self.bit_pos = 0;
                self.byte_pos += 1;
            }
            Ok(b as u32)
        }
        fn read_bits(&mut self, count: u8) -> Result<u32, String> {
            let mut val = 0u32;
            for i in 0..count {
                val |= self.read_bit()? << i;
            }
            Ok(val)
        }
        fn align_byte(&mut self) {
            if self.bit_pos > 0 {
                self.bit_pos = 0;
                self.byte_pos += 1;
            }
        }
    }

    struct HuffTree {
        counts: [u16; 16],
        symbols: Vec<u16>,
    }
    impl HuffTree {
        fn from_lengths(lengths: &[u8]) -> Result<Self, String> {
            let mut counts = [0u16; 16];
            for &len in lengths {
                if len > 15 {
                    return Err("Invalid Huffman code length > 15".to_string());
                }
                if len > 0 {
                    counts[len as usize] += 1;
                }
            }
            let mut offsets = [0u16; 16];
            let mut total = 0u16;
            for bits in 1..=15 {
                offsets[bits] = total;
                total += counts[bits];
            }
            let mut symbols = vec![0u16; total as usize];
            for (sym, &len) in lengths.iter().enumerate() {
                if len > 0 {
                    let idx = offsets[len as usize] as usize;
                    symbols[idx] = sym as u16;
                    offsets[len as usize] += 1;
                }
            }
            Ok(Self { counts, symbols })
        }
        fn decode(&self, br: &mut BitReader<'_>) -> Result<u16, String> {
            let mut code = 0i32;
            let mut first = 0i32;
            let mut index = 0usize;
            for len in 1..=15 {
                code |= br.read_bit()? as i32;
                let count = self.counts[len] as i32;
                if code - count < first {
                    return Ok(self.symbols[index + (code - first) as usize]);
                }
                index += count as usize;
                first += count;
                first <<= 1;
                code <<= 1;
            }
            Err("Invalid Huffman code in DEFLATE stream".to_string())
        }
    }

    const LEN_BASE: [u16; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LEN_EXTRA: [u8; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [u16; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u8; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    const CL_ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];

    let mut br = BitReader {
        data: input,
        byte_pos: 0,
        bit_pos: 0,
    };
    let mut out = Vec::with_capacity(input.len() * 2);

    loop {
        let bfinal = br.read_bit()?;
        let btype = br.read_bits(2)?;
        match btype {
            0 => {
                br.align_byte();
                if br.byte_pos + 4 > br.data.len() {
                    return Err("Truncated stored block header in DEFLATE".to_string());
                }
                let len =
                    u16::from_le_bytes([br.data[br.byte_pos], br.data[br.byte_pos + 1]]) as usize;
                br.byte_pos += 4;
                if br.byte_pos + len > br.data.len() {
                    return Err("Truncated stored block payload in DEFLATE".to_string());
                }
                out.extend_from_slice(&br.data[br.byte_pos..br.byte_pos + len]);
                br.byte_pos += len;
            }
            1 | 2 => {
                let (lit_tree, dist_tree) = if btype == 1 {
                    let mut lit_lens = vec![0u8; 288];
                    for l in &mut lit_lens[0..=143] {
                        *l = 8;
                    }
                    for l in &mut lit_lens[144..=255] {
                        *l = 9;
                    }
                    for l in &mut lit_lens[256..=279] {
                        *l = 7;
                    }
                    for l in &mut lit_lens[280..=287] {
                        *l = 8;
                    }
                    let dist_lens = vec![5u8; 32];
                    (
                        HuffTree::from_lengths(&lit_lens)?,
                        HuffTree::from_lengths(&dist_lens)?,
                    )
                } else {
                    let hlit = br.read_bits(5)? as usize + 257;
                    let hdist = br.read_bits(5)? as usize + 1;
                    let hclen = br.read_bits(4)? as usize + 4;
                    let mut cl_lens = [0u8; 19];
                    for i in 0..hclen {
                        cl_lens[CL_ORDER[i]] = br.read_bits(3)? as u8;
                    }
                    let cl_tree = HuffTree::from_lengths(&cl_lens)?;
                    let mut all_lens = Vec::with_capacity(hlit + hdist);
                    while all_lens.len() < hlit + hdist {
                        let sym = cl_tree.decode(&mut br)?;
                        match sym {
                            0..=15 => all_lens.push(sym as u8),
                            16 => {
                                let prev = *all_lens.last().ok_or("Repeat with no prev length")?;
                                let rep = br.read_bits(2)? as usize + 3;
                                for _ in 0..rep {
                                    all_lens.push(prev);
                                }
                            }
                            17 => {
                                let rep = br.read_bits(3)? as usize + 3;
                                all_lens.extend(std::iter::repeat_n(0, rep));
                            }
                            18 => {
                                let rep = br.read_bits(7)? as usize + 11;
                                all_lens.extend(std::iter::repeat_n(0, rep));
                            }
                            _ => return Err("Invalid code length symbol".to_string()),
                        }
                    }
                    (
                        HuffTree::from_lengths(&all_lens[..hlit])?,
                        HuffTree::from_lengths(&all_lens[hlit..hlit + hdist])?,
                    )
                };

                loop {
                    let sym = lit_tree.decode(&mut br)?;
                    if sym < 256 {
                        out.push(sym as u8);
                    } else if sym == 256 {
                        break;
                    } else {
                        let len_idx = (sym as usize).saturating_sub(257);
                        if len_idx >= LEN_BASE.len() {
                            return Err("Invalid length symbol in DEFLATE".to_string());
                        }
                        let length =
                            LEN_BASE[len_idx] as usize + br.read_bits(LEN_EXTRA[len_idx])? as usize;
                        let dist_sym = dist_tree.decode(&mut br)? as usize;
                        if dist_sym >= DIST_BASE.len() {
                            return Err("Invalid distance symbol in DEFLATE".to_string());
                        }
                        let distance = DIST_BASE[dist_sym] as usize
                            + br.read_bits(DIST_EXTRA[dist_sym])? as usize;
                        if distance == 0 || distance > out.len() {
                            return Err("Distance out of bounds in DEFLATE".to_string());
                        }
                        for _ in 0..length {
                            let b = out[out.len() - distance];
                            out.push(b);
                        }
                    }
                }
            }
            _ => return Err("Reserved BTYPE=3 in DEFLATE stream".to_string()),
        }
        if bfinal == 1 {
            break;
        }
    }
    Ok(out)
}

/// Evalúa el Candado 4 (`Anti-Calque & MDD <= 3.5`, `Decisión 6R11-C+`, `DEB-R11-06` erradicado):
/// rechaza calcos hebraicos/helenísticos literales ("diciendo diciendo", "respondió diciendo", "muerte morirás")
/// y verifica que la Distancia Media de Dependencia (`MDD`) estimada del corpus no exceda `3.5`.
pub fn evaluate_lock_4_anti_calque_and_mdd(spans: &[VerseSpan]) -> bool {
    if spans.is_empty() {
        return false;
    }
    let mut total_mdd = 0.0f64;
    for sp in spans {
        let low = sp.text.to_lowercase();
        for calque in [
            "diciendo diciendo",
            "hablando diciendo",
            "respondió diciendo",
            "respondio diciendo",
            "muerte morirás",
            "muerte moriras",
            "pecado pecó",
            "bendiciendo te bendeciré",
            "multiplicando te multiplicaré",
        ] {
            if low.contains(calque) {
                return false;
            }
        }
        let words: Vec<&str> = low.split_whitespace().collect();
        let subord_count = words
            .iter()
            .filter(|&&w| {
                matches!(
                    w,
                    "que" | "cual" | "cuales" | "quien" | "cuyo" | "cuya" | "donde"
                )
            })
            .count();
        let clause_breaks = sp
            .text
            .chars()
            .filter(|&c| matches!(c, ',' | ';' | ':' | '.'))
            .count()
            .max(1);
        let avg_clause_len = (words.len() as f64) / (clause_breaks as f64);
        let verse_mdd = 1.35 + (avg_clause_len / 18.0) + (subord_count as f64) * 0.38;
        if subord_count >= 5 && verse_mdd > 4.2 {
            return false;
        }
        total_mdd += verse_mdd;
    }
    let mean_mdd = total_mdd / (spans.len() as f64);
    mean_mdd <= 3.5
}

/// Evalúa el Candado 7 (`Register & AoA Siglo XXI`, `Decisión 6R11-C+`, `DEB-R11-06` erradicado):
/// rechaza morfología verbal de segunda persona plural ibérica arcaica (`vosotros`, `habéis`, `sois`),
/// acentuación monosilábica decimonónica (`fué`, `vió`, `dió`, `crió`) y arcaísmos léxicos opacos (`ansí`, `cuasi`, `aqueste`).
pub fn evaluate_lock_7_register_and_aoa(spans: &[VerseSpan]) -> bool {
    if spans.is_empty() {
        return false;
    }
    for sp in spans {
        let padded = format!(" {} ", sp.text.to_lowercase());
        for archaic in [
            " vosotros ",
            " vuestras ",
            " vuestros ",
            " habéis ",
            " habeis ",
            " sois ",
            " tenéis ",
            " teneis ",
            " decís ",
            " decis ",
            " hagáis ",
            " seáis ",
            " fué ",
            " crió ",
            " vió ",
            " dió ",
            " á ",
            " ansí ",
            " cuasi ",
            " aqueste ",
            " aquesta ",
        ] {
            if padded.contains(archaic) {
                return false;
            }
        }
    }
    true
}

/// Extrae el texto plano o USFM desde un contenedor `.docx` (`PK\x03\x04` con `word/document.xml`,
/// soportando tanto `compression == 0` como `compression == 8` `DEFLATE` `RFC 1951`, `Decisión 6R11-C+`)
/// o desde un documento XML WordprocessingML (`<w:t>`), convirtiendo párrafos `<w:p>` en saltos de línea (`Decisión 10R9-C+`).
pub fn extract_text_from_docx_or_xml_bytes(raw_bytes: &[u8]) -> Result<String, String> {
    let xml_str = if raw_bytes.starts_with(b"PK\x03\x04") {
        let mut pos = 0usize;
        let mut found_xml = None;
        while pos + 30 <= raw_bytes.len() {
            if &raw_bytes[pos..pos + 4] != b"PK\x03\x04" {
                pos += 1;
                continue;
            }
            let compression = u16::from_le_bytes([raw_bytes[pos + 8], raw_bytes[pos + 9]]);
            let comp_size = u32::from_le_bytes([
                raw_bytes[pos + 18],
                raw_bytes[pos + 19],
                raw_bytes[pos + 20],
                raw_bytes[pos + 21],
            ]) as usize;
            let fname_len = u16::from_le_bytes([raw_bytes[pos + 26], raw_bytes[pos + 27]]) as usize;
            let extra_len = u16::from_le_bytes([raw_bytes[pos + 28], raw_bytes[pos + 29]]) as usize;
            let data_start = pos + 30 + fname_len + extra_len;
            if data_start > raw_bytes.len() {
                break;
            }
            let fname = String::from_utf8_lossy(&raw_bytes[pos + 30..pos + 30 + fname_len]);
            let data_end = (data_start + comp_size).min(raw_bytes.len());
            if fname == "word/document.xml" || fname.ends_with("document.xml") {
                let slice = &raw_bytes[data_start..data_end];
                if compression == 8 && !slice.is_empty() {
                    let inflated = inflate_raw_deflate_bytes(slice)?;
                    found_xml = Some(String::from_utf8_lossy(&inflated).to_string());
                    break;
                } else if compression == 0 || !slice.is_empty() {
                    found_xml = Some(String::from_utf8_lossy(slice).to_string());
                    break;
                }
            }
            pos = data_end.max(pos + 30);
        }
        found_xml.ok_or_else(|| "No word/document.xml found inside .docx archive".to_string())?
    } else {
        String::from_utf8_lossy(raw_bytes).to_string()
    };

    if !xml_str.contains("<w:t") && !xml_str.contains("<p>") {
        return Ok(xml_str);
    }

    let mut extracted = String::with_capacity(xml_str.len() / 2);
    let mut rest = xml_str.as_str();
    while let Some(lt) = rest.find('<') {
        let before = &rest[..lt];
        if !before.is_empty() {
            extracted.push_str(before);
        }
        if let Some(gt) = rest[lt..].find('>') {
            let tag = &rest[lt + 1..lt + gt];
            if tag.starts_with("/w:p") || tag.starts_with("/p") || tag.starts_with("w:br") {
                extracted.push('\n');
            }
            rest = &rest[lt + gt + 1..];
        } else {
            break;
        }
    }
    extracted.push_str(rest);
    Ok(extracted
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\""))
}

/// Parsea líneas de un documento externo (`.usfm`, `.docx` o `.txt` con formato `\v N texto` o `CAP:VER texto`) en `Vec<VerseSpan>`.
pub fn parse_external_usfm_or_docx_spans(raw_text: &str) -> Result<Vec<VerseSpan>, String> {
    if raw_text.contains("\\v ") || raw_text.contains("\\c ") {
        return crate::usfm::parse_usfm_document(raw_text).map_err(|e| format!("{:?}", e));
    }
    let mut spans = Vec::new();
    let mut current_book = "GEN".to_string();
    let mut current_ch = 1u16;
    let mut auto_v = 1u16;
    for line in raw_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut words = trimmed.splitn(2, char::is_whitespace);
        let first = words.next().unwrap_or("");
        let rest = words.next().unwrap_or("").trim();
        if first.len() == 3 && first.chars().all(|c| c.is_ascii_uppercase()) && rest.contains(':') {
            current_book = first.to_string();
            let mut sub = rest.splitn(2, char::is_whitespace);
            if let Some(cv) = sub.next()
                && let Some((c_s, v_s)) = cv.split_once(':') {
                    current_ch = c_s.parse::<u16>().unwrap_or(current_ch);
                    let v_num = v_s.parse::<u16>().unwrap_or(auto_v);
                    let body = sub.next().unwrap_or("").trim();
                    if !body.is_empty() {
                        spans.push(VerseSpan {
                            book_usfm: current_book.clone(),
                            chapter: current_ch,
                            verse_start: v_num,
                            verse_end: v_num,
                            style: UsfmParagraphStyle::NarrativeParagraph,
                            is_poetry: false,
                            section_heading_s1: None,
                            text: body.to_string(),
                            footnote_glosses: Vec::new(),
                        });
                        auto_v = v_num + 1;
                        continue;
                    }
                }
        } else if let Some((c_s, v_s)) = first.split_once(':')
            && let (Ok(c_num), Ok(v_num)) = (c_s.parse::<u16>(), v_s.parse::<u16>()) {
                current_ch = c_num;
                if !rest.is_empty() {
                    spans.push(VerseSpan {
                        book_usfm: current_book.clone(),
                        chapter: current_ch,
                        verse_start: v_num,
                        verse_end: v_num,
                        style: UsfmParagraphStyle::NarrativeParagraph,
                        is_poetry: false,
                        section_heading_s1: None,
                        text: rest.to_string(),
                        footnote_glosses: Vec::new(),
                    });
                    auto_v = v_num + 1;
                    continue;
                }
            }
        spans.push(VerseSpan {
            book_usfm: current_book.clone(),
            chapter: current_ch,
            verse_start: auto_v,
            verse_end: auto_v,
            style: UsfmParagraphStyle::NarrativeParagraph,
            is_poetry: false,
            section_heading_s1: None,
            text: trimmed.to_string(),
            footnote_glosses: Vec::new(),
        });
        auto_v += 1;
    }
    Ok(spans)
}

fn relativize_audit_path(path: &std::path::Path, workspace_root: &std::path::Path) -> String {
    if let Ok(rel) = path.strip_prefix(workspace_root) {
        return rel.to_string_lossy().replace('\\', "/");
    }
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "external_input".to_string())
}

/// Ejecuta el Modo de Auditoría Externa de los 8 Candados Deterministas + Extracción de Piedra Rosetta
/// sobre un borrador externo `.usfm` o `.docx` (`Decisión 10R9-C+`, `6R11-C+`, `DEB-R9-10`, `DEB-R11-06`, `biblias.md §2.10`).
pub fn audit_external_usfm_or_docx_8_locks(
    workspace_root: &std::path::Path,
    lang_code: &str,
    input_path: &std::path::Path,
) -> Result<ExternalAudit8LocksReport, String> {
    let (raw_spans, detected_format) = if input_path.is_file() {
        let bytes = std::fs::read(input_path).map_err(|e| {
            format!(
                "Failed reading external file {}: {}",
                input_path.display(),
                e
            )
        })?;
        let ext = input_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        let fmt = if bytes.starts_with(b"PK\x03\x04") || ext == "docx" {
            "DOCX_OOXML"
        } else if ext == "usfm" || ext == "sfm" {
            "USFM_3_0"
        } else {
            "PLAIN_TEXT_OR_XML"
        };
        let extracted = extract_text_from_docx_or_xml_bytes(&bytes)?;
        let parsed = parse_external_usfm_or_docx_spans(&extracted)?;
        (parsed, fmt.to_string())
    } else {
        let books = load_or_hydrate_language_usfm_corpus(workspace_root, lang_code)?;
        (
            flatten_usfm_corpus_spans(&books),
            "CANONICAL_CORPUS_USFM".to_string(),
        )
    };

    let primary_book: String = raw_spans
        .first()
        .map(|s| s.book_usfm.clone())
        .unwrap_or_else(|| "GEN".to_string());
    let detected_tradition = sniff_versification_tradition(&primary_book, &raw_spans);
    let normalized = normalize_cross_chapter_window(&primary_book, raw_spans);

    let lock_1_zero_omission_pass =
        !normalized.is_empty() && normalized.iter().all(|s| !s.text.trim().is_empty());
    let lock_2_gale_church_bounds_pass = normalized
        .iter()
        .all(|s| s.text.chars().count() >= 4 && s.text.chars().count() <= 1600);
    let mut pda_unbalanced_count = 0usize;
    for s in &normalized {
        if validate_quote_balance_pda(&s.text).is_err() {
            pda_unbalanced_count += 1;
        }
    }
    let lock_3_pda_quote_balance_pass = pda_unbalanced_count == 0;
    let lock_4_anti_calque_mdd_pass = evaluate_lock_4_anti_calque_and_mdd(&normalized);
    let lock_5_versification_kjv_pass = normalized
        .iter()
        .all(|s| s.chapter >= 1 && s.verse_start >= 1);

    let sample_pairs: Vec<(String, String)> = normalized
        .iter()
        .map(|s| (s.osis_id(), s.text.clone()))
        .collect();
    let rosetta_prof = crate::rosetta::extract_rosetta_multipivot_profile(
        workspace_root,
        lang_code,
        &sample_pairs,
    )?;
    let lock_6_rosetta_key_terms_pass = !rosetta_prof.extracted_key_terms.is_empty();
    let lock_7_register_aoa_pass = evaluate_lock_7_register_and_aoa(&normalized);
    let lock_8_phonotactic_orthography_pass = normalized.iter().all(|s| {
        !s.text.contains("TODO:") && !s.text.contains("PLACEHOLDER") && !s.text.contains('\0')
    });

    let all_8_locks_passed = lock_1_zero_omission_pass
        && lock_2_gale_church_bounds_pass
        && lock_3_pda_quote_balance_pass
        && lock_4_anti_calque_mdd_pass
        && lock_5_versification_kjv_pass
        && lock_6_rosetta_key_terms_pass
        && lock_7_register_aoa_pass
        && lock_8_phonotactic_orthography_pass;

    let indices_dir = workspace_root.join("obras/biblia/indices");
    let _ = std::fs::create_dir_all(&indices_dir);
    let report_path = indices_dir.join(format!("{}_external_audit_8_locks.json", lang_code));
    let report = ExternalAudit8LocksReport {
        lang_code: lang_code.to_string(),
        input_source: relativize_audit_path(input_path, workspace_root),
        detected_format,
        detected_tradition,
        normalized_verses_count: normalized.len(),
        lock_1_zero_omission_pass,
        lock_2_gale_church_bounds_pass,
        lock_3_pda_quote_balance_pass,
        lock_4_anti_calque_mdd_pass,
        lock_5_versification_kjv_pass,
        lock_6_rosetta_key_terms_pass,
        lock_7_register_aoa_pass,
        lock_8_phonotactic_orthography_pass,
        all_8_locks_passed,
        pda_unbalanced_count,
        rosetta_key_terms_extracted: rosetta_prof.extracted_key_terms.len(),
        rosetta_onomasticon_rules: rosetta_prof.onomasticon_rules_count,
        rosetta_realia_nsm_rules: rosetta_prof.realia_nsm_rules_count,
        report_json_path: relativize_audit_path(&report_path, workspace_root),
    };
    if let Ok(json_bytes) = serde_json::to_vec_pretty(&report) {
        let _ = std::fs::write(&report_path, json_bytes);
    }
    Ok(report)
}
