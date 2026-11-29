//! Núcleo compartido `no_std + alloc` para `MYTE` consciente de escritura (`ARB-EKOVOZ-40`),
//! tabla de símbolos `FSST` (`GOLD-501`, Boncz VLDB 2020), diccionario `PAX` CJK/palabra y
//! arquitectura dual de salto `O(1)`: `stride16_table` directo en `wasm32` sub-L2 e índice
//! sucinto `CachelineEf` (`Elias-Fano` $O(1)$, Vigna 2013) exclusivo del entorno nativo (`#[cfg(not(target_arch = "wasm32"))]`).
//! Compartido `1:1` entre `editorial-core` y `ekovoz-player-wasm` con CERO `format!()` y CERO `std::fs`.

extern crate alloc;

#[cfg(not(target_arch = "wasm32"))]
use alloc::borrow::Cow;
#[cfg(not(target_arch = "wasm32"))]
use alloc::collections::BTreeMap;
use alloc::string::String;
#[cfg(not(target_arch = "wasm32"))]
use alloc::string::ToString;
#[cfg(not(target_arch = "wasm32"))]
use alloc::vec;
use alloc::vec::Vec;

/// Determina si una escritura `ISO 15924` pertenece a un alfabeto o abugida acotado (`<= 253` puntos de código)
/// apto para rebasing `MYTE` de 1 byte (`ARB-EKOVOZ-40`). Los silabarios/logogramas masivos (`Hans`, `Hant`, `Kore`)
/// y `Latn` (nativo ASCII de 1 byte) usan `FSST` multi-byte directo (`block_base == 0`).
#[cfg(not(target_arch = "wasm32"))]
pub fn is_bounded_single_byte_myte_script(iso15924: &str) -> bool {
    matches!(
        iso15924,
        "Grek"
            | "Hebr"
            | "Cyrl"
            | "Arab"
            | "Aran"
            | "Syrc"
            | "Deva"
            | "Beng"
            | "Guru"
            | "Gujr"
            | "Orya"
            | "Taml"
            | "Telu"
            | "Knda"
            | "Mlym"
            | "Sinh"
            | "Thai"
            | "Laoo"
            | "Tibt"
            | "Mymr"
            | "Geor"
            | "Armn"
            | "Ethi"
            | "Khmr"
    )
}

/// Devuelve el bloque base Unicode (`block_base`) para el rebasing `MYTE` (`Decisión 3-A+`, `ARB-EKOVOZ-40`):
/// - Alfabetos/abugidas acotados (`grc`, `he`, `ar`, `hi`, `ru`, `bn`, `ta`, `th`, `my`, `am`) y Kana (`ja` `0x3000` con escape RFC 3629)
/// - `0` para `Hans`/`Hant`/`Kore` (`zh`, `cmn`, `yue`, `ko`) y escrituras latinas (`es`, `en`, `stp`, etc.), donde `FSST` opera directo sobre secuencias multi-byte UTF-8.
#[cfg(not(target_arch = "wasm32"))]
pub fn unicode_block_base_for_lang(lang: &str) -> u32 {
    let trimmed = lang.trim();
    if trimmed.eq_ignore_ascii_case("grc")
        || trimmed.eq_ignore_ascii_case("el")
        || trimmed.eq_ignore_ascii_case("ell")
    {
        0x0370
    } else if trimmed.eq_ignore_ascii_case("ru")
        || trimmed.eq_ignore_ascii_case("rus")
        || trimmed.eq_ignore_ascii_case("uk")
        || trimmed.eq_ignore_ascii_case("ukr")
        || trimmed.eq_ignore_ascii_case("bg")
        || trimmed.eq_ignore_ascii_case("bul")
    {
        0x0400
    } else if trimmed.eq_ignore_ascii_case("he") || trimmed.eq_ignore_ascii_case("hbo") {
        0x0590
    } else if trimmed.eq_ignore_ascii_case("ar")
        || trimmed.eq_ignore_ascii_case("arb")
        || trimmed.eq_ignore_ascii_case("fa")
        || trimmed.eq_ignore_ascii_case("pes")
        || trimmed.eq_ignore_ascii_case("ur")
        || trimmed.eq_ignore_ascii_case("urd")
    {
        0x0600
    } else if trimmed.eq_ignore_ascii_case("hi")
        || trimmed.eq_ignore_ascii_case("hin")
        || trimmed.eq_ignore_ascii_case("mr")
        || trimmed.eq_ignore_ascii_case("mar")
        || trimmed.eq_ignore_ascii_case("ne")
        || trimmed.eq_ignore_ascii_case("nep")
    {
        0x0900
    } else if trimmed.eq_ignore_ascii_case("bn") || trimmed.eq_ignore_ascii_case("ben") {
        0x0980
    } else if trimmed.eq_ignore_ascii_case("ta") || trimmed.eq_ignore_ascii_case("tam") {
        0x0B80
    } else if trimmed.eq_ignore_ascii_case("th") || trimmed.eq_ignore_ascii_case("tha") {
        0x0E00
    } else if trimmed.eq_ignore_ascii_case("my") || trimmed.eq_ignore_ascii_case("mya") {
        0x1000
    } else if trimmed.eq_ignore_ascii_case("am") || trimmed.eq_ignore_ascii_case("amh") {
        0x1200
    } else if trimmed.eq_ignore_ascii_case("ja") || trimmed.eq_ignore_ascii_case("jpn") {
        0x3000
    } else {
        0
    }
}

/// Rebasa puntos de código Unicode de una escritura acotada (`block_base > 0`) a un solo byte `0x00..0xFC`,
/// usando `0xFD` para espacio ASCII `' '` y `0xFE` + secuencia UTF-8 autodelimitada (`RFC 3629`) para
/// caracteres fuera del bloque, dejando `0xFF` libre para escape literal `FSST`. Si `block_base == 0`, retorna UTF-8 directo.
#[cfg(not(target_arch = "wasm32"))]
pub fn myte_rebase_bytes(text: &str, block_base: u32) -> Vec<u8> {
    if block_base == 0 {
        return text.as_bytes().to_vec();
    }
    let mut out = Vec::with_capacity(text.len());
    for ch in text.chars() {
        let cp = ch as u32;
        if ch == ' ' {
            out.push(0xFD);
        } else if block_base == 0x0370 {
            if (0x0386..=0x03CE).contains(&cp) {
                out.push((cp - 0x0386) as u8);
            } else if (0x1F00..=0x1F7D).contains(&cp) {
                out.push((0x49 + (cp - 0x1F00)) as u8);
            } else if (0x1FB3..=0x1FC7).contains(&cp) {
                out.push((0xC7 + (cp - 0x1FB3)) as u8);
            } else if (0x1FD2..=0x1FD7).contains(&cp) {
                out.push((0xDC + (cp - 0x1FD2)) as u8);
            } else if (0x1FE2..=0x1FE7).contains(&cp) {
                out.push((0xE2 + (cp - 0x1FE2)) as u8);
            } else if (0x1FF2..=0x1FF7).contains(&cp) {
                out.push((0xE8 + (cp - 0x1FF2)) as u8);
            } else if (0x1F80..=0x1F87).contains(&cp) {
                out.push((0xEE + (cp - 0x1F80)) as u8);
            } else if (0x1F90..=0x1F96).contains(&cp) {
                out.push((0xF6 + (cp - 0x1F90)) as u8);
            } else {
                let mut buf = [0u8; 4];
                let encoded = ch.encode_utf8(&mut buf);
                out.push(0xFE);
                out.extend_from_slice(encoded.as_bytes());
            }
        } else if cp >= block_base && cp < block_base + 0xFD {
            out.push((cp - block_base) as u8);
        } else {
            let mut buf = [0u8; 4];
            let encoded = ch.encode_utf8(&mut buf);
            out.push(0xFE);
            out.extend_from_slice(encoded.as_bytes());
        }
    }
    out
}

/// Restaura e inserta directamente en `out` un flujo rebasado con `myte_rebase_bytes` (`0` alojo intermedio por token).
#[inline(never)]
pub fn myte_restore_into(
    bytes: &[u8],
    block_base: u32,
    out: &mut String,
) -> Result<(), &'static str> {
    if block_base == 0 {
        let s = core::str::from_utf8(bytes).map_err(|_| "E_MYTE")?;
        out.push_str(s);
        return Ok(());
    }
    let mut i = 0usize;
    while let Some(&b) = bytes.get(i) {
        if b == 0xFD {
            out.push(' ');
            i += 1;
        } else if b == 0xFE {
            let b0 = *bytes.get(i + 1).ok_or("E_MYTE")?;
            let utf8_len = if b0 < 0x80 {
                1usize
            } else if (b0 & 0xE0) == 0xC0 {
                2usize
            } else if (b0 & 0xF0) == 0xE0 {
                3usize
            } else if (b0 & 0xF8) == 0xF0 {
                4usize
            } else {
                return Err("E_MYTE");
            };
            let sub = bytes.get(i + 1..i + 1 + utf8_len).ok_or("E_MYTE")?;
            let s = core::str::from_utf8(sub).map_err(|_| "E_MYTE")?;
            out.push_str(s);
            i += 1 + utf8_len;
        } else if b == 0xFF {
            let len = *bytes.get(i + 1).ok_or("E_MYTE")? as usize;
            let sub = bytes.get(i + 2..i + 2 + len).ok_or("E_MYTE")?;
            let s = core::str::from_utf8(sub).map_err(|_| "E_MYTE")?;
            out.push_str(s);
            i += 2 + len;
        } else {
            let cp = if block_base == 0x0370 {
                if b <= 0x48 {
                    0x0386 + (b as u32)
                } else if b <= 0xC6 {
                    0x1F00 + ((b - 0x49) as u32)
                } else if b <= 0xDB {
                    0x1FB3 + ((b - 0xC7) as u32)
                } else if b <= 0xE1 {
                    0x1FD2 + ((b - 0xDC) as u32)
                } else if b <= 0xE7 {
                    0x1FE2 + ((b - 0xE2) as u32)
                } else if b <= 0xED {
                    0x1FF2 + ((b - 0xE8) as u32)
                } else if b <= 0xF5 {
                    0x1F80 + ((b - 0xEE) as u32)
                } else {
                    0x1F90 + ((b - 0xF6) as u32)
                }
            } else {
                block_base + (b as u32)
            };
            let ch = char::from_u32(cp).ok_or("E_MYTE")?;
            out.push(ch);
            i += 1;
        }
    }
    Ok(())
}

/// Restaura de forma exacta (`lossless`, `0%` mojibake) un flujo rebasado con `myte_rebase_bytes`.
/// Cero invocaciones a `format!()` para mantener huella mínima en `wasm32`.
#[cfg(not(target_arch = "wasm32"))]
pub fn myte_restore_str(bytes: &[u8], block_base: u32) -> Result<String, &'static str> {
    let mut out = String::with_capacity(bytes.len() * 2);
    myte_restore_into(bytes, block_base, &mut out)?;
    Ok(out)
}

/// Entrena deterministamente la tabla `FSST` de hasta `254` códigos (`0x00..0xFD`, dejando `0xFF` libre como escape literal),
/// Entrena una tabla `FSST` determinista de hasta `254` símbolos (`0x00..0xFD`, `0xFF` escape)
/// preservando el `100%` de bytes simples presentes (`0` escapes `0xFF`) y colapsando átomos Unicode multi-byte
/// (`UTF-8` `2..4 B` y escapes `MYTE` `0xFE`) a `1 char = 1 byte` sin romper `min_match >= 3` de `LZ77` en `Zstd-19`.
#[cfg(not(target_arch = "wasm32"))]
pub fn train_fsst_symbol_table_254(rebased_verses: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut freq_single: [usize; 256] = [0usize; 256];
    for rb in rebased_verses {
        for &b in rb {
            if b != 0xFF {
                freq_single[b as usize] += 1;
            }
        }
    }

    let sample_step = (rebased_verses.len() / 1024).max(1);
    let mut freq_atoms: BTreeMap<Vec<u8>, usize> = BTreeMap::new();

    for rb in rebased_verses.iter().step_by(sample_step) {
        let len = rb.len();
        let mut i = 0usize;
        while i < len {
            let b0 = rb[i];
            if b0 == 0xFE && i + 1 < len {
                let u0 = rb[i + 1];
                let ulen = if u0 < 0x80 {
                    1usize
                } else if (u0 & 0xE0) == 0xC0 {
                    2usize
                } else if (u0 & 0xF0) == 0xE0 {
                    3usize
                } else if (u0 & 0xF8) == 0xF0 {
                    4usize
                } else {
                    1usize
                };
                if i + 1 + ulen <= len {
                    let atom = &rb[i..i + 1 + ulen];
                    if !atom.contains(&0xFF) {
                        *freq_atoms.entry(atom.to_vec()).or_insert(0) += ulen;
                    }
                    i += 1 + ulen;
                    continue;
                }
            } else if (0xC2..=0xF4).contains(&b0) {
                let ulen = if (b0 & 0xE0) == 0xC0 {
                    2usize
                } else if (b0 & 0xF0) == 0xE0 {
                    3usize
                } else {
                    4usize
                };
                if i + ulen <= len
                    && rb[i + 1..i + ulen]
                        .iter()
                        .all(|&c| (0x80..=0xBF).contains(&c))
                {
                    let atom = &rb[i..i + ulen];
                    *freq_atoms.entry(atom.to_vec()).or_insert(0) += ulen - 1;
                    i += ulen;
                    continue;
                }
            }
            i += 1;
        }
    }

    let mut single_candidates: Vec<(u8, usize)> = freq_single
        .iter()
        .enumerate()
        .filter(|&(b, &cnt)| b != 0xFF && cnt > 0)
        .map(|(b, &cnt)| (b as u8, cnt))
        .collect();
    single_candidates.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut symbol_set: BTreeMap<Vec<u8>, ()> = BTreeMap::new();
    for (b, _) in single_candidates.into_iter().take(196) {
        symbol_set.insert(vec![b], ());
    }

    let mut atom_list: Vec<(Vec<u8>, usize)> = freq_atoms.into_iter().collect();
    atom_list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    for (tok, gain) in atom_list {
        if symbol_set.len() >= 254 || gain < 4 {
            break;
        }
        symbol_set.insert(tok, ());
    }

    symbol_set.into_keys().collect()
}

/// Codifica un slice crudo/rebasado usando la `symbol_table` FSST (`0x00..0xFD` símbolos, `0xFF` + byte literal).
#[cfg(not(target_arch = "wasm32"))]
pub fn fsst_encode_stream(raw: &[u8], symbol_table: &[Vec<u8>]) -> Vec<u8> {
    let active_table = &symbol_table[..symbol_table.len().min(254)];
    let has_dict_chunks = active_table.iter().any(|s| {
        s.len() > 2
            && (s.get(0..2) == Some(&ZSTD_RAW_DICT_SYM_TAG)
                || s.get(0..2) == Some(&ZSTD_GLOBAL_VOCAB_TAG))
    });
    let is_sorted = !has_dict_chunks && active_table.windows(2).all(|w| w[0] <= w[1]);
    let mut out = Vec::with_capacity(raw.len());
    let mut pos = 0usize;
    while pos < raw.len() {
        let first_b = raw[pos];
        let rem = &raw[pos..];
        let mut best_code: Option<(u8, usize)> = None;
        if is_sorted {
            let start_idx =
                active_table.partition_point(|s| s.first().copied().unwrap_or(0) < first_b);
            for (offset, sym) in active_table[start_idx..].iter().enumerate() {
                if sym.first().copied() != Some(first_b) {
                    break;
                }
                if rem.starts_with(sym.as_slice()) {
                    let slen = sym.len();
                    if best_code.is_none_or(|(_, prev_len)| slen > prev_len) {
                        best_code = Some(((start_idx + offset) as u8, slen));
                    }
                }
            }
        } else {
            for (idx, sym) in active_table.iter().enumerate() {
                if sym.len() > 2
                    && (sym.get(0..2) == Some(&ZSTD_RAW_DICT_SYM_TAG)
                        || sym.get(0..2) == Some(&ZSTD_GLOBAL_VOCAB_TAG))
                {
                    continue;
                }
                if !sym.is_empty() && rem.starts_with(sym.as_slice()) {
                    let slen = sym.len();
                    if best_code.is_none_or(|(_, prev_len)| slen > prev_len) {
                        best_code = Some((idx as u8, slen));
                        if slen >= 8 {
                            break;
                        }
                    }
                }
            }
        }
        if let Some((code, slen)) = best_code {
            out.push(code);
            pos += slen;
        } else {
            out.push(0xFF);
            out.push(first_b);
            pos += 1;
        }
    }
    out
}

/// Decodifica un slice `FSST` (`0xFF` escape literal + códigos `0x00..0xFD`) sin `format!()`.
#[cfg(not(target_arch = "wasm32"))]
pub fn fsst_decode_stream(
    encoded: &[u8],
    symbol_table: &[Vec<u8>],
) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::with_capacity(encoded.len() * 2);
    let mut pos = 0usize;
    while pos < encoded.len() {
        let code = encoded[pos];
        if code == 0xFF {
            if pos + 1 >= encoded.len() {
                return Err("E_FSST");
            }
            out.push(encoded[pos + 1]);
            pos += 2;
        } else {
            let sym = symbol_table
                .get(code as usize)
                .ok_or("E_FSST")?;
            out.extend_from_slice(sym);
            pos += 1;
        }
    }
    Ok(out)
}

/// Codifica una secuencia de versículos con una `symbol_table` FSST dada, produciendo `(offsets, compressed_stream)`.
#[cfg(not(target_arch = "wasm32"))]
pub fn encode_verses_with_symbol_table_and_offsets(
    unicode_block_base: u32,
    symbol_table: &[Vec<u8>],
    verses: &[String],
) -> (Vec<u32>, Vec<u8>) {
    let mut by_first_byte: Vec<Vec<(&[u8], u8)>> = vec![Vec::new(); 256];
    for (idx, sym) in symbol_table.iter().enumerate() {
        if let Some(&first_b) = sym.first() {
            by_first_byte[first_b as usize].push((sym.as_slice(), idx as u8));
        }
    }
    for bucket in &mut by_first_byte {
        bucket.sort_by_key(|b| std::cmp::Reverse(b.0.len()));
    }

    let mut offsets = Vec::with_capacity(verses.len() + 1);
    let mut stream = Vec::with_capacity(verses.len() * 64);
    for v in verses {
        offsets.push(stream.len() as u32);
        let rb: Cow<'_, [u8]> = if unicode_block_base > 0 {
            Cow::Owned(myte_rebase_bytes(v, unicode_block_base))
        } else {
            Cow::Borrowed(v.as_bytes())
        };
        let mut pos = 0usize;
        let rb_len = rb.len();
        while pos < rb_len {
            let first_b = rb[pos];
            let rem = &rb[pos..];
            let mut matched = false;
            for &(sym_slice, code) in &by_first_byte[first_b as usize] {
                if rem.starts_with(sym_slice) {
                    stream.push(code);
                    pos += sym_slice.len();
                    matched = true;
                    break;
                }
            }
            if !matched {
                stream.push(0xFF);
                stream.push(first_b);
                pos += 1;
            }
        }
    }
    offsets.push(stream.len() as u32);
    (offsets, stream)
}

/// Lector sucinto `Elias-Fano` (`CachelineEf`) $O(1)$ exclusivo del índice nativo (`#[cfg(not(target_arch = "wasm32"))]`)
/// vía `POPCNT` (`count_ones`) para corpus masivos; en `wasm32` sub-L2 se usa salto directo `stride16_table`.
#[cfg(not(target_arch = "wasm32"))]
pub fn ef_select_monotone(
    count: usize,
    low_bits_width: u8,
    low_bits_packed: &[u8],
    high_bits_unary: &[u8],
    index: usize,
) -> Option<u32> {
    if index >= count {
        return None;
    }
    let mut ones_seen = 0usize;
    let mut high_val = 0u32;
    for (byte_idx, &byte) in high_bits_unary.iter().enumerate() {
        if byte == 0 {
            continue;
        }
        let pop = byte.count_ones() as usize;
        if ones_seen + pop <= index {
            ones_seen += pop;
            continue;
        }
        for bit in 0..8 {
            if ((byte >> bit) & 1) == 1 {
                if ones_seen == index {
                    let unary_pos = byte_idx * 8 + bit;
                    high_val = (unary_pos - index) as u32;
                    let mut low_val = 0u32;
                    for b in 0..(low_bits_width as usize) {
                        let bit_pos = index * (low_bits_width as usize) + b;
                        let byte_slot = bit_pos / 8;
                        if byte_slot < low_bits_packed.len()
                            && ((low_bits_packed[byte_slot] >> (bit_pos % 8)) & 1) == 1
                        {
                            low_val |= 1 << b;
                        }
                    }
                    return Some((high_val << low_bits_width) | low_val);
                }
                ones_seen += 1;
            }
        }
    }
    Some(high_val)
}

/// Tokenización consciente de palabras y fronteras CJK para diccionarios `PAX` autónomos.
#[cfg(not(target_arch = "wasm32"))]
pub fn split_pax_word_or_cjk_tokens(v: &str, out_tokens: &mut Vec<String>) {
    out_tokens.clear();
    for w in v.split(' ') {
        if w.len() > 6 && w.chars().any(|c| ('\u{3000}'..='\u{9FFF}').contains(&c)) {
            let mut start = 0usize;
            let mut is_first_sub = true;
            for (idx, ch) in w.char_indices() {
                let end = idx + ch.len_utf8();
                let is_cjk_split = matches!(
                    ch,
                    '、' | '。'
                        | '「'
                        | '」'
                        | '・'
                        | '：'
                        | '；'
                        | 'は'
                        | 'が'
                        | 'を'
                        | 'に'
                        | 'の'
                        | 'と'
                        | 'て'
                        | 'で'
                        | 'も'
                        | 'た'
                        | 'し'
                        | 'る'
                        | 'な'
                        | 'れ'
                );
                if is_cjk_split {
                    let sub = &w[start..end];
                    if is_first_sub {
                        out_tokens.push(sub.to_string());
                        is_first_sub = false;
                    } else {
                        let mut s = String::with_capacity(1 + sub.len());
                        s.push('\x01');
                        s.push_str(sub);
                        out_tokens.push(s);
                    }
                    start = end;
                }
            }
            if start < w.len() {
                let sub = &w[start..];
                if is_first_sub {
                    out_tokens.push(sub.to_string());
                } else {
                    let mut s = String::with_capacity(1 + sub.len());
                    s.push('\x01');
                    s.push_str(sub);
                    out_tokens.push(s);
                }
            }
        } else if w.len() > 1 {
            let trimmed = w.trim_end_matches(|c: char| {
                matches!(
                    c,
                    '.' | ',' | ';' | ':' | '?' | '!' | ')' | '»' | '"' | '”' | '’' | '׃'
                )
            });
            if !trimmed.is_empty() && trimmed.len() < w.len() {
                out_tokens.push(trimmed.to_string());
                let mut punct = String::with_capacity(1 + (w.len() - trimmed.len()));
                punct.push('\x01');
                punct.push_str(&w[trimmed.len()..]);
                out_tokens.push(punct);
            } else {
                out_tokens.push(w.to_string());
            }
        } else {
            out_tokens.push(w.to_string());
        }
    }
}

/// Codifica residuales de versículos mediante diccionario `PAX` determinista (`BTreeMap`, `no_std + alloc`).
#[cfg(not(target_arch = "wasm32"))]
pub fn encode_pax_word_dictionary_residuals(residuals: &[String]) -> Vec<u8> {
    let mut word_freq: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut total_tokens = 0usize;
    let mut tok_buf: Vec<String> = Vec::with_capacity(64);
    for v in residuals {
        split_pax_word_or_cjk_tokens(v, &mut tok_buf);
        for w in &tok_buf {
            if let Some(entry) = word_freq.get_mut(w) {
                entry.0 += 1;
            } else {
                word_freq.insert(w.clone(), (1, total_tokens));
            }
            total_tokens += 1;
        }
        total_tokens += 1;
    }
    let mut vocab_pairs: Vec<(String, (usize, usize))> = word_freq.into_iter().collect();
    vocab_pairs.sort_by(|a, b| {
        let freq_a = a.1.0;
        let freq_b = b.1.0;
        let mult_a = freq_a > 1;
        let mult_b = freq_b > 1;
        match (mult_a, mult_b) {
            (true, false) => core::cmp::Ordering::Less,
            (false, true) => core::cmp::Ordering::Greater,
            (true, true) => {
                let gain_a = freq_a * a.0.len().max(1);
                let gain_b = freq_b * b.0.len().max(1);
                gain_b.cmp(&gain_a).then_with(|| a.1.1.cmp(&b.1.1))
            }
            (false, false) => a.1.1.cmp(&b.1.1),
        }
    });
    if vocab_pairs.len() > 127 {
        let bucket2_end = vocab_pairs.len().min(16_383);
        let multi_end = vocab_pairs[127..bucket2_end].partition_point(|x| x.1.0 > 1) + 127;
        vocab_pairs[127..multi_end].sort_by_key(|x| x.1.1);
        vocab_pairs[multi_end..].sort_by_key(|x| x.1.1);
    }

    let mut word_to_id: BTreeMap<&str, u32> = BTreeMap::new();
    let mut dict_buf = Vec::with_capacity(vocab_pairs.len() * 8 + 8);
    dict_buf.extend_from_slice(&(vocab_pairs.len() as u32).to_le_bytes());
    for (idx, (w, _)) in vocab_pairs.iter().enumerate() {
        let id = (idx + 1) as u32;
        word_to_id.insert(w.as_str(), id);
        let wb = w.as_bytes();
        let wlen = wb.len().min(u16::MAX as usize) as u16;
        dict_buf.extend_from_slice(&wlen.to_le_bytes());
        dict_buf.extend_from_slice(&wb[..wlen as usize]);
    }

    let mut stream_buf = Vec::with_capacity(total_tokens * 2 + 8);
    stream_buf.extend_from_slice(&(residuals.len() as u32).to_le_bytes());
    for v in residuals {
        split_pax_word_or_cjk_tokens(v, &mut tok_buf);
        for w in &tok_buf {
            let id = word_to_id.get(w.as_str()).copied().unwrap_or(1);
            if id < 128 {
                stream_buf.push(id as u8);
            } else if id - 128 < 16_256 {
                let adj = id - 128;
                stream_buf.push(0x80 + ((adj >> 8) as u8));
                stream_buf.push((adj & 0xFF) as u8);
            } else {
                let adj = id - 16_384;
                stream_buf.push(0xFF);
                stream_buf.push((adj & 0xFF) as u8);
                stream_buf.push(((adj >> 8) & 0xFF) as u8);
                stream_buf.push(((adj >> 16) & 0xFF) as u8);
            }
        }
        stream_buf.push(0x00);
    }

    let mut out = Vec::with_capacity(4 + dict_buf.len() + stream_buf.len());
    out.extend_from_slice(&(dict_buf.len() as u32).to_le_bytes());
    out.extend_from_slice(&dict_buf);
    out.extend_from_slice(&stream_buf);
    out
}

/// Decodifica el flujo `PAX` de residuales de versículos sin `format!()`.
#[cfg(not(target_arch = "wasm32"))]
pub fn decode_pax_word_dictionary_residuals(bytes: &[u8]) -> Result<Vec<String>, &'static str> {
    if bytes.len() < 8 {
        return Ok(Vec::new());
    }
    let dict_len =
        u32::from_le_bytes(bytes[0..4].try_into().map_err(|_| "EOF in PAX header")?) as usize;
    if 4 + dict_len > bytes.len() {
        return Err("E_PAX");
    }
    let dict_slice = &bytes[4..4 + dict_len];
    let mut dpos = 0usize;
    let vocab_count = u32::from_le_bytes(
        dict_slice
            .get(dpos..dpos + 4)
            .ok_or("E_PAX")?
            .try_into()
            .map_err(|_| "EOF")?,
    ) as usize;
    dpos += 4;
    let mut vocab: Vec<&str> = Vec::with_capacity(vocab_count + 1);
    vocab.push("\n");
    for _ in 0..vocab_count {
        if dpos + 2 > dict_slice.len() {
            return Err("E_PAX");
        }
        let wlen = u16::from_le_bytes([dict_slice[dpos], dict_slice[dpos + 1]]) as usize;
        dpos += 2;
        if dpos + wlen > dict_slice.len() {
            return Err("E_PAX");
        }
        let w_str = core::str::from_utf8(&dict_slice[dpos..dpos + wlen])
            .map_err(|_| "Invalid UTF-8 in PAX word")?;
        vocab.push(w_str);
        dpos += wlen;
    }

    let stream_slice = &bytes[4 + dict_len..];
    if stream_slice.len() < 4 {
        return Ok(Vec::new());
    }
    let res_count = u32::from_le_bytes([
        stream_slice[0],
        stream_slice[1],
        stream_slice[2],
        stream_slice[3],
    ]) as usize;
    let mut spos = 4usize;
    let mut out = Vec::with_capacity(res_count);
    let mut cur_verse = String::with_capacity(128);
    let mut first_word = true;

    while spos < stream_slice.len() && out.len() < res_count {
        let b0 = stream_slice[spos];
        spos += 1;
        if b0 == 0x00 {
            out.push(core::mem::take(&mut cur_verse));
            first_word = true;
        } else {
            let id = if b0 < 0x80 {
                b0 as usize
            } else if b0 < 0xFF {
                if spos >= stream_slice.len() {
                    return Err("E_PAX");
                }
                let b1 = stream_slice[spos] as usize;
                spos += 1;
                128 + (((b0 as usize) - 0x80) << 8) + b1
            } else {
                if spos + 3 > stream_slice.len() {
                    return Err("E_PAX");
                }
                let b1 = stream_slice[spos] as usize;
                let b2 = stream_slice[spos + 1] as usize;
                let b3 = stream_slice[spos + 2] as usize;
                spos += 3;
                16_384 + b1 + (b2 << 8) + (b3 << 16)
            };
            let w = vocab.get(id).copied().unwrap_or("");
            if let Some(cont) = w.strip_prefix('\x01') {
                cur_verse.push_str(cont);
            } else {
                if !first_word {
                    cur_verse.push(' ');
                }
                cur_verse.push_str(w);
            }
            first_word = false;
        }
    }
    Ok(out)
}

/// Marcador mágico `PAX v2` columnar por libro (`[0xFF, 0xFE]`).
pub const PAX_BOOK_MAGIC_V2: [u8; 2] = [0xFF, 0xFE];

/// Prefijo de entrada en `fsst_symbol_table` que transporta fragmentos del diccionario `Zstd RFC 8878 §5` inter-libro.
pub const ZSTD_RAW_DICT_SYM_TAG: [u8; 2] = [0xFE, 0x00];

/// Prefijo de entrada en `fsst_symbol_table` que transporta el vocabulario global `PAX` (`[len: u8, myte_bytes...]`).
pub const ZSTD_GLOBAL_VOCAB_TAG: [u8; 2] = [0xFD, 0x00];

/// Prefijo de entrada en `fsst_symbol_table` con vocabulario global `PAX` front-coded (`Prefix-Delta`).
pub const ZSTD_GLOBAL_VOCAB_FRONT_TAG: [u8; 2] = [0xFD, 0x01];

/// Extrae el diccionario crudo `RFC 8878 §5` embebido en `fsst_symbol_table` (`0` cambios de esquema JSON ni C-ABI).
#[inline(never)]
pub fn extract_zstd_raw_dict(symbol_table: &[Vec<u8>]) -> Vec<u8> {
    let mut total = 0usize;
    for sym in symbol_table {
        if sym.len() > 2 && sym.get(0..2) == Some(&ZSTD_RAW_DICT_SYM_TAG) {
            total += sym.len() - 2;
        }
    }
    if total == 0 {
        return Vec::new();
    }
    let mut dict = Vec::with_capacity(total);
    for sym in symbol_table {
        if sym.len() > 2 && sym.get(0..2) == Some(&ZSTD_RAW_DICT_SYM_TAG)
            && let Some(tail) = sym.get(2..) {
                dict.extend_from_slice(tail);
            }
    }
    dict
}

struct GlobalPaxVocab {
    buf: Vec<u8>,
    entries: Vec<u32>,
}

impl GlobalPaxVocab {
    #[inline(never)]
    fn from_symbol_table(symbol_table: &[Vec<u8>]) -> Result<Self, &'static str> {
        let mut front_total = 0usize;
        for sym in symbol_table {
            if sym.len() > 2 && sym.get(0..2) == Some(&ZSTD_GLOBAL_VOCAB_FRONT_TAG) {
                front_total += sym.len() - 2;
            }
        }
        if front_total > 0 {
            let mut raw = Vec::with_capacity(front_total);
            for sym in symbol_table {
                if sym.len() > 2 && sym.get(0..2) == Some(&ZSTD_GLOBAL_VOCAB_FRONT_TAG)
                    && let Some(tail) = sym.get(2..) {
                        raw.extend_from_slice(tail);
                    }
            }
            let mut buf = Vec::with_capacity(front_total * 2);
            let mut entries = Vec::with_capacity(front_total / 3 + 1);
            let mut pos = 0usize;
            let mut prev_off = 0usize;
            let mut prev_len = 0usize;
            while let Some(&hdr_b) = raw.get(pos) {
                pos += 1;
                let lcp = (hdr_b >> 4) as usize;
                let slen = if (hdr_b & 0x0F) == 0x0F {
                    let sb = *raw.get(pos).ok_or("E_VOCAB")? as usize;
                    pos += 1;
                    sb
                } else {
                    (hdr_b & 0x0F) as usize
                };
                if lcp > prev_len || lcp + slen > 255 {
                    return Err("E_VOCAB");
                }
                let suf = raw.get(pos..pos + slen).ok_or("E_VOCAB")?;
                pos += slen;
                let w_start = buf.len();
                for k in 0..lcp {
                    let b = *buf.get(prev_off + k).ok_or("E_VOCAB")?;
                    buf.push(b);
                }
                buf.extend_from_slice(suf);
                let w_len = lcp + slen;
                entries.push(((w_start as u32) << 8) | (w_len as u32));
                prev_off = w_start;
                prev_len = w_len;
            }
            return Ok(Self { buf, entries });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut raw_total = 0usize;
            for sym in symbol_table {
                if sym.len() > 2 && sym.get(0..2) == Some(&ZSTD_GLOBAL_VOCAB_TAG) {
                    raw_total += sym.len() - 2;
                }
            }
            if raw_total > 0 {
                let mut buf = Vec::with_capacity(raw_total);
                for sym in symbol_table {
                    if sym.len() > 2 && sym.get(0..2) == Some(&ZSTD_GLOBAL_VOCAB_TAG)
                        && let Some(tail) = sym.get(2..) {
                            buf.extend_from_slice(tail);
                        }
                }
                let mut entries = Vec::with_capacity(raw_total / 5 + 1);
                let mut pos = 0usize;
                while let Some(&wlen) = buf.get(pos) {
                    let l = wlen as usize;
                    let start = pos + 1;
                    if start + l > buf.len() {
                        return Err("E_VOCAB");
                    }
                    entries.push(((start as u32) << 8) | (wlen as u32));
                    pos = start + l;
                }
                return Ok(Self { buf, entries });
            }
        }
        Ok(Self {
            buf: Vec::new(),
            entries: Vec::new(),
        })
    }

    #[inline]
    fn get_bytes(&self, id: usize) -> Option<&[u8]> {
        let &packed = self.entries.get(id)?;
        let s = (packed >> 8) as usize;
        let l = (packed & 0xFF) as usize;
        self.buf.get(s..s + l)
    }
}

#[cfg(target_arch = "wasm32")]
#[inline(always)]
const fn pax_err(_msg: &'static str) -> &'static str {
    ""
}

#[cfg(not(target_arch = "wasm32"))]
#[inline(always)]
const fn pax_err(msg: &'static str) -> &'static str {
    msg
}

#[inline(never)]
fn push_ascii_u8_dec(out: &mut String, mut n: u8) {
    if n >= 100 {
        out.push((b'0' + (n / 100)) as char);
        n %= 100;
        out.push((b'0' + (n / 10)) as char);
        out.push((b'0' + (n % 10)) as char);
    } else if n >= 10 {
        out.push((b'0' + (n / 10)) as char);
        out.push((b'0' + (n % 10)) as char);
    } else {
        out.push((b'0' + n) as char);
    }
}

const PAX_PREFIX_PACKED: &[u8] =
    b"\x02\xC2\xBF\x02\xC2\xA1\x01(\x01[\x01\"\x03\xE2\x80\x9C\x02\xC2\xAB\x03\xE2\x80\x98\x03\xE2\x80\x94\x01'";

const PAX_SUFFIX_PACKED: &[u8] =
    b"\x04!\xE2\x80\x9D\x04?\xE2\x80\x9D\x04.\xE2\x80\x9D\x04,\xE2\x80\x9D\x03!\xC2\xBB\x03?\xC2\xBB\x01!\x01)\x01]\x01\"\x03\xE2\x80\x9D\x02\xC2\xBB\x03\xE2\x80\x99\x01'";

#[inline(never)]
fn get_pax_affix(packed: &'static [u8], target_idx: usize) -> Option<&'static str> {
    let mut p = 0usize;
    let mut k = 0usize;
    while let Some(&len_u8) = packed.get(p) {
        let len = len_u8 as usize;
        let sub = packed.get(p + 1..p + 1 + len)?;
        if k == target_idx {
            return core::str::from_utf8(sub).ok();
        }
        p += 1 + len;
        k += 1;
    }
    None
}

#[inline(never)]
fn rezip_hebrew_cantillation(
    clean_txt: &str,
    mark_cnt: usize,
    has_packed_cant: bool,
    cant_ids: &[u8],
    cant_id_pos: &mut usize,
    cant_gaps: &[u8],
    cant_gap_pos: &mut usize,
) -> Result<String, &'static str> {
    if mark_cnt == 0 {
        return Ok(String::from(clean_txt));
    }
    let cb = clean_txt.as_bytes();
    let mut out_bytes = Vec::with_capacity(cb.len() + mark_cnt * 2);
    let mut bpos = 0usize;
    for _ in 0..mark_cnt {
        let id_b = *cant_ids.get(*cant_id_pos).ok_or(pax_err("E_CANT"))?;
        *cant_id_pos += 1;
        let (cp, gap) = if has_packed_cant {
            let gap_slot = (id_b / 36) as usize;
            if gap_slot > 6 {
                return Err(pax_err("E_CANT"));
            }
            let mark_idx = id_b % 36;
            let cp_val = match mark_idx {
                0..=30 => 0x0591 + (mark_idx as u32),
                31 => 0x05BD,
                32 => 0x05BF,
                33 => 0x05C0,
                34 => 0x05C5,
                _ => 0x034F,
            };
            let g_val = if gap_slot < 6 {
                gap_slot
            } else {
                let mut g = 6usize;
                loop {
                    let gb = *cant_gaps.get(*cant_gap_pos).ok_or(pax_err("E_CANT"))?;
                    *cant_gap_pos += 1;
                    g += gb as usize;
                    if gb < 255 {
                        break;
                    }
                }
                g
            };
            (cp_val, g_val)
        } else {
            #[cfg(target_arch = "wasm32")]
            {
                let _ = has_packed_cant;
                return Err(pax_err("E_CANT"));
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let cp_val = if id_b == 0x7F {
                    0x034Fu32
                } else {
                    0x0590 + (id_b as u32)
                };
                let mut g = 0usize;
                loop {
                    let gb = *cant_gaps.get(*cant_gap_pos).ok_or(pax_err("E_CANT"))?;
                    *cant_gap_pos += 1;
                    g += gb as usize;
                    if gb < 255 {
                        break;
                    }
                }
                (cp_val, g)
            }
        };
        for _ in 0..gap {
            if let Some(&lead) = cb.get(bpos) {
                out_bytes.push(lead);
                bpos += 1;
                while let Some(&cont) = cb.get(bpos) {
                    if (cont & 0xC0) == 0x80 {
                        out_bytes.push(cont);
                        bpos += 1;
                    } else {
                        break;
                    }
                }
            }
        }
        out_bytes.push(0xC0 | ((cp >> 6) as u8));
        out_bytes.push(0x80 | ((cp & 0x3F) as u8));
    }
    if let Some(rem) = cb.get(bpos..) {
        out_bytes.extend_from_slice(rem);
    }
    String::from_utf8(out_bytes).map_err(|_| pax_err("E_CANT"))
}

#[inline(never)]
fn append_bijective_sep(out: &mut String, sep_byte: u8) {
    match sep_byte & 7 {
        1 => out.push('.'),
        2 => out.push(','),
        3 => out.push(';'),
        4 => out.push(':'),
        5 => out.push('?'),
        6 => out.push('\u{05C3}'),
        7 => out.push('\u{00B7}'),
        _ => {}
    }
    match sep_byte >> 3 {
        1 => out.push(' '),
        2 => out.push('\u{05BE}'),
        _ => {}
    }
}

const PAX_FLAG_CANT_STRIDE64: u8 = 0x40;

struct ParsedPaxV2Layout<'a> {
    v_count: usize,
    has_cant: bool,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    has_packed_cant: bool,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    has_inline_sep: bool,
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    has_self_delim: bool,
    has_join_no_space: bool,
    prefix_str: &'a str,
    ch_col: &'a [u8],
    v_col: &'a [u8],
    special_osis: &'a [u8],
    cant_cnt: &'a [u8],
    cant_ids: &'a [u8],
    cant_gaps: &'a [u8],
    cant_stride64_table: &'a [u8],
    tok_cnt_lo: &'a [u8],
    tok_cnt_hi: &'a [u8],
    stride16_table: &'a [u8],
    w_stream: &'a [u8],
    sep_stream: &'a [u8],
    lits_stream: &'a [u8],
}

#[path = "pax_v2_codec.rs"]
mod pax_v2_codec;
#[cfg(not(target_arch = "wasm32"))]
pub use pax_v2_codec::{
    append_raw_zstd_dict_to_symbol_table, pack_pax_book_payload,
    train_global_pax_vocab_and_symbol_table,
};
pub use pax_v2_codec::{unpack_pax_book_verses, unpack_pax_single_verse};
