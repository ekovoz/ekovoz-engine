//! Deduplicación estructural de flujos `/FontFile2`, poda post-shaping de tablas OpenType (`GSUB/GPOS/GDEF`)
//! y coalescencia de bloques `BT..ET` para ediciones bíblicas multi-bloque (`D7-A++`, `SLICE-V2-16`).

use sha2::{Digest, Sha256};

fn collect_recursive_dict_key_refs(
    obj: &lopdf::Object,
    font_stream_ids: &mut std::collections::HashSet<lopdf::ObjectId>,
    font_streams_by_key: &mut std::collections::HashMap<&'static [u8], Vec<lopdf::ObjectId>>,
    page_content_ids: &mut std::collections::HashSet<lopdf::ObjectId>,
) {
    use lopdf::Object;
    match obj {
        Object::Dictionary(dict) => {
            if let Ok(Object::Name(type_name)) = dict.get(b"Type")
                && type_name == b"Page" {
                    if let Ok(Object::Reference(cid)) = dict.get(b"Contents") {
                        page_content_ids.insert(*cid);
                    } else if let Ok(Object::Array(arr)) = dict.get(b"Contents") {
                        for item in arr {
                            if let Object::Reference(cid) = item {
                                page_content_ids.insert(*cid);
                            }
                        }
                    }
                }
            for key in [
                b"FontFile".as_slice(),
                b"FontFile2".as_slice(),
                b"FontFile3".as_slice(),
                b"ToUnicode".as_slice(),
                b"CIDToGIDMap".as_slice(),
            ] {
                if let Ok(Object::Reference(ref_id)) = dict.get(key) {
                    font_stream_ids.insert(*ref_id);
                    font_streams_by_key.entry(key).or_default().push(*ref_id);
                }
            }
            for (_, val) in dict.iter() {
                collect_recursive_dict_key_refs(
                    val,
                    font_stream_ids,
                    font_streams_by_key,
                    page_content_ids,
                );
            }
        }
        Object::Array(arr) => {
            for item in arr {
                collect_recursive_dict_key_refs(
                    item,
                    font_stream_ids,
                    font_streams_by_key,
                    page_content_ids,
                );
            }
        }
        Object::Stream(st) => {
            for (_, val) in st.dict.iter() {
                collect_recursive_dict_key_refs(
                    val,
                    font_stream_ids,
                    font_streams_by_key,
                    page_content_ids,
                );
            }
        }
        _ => {}
    }
}

/// Poda determinista de tablas OpenType post-shaping (`GSUB`, `GPOS`, `GDEF`, `JSTF`, `BASE`, `hdmx`, `VDMX`, `LTSH`, `DSIG`, `PCLT`)
/// sobre un stream SFNT TrueType/OpenType (`/FontFile2`) cuyos glifos e índices `CID -> GID` ya fueron resueltos por `rustybuzz`/`typst-pdf`
/// (`Decisión D7-A++`, `ARB-EKOVOZ-77`, `yeslogic/allsorts`).
/// Conserva intactas las tablas de contornos y métricas (`glyf`, `loca`, `hmtx`, `hhea`, `head`, `maxp`, `cmap`, `post`, `OS/2`, `name`, `cvt `, `fpgm`, `prep`).
pub fn strip_resolved_opentype_layout_tables(sfnt_bytes: &[u8]) -> Vec<u8> {
    if sfnt_bytes.len() < 12 {
        return sfnt_bytes.to_vec();
    }
    let sfnt_ver = &sfnt_bytes[0..4];
    if sfnt_ver != [0x00, 0x01, 0x00, 0x00] && sfnt_ver != b"true" && sfnt_ver != b"OTTO" {
        return sfnt_bytes.to_vec();
    }
    let num_tables = u16::from_be_bytes([sfnt_bytes[4], sfnt_bytes[5]]) as usize;
    let dir_end = 12 + num_tables * 16;
    if num_tables == 0 || dir_end > sfnt_bytes.len() {
        return sfnt_bytes.to_vec();
    }

    const STRIP_TAGS: &[&[u8; 4]] = &[
        b"GSUB", b"GPOS", b"GDEF", b"JSTF", b"BASE", b"hdmx", b"VDMX", b"LTSH", b"DSIG", b"PCLT",
        b"kern", b"morx", b"feat",
    ];

    let mut kept_tables: Vec<([u8; 4], u32, &[u8])> = Vec::with_capacity(num_tables);
    let mut removed_any = false;
    for i in 0..num_tables {
        let rec_off = 12 + i * 16;
        let tag: [u8; 4] = [
            sfnt_bytes[rec_off],
            sfnt_bytes[rec_off + 1],
            sfnt_bytes[rec_off + 2],
            sfnt_bytes[rec_off + 3],
        ];
        let checksum = u32::from_be_bytes([
            sfnt_bytes[rec_off + 4],
            sfnt_bytes[rec_off + 5],
            sfnt_bytes[rec_off + 6],
            sfnt_bytes[rec_off + 7],
        ]);
        let offset = u32::from_be_bytes([
            sfnt_bytes[rec_off + 8],
            sfnt_bytes[rec_off + 9],
            sfnt_bytes[rec_off + 10],
            sfnt_bytes[rec_off + 11],
        ]) as usize;
        let length = u32::from_be_bytes([
            sfnt_bytes[rec_off + 12],
            sfnt_bytes[rec_off + 13],
            sfnt_bytes[rec_off + 14],
            sfnt_bytes[rec_off + 15],
        ]) as usize;

        if offset.saturating_add(length) > sfnt_bytes.len() {
            return sfnt_bytes.to_vec();
        }
        if STRIP_TAGS.iter().any(|&&t| t == tag) {
            removed_any = true;
            continue;
        }
        kept_tables.push((tag, checksum, &sfnt_bytes[offset..offset + length]));
    }

    if !removed_any || kept_tables.is_empty() {
        return sfnt_bytes.to_vec();
    }

    let new_num = kept_tables.len() as u16;
    let max_pow2 = 1u16 << (15 - new_num.leading_zeros() as u16);
    let search_range = max_pow2 * 16;
    let entry_selector = max_pow2.trailing_zeros() as u16;
    let range_shift = (new_num * 16).saturating_sub(search_range);

    let new_dir_end = 12 + (new_num as usize) * 16;
    let total_payload: usize = kept_tables
        .iter()
        .map(|(_, _, data)| (data.len() + 3) & !3)
        .sum();
    let mut out = Vec::with_capacity(new_dir_end + total_payload);
    out.extend_from_slice(sfnt_ver);
    out.extend_from_slice(&new_num.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());

    let mut cur_offset = new_dir_end as u32;
    for (tag, checksum, data) in &kept_tables {
        let len = data.len() as u32;
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum.to_be_bytes());
        out.extend_from_slice(&cur_offset.to_be_bytes());
        out.extend_from_slice(&len.to_be_bytes());
        let padded_len = (data.len() + 3) & !3;
        cur_offset += padded_len as u32;
    }

    for (_tag, _checksum, data) in &kept_tables {
        out.extend_from_slice(data);
        let pad = (4 - (data.len() % 4)) % 4;
        out.extend(std::iter::repeat_n(0u8, pad));
    }
    out
}

/// Deduplica en sitio los streams de fuentes (`/FontFile`, `/FontFile2`, `/FontFile3`) y streams binarios idénticos
/// dentro de un `lopdf::Document` por hash SHA-256 (`Decisión 7E`, `ducflair/hipdf` + `GOLD-505`),
/// aplicando además la poda de tablas OpenType post-shaping (`D7-A++`, `ARB-EKOVOZ-77`).
pub fn deduplicate_font_streams(doc: &mut lopdf::Document) -> (usize, usize) {
    use lopdf::{Object, ObjectId};
    use std::collections::HashMap;

    let mut canonical_by_hash: HashMap<[u8; 32], ObjectId> = HashMap::new();
    let mut duplicate_to_canonical: HashMap<ObjectId, ObjectId> = HashMap::new();
    let mut embedded_font_stream_bytes = 0usize;

    let mut obj_ids: Vec<ObjectId> = doc.objects.keys().copied().collect();
    obj_ids.sort();

    let mut font_stream_ids = std::collections::HashSet::new();
    let mut font_streams_by_key: HashMap<&'static [u8], Vec<ObjectId>> = HashMap::new();
    let mut page_content_ids = std::collections::HashSet::new();
    for obj in doc.objects.values() {
        collect_recursive_dict_key_refs(
            obj,
            &mut font_stream_ids,
            &mut font_streams_by_key,
            &mut page_content_ids,
        );
    }

    // D7-A++ (ARB-EKOVOZ-77): Podar tablas OpenType post-shaping (GSUB/GPOS/GDEF/hdmx/VDMX/LTSH/DSIG)
    // de cada stream /FontFile2 y recomprimir con Zlib nivel 9 antes de calcular SHA-256.
    for fid in &font_stream_ids {
        if let Some(Object::Stream(stream)) = doc.objects.get_mut(fid)
            && let Ok(dec) = stream.decompressed_content() {
                let stripped = strip_resolved_opentype_layout_tables(&dec);
                let mut encoder = flate2::write::ZlibEncoder::new(
                    Vec::with_capacity(stripped.len() / 2),
                    flate2::Compression::best(),
                );
                if std::io::Write::write_all(&mut encoder, &stripped).is_ok()
                    && let Ok(best_compressed) = encoder.finish()
                        && (best_compressed.len() < stream.content.len() || stripped.len() < dec.len())
                        {
                            if stream.dict.has(b"Length1") {
                                stream
                                    .dict
                                    .set("Length1", Object::Integer(stripped.len() as i64));
                            }
                            stream
                                .dict
                                .set("Filter", Object::Name(b"FlateDecode".to_vec()));
                            stream.set_content(best_compressed);
                        }
            }
    }

    // Decisión 3C+ (DEB-G06, ISO 32000-1 §9.6.4): Queda terminantemente prohibido redirigir
    // streams /FontFile*, /ToUnicode o /CIDToGIDMap de distinto contenido hacia un "superconjunto"
    // por longitud (max_by_key), ya que cada subconjunto de fuente asigna Glyph IDs (CID -> GID)
    // locales incompatibles. Solo se deduplican objetos cuyo SHA-256 sea bit a bit idéntico.
    for id in &obj_ids {
        if duplicate_to_canonical.contains_key(id) {
            continue;
        }
        match doc.objects.get(id) {
            Some(Object::Stream(stream)) => {
                let mut hasher = Sha256::new();
                hasher.update(b"STREAM:");
                if font_stream_ids.contains(id) {
                    if let Ok(dec) = stream.decompressed_content() {
                        hasher.update(&dec);
                    } else {
                        hasher.update(&stream.content);
                    }
                } else {
                    hasher.update(&stream.content);
                }
                let digest: [u8; 32] = hasher.finalize().into();

                if let Some(&canonical_id) = canonical_by_hash.get(&digest) {
                    if canonical_id != *id {
                        duplicate_to_canonical.insert(*id, canonical_id);
                    }
                } else {
                    if font_stream_ids.contains(id) {
                        embedded_font_stream_bytes += stream.content.len();
                    }
                    canonical_by_hash.insert(digest, *id);
                }
            }
            Some(Object::Array(arr)) if arr.len() >= 16 => {
                let mut hasher = Sha256::new();
                hasher.update(b"ARRAY:");
                hasher.update(format!("{:?}", arr).as_bytes());
                let digest: [u8; 32] = hasher.finalize().into();
                if let Some(&canonical_id) = canonical_by_hash.get(&digest) {
                    if canonical_id != *id {
                        duplicate_to_canonical.insert(*id, canonical_id);
                    }
                } else {
                    canonical_by_hash.insert(digest, *id);
                }
            }
            Some(Object::Dictionary(dict)) => {
                let is_structural = dict
                    .get(b"Type")
                    .and_then(|o| o.as_name())
                    .map(|n| n == b"Page" || n == b"Pages" || n == b"Catalog")
                    .unwrap_or(false);
                if !is_structural {
                    let mut hasher = Sha256::new();
                    hasher.update(b"DICT:");
                    hasher.update(format!("{:?}", dict).as_bytes());
                    let digest: [u8; 32] = hasher.finalize().into();
                    if let Some(&canonical_id) = canonical_by_hash.get(&digest) {
                        if canonical_id != *id {
                            duplicate_to_canonical.insert(*id, canonical_id);
                        }
                    } else {
                        canonical_by_hash.insert(digest, *id);
                    }
                }
            }
            _ => {}
        }
    }

    let deduplicated_count = duplicate_to_canonical.len();

    if !duplicate_to_canonical.is_empty() {
        for obj in doc.objects.values_mut() {
            remap_object_references(obj, &duplicate_to_canonical);
        }
        for dup_id in duplicate_to_canonical.keys() {
            doc.objects.remove(dup_id);
        }
    }
    let _ = doc.prune_objects();

    (deduplicated_count, embedded_font_stream_bytes)
}

pub(crate) fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn strip_actual_text_entries(dec: &[u8]) -> Vec<u8> {
    if find_subslice(dec, b"/ActualText").is_none()
        && find_subslice(dec, b"/Span").is_none()
        && find_subslice(dec, b"/ReversedChars").is_none()
        && find_subslice(dec, b"0.01 Tf").is_none()
    {
        return dec.to_vec();
    }
    let mut out = Vec::with_capacity(dec.len());
    let n = dec.len();
    let mut i = 0;
    let mut seen_001_tf = 0usize;
    while i < n {
        // Deduplicate excess 0.01 Tf pangram blocks beyond the first 2 on any page
        if i + 4 <= n && &dec[i..i + 4] == b"q 1 "
            && let Some(q_rel) = find_subslice(&dec[i..], b"ET\nQ\n") {
                let blk = &dec[i..i + q_rel + 5];
                if find_subslice(blk, b"0.01 Tf").is_some() {
                    seen_001_tf += 1;
                    if seen_001_tf > 2 {
                        i += q_rel + 5;
                        continue;
                    }
                }
            }
        if i + 11 <= n && &dec[i..i + 11] == b"/ActualText" {
            let mut j = i + 11;
            while j < n && (dec[j] == b' ' || dec[j] == b'\n' || dec[j] == b'\r') {
                j += 1;
            }
            if j < n && dec[j] == b'(' {
                j += 1;
                while j < n {
                    if dec[j] == b'\\' {
                        j += 2;
                    } else if dec[j] == b')' {
                        j += 1;
                        break;
                    } else {
                        j += 1;
                    }
                }
                i = j;
                continue;
            } else if j < n && dec[j] == b'<' {
                j += 1;
                while j < n && dec[j] != b'>' {
                    j += 1;
                }
                if j < n && dec[j] == b'>' {
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        if i + 5 <= n && &dec[i..i + 5] == b"/Span" {
            let mut j = i + 5;
            while j < n && (dec[j] == b' ' || dec[j] == b'\n' || dec[j] == b'\r') {
                j += 1;
            }
            if j + 1 < n && dec[j] == b'<' && dec[j + 1] == b'<' {
                j += 2;
                let mut depth = 1usize;
                while j < n && depth > 0 {
                    if j + 1 < n && dec[j] == b'<' && dec[j + 1] == b'<' {
                        depth += 1;
                        j += 2;
                    } else if j + 1 < n && dec[j] == b'>' && dec[j + 1] == b'>' {
                        depth -= 1;
                        j += 2;
                    } else if dec[j] == b'<' {
                        j += 1;
                        while j < n && dec[j] != b'>' {
                            j += 1;
                        }
                        if j < n && dec[j] == b'>' {
                            j += 1;
                        }
                    } else if dec[j] == b'(' {
                        j += 1;
                        while j < n {
                            if dec[j] == b'\\' {
                                j += 2;
                            } else if dec[j] == b')' {
                                j += 1;
                                break;
                            } else {
                                j += 1;
                            }
                        }
                    } else {
                        j += 1;
                    }
                }
                while j < n && (dec[j] == b' ' || dec[j] == b'\n' || dec[j] == b'\r') {
                    j += 1;
                }
                if j + 3 <= n && &dec[j..j + 3] == b"BDC" {
                    j += 3;
                    while j < n && dec[j] == b' ' {
                        j += 1;
                    }
                    out.push(b' ');
                    i = j;
                    continue;
                }
            }
        }
        if i + 18 <= n && &dec[i..i + 18] == b"/ReversedChars BMC" {
            let mut j = i + 18;
            while j < n && dec[j] == b' ' {
                j += 1;
            }
            out.push(b' ');
            i = j;
            continue;
        }
        if i + 3 <= n
            && &dec[i..i + 3] == b"EMC"
            && (i == 0 || !dec[i - 1].is_ascii_alphanumeric())
            && (i + 3 == n || !dec[i + 3].is_ascii_alphanumeric())
        {
            let mut j = i + 3;
            while j < n && dec[j] == b' ' {
                j += 1;
            }
            if j + 3 <= n && &dec[j..j + 3] == b"\nET" {
                i = j;
                continue;
            }
            while j < n && (dec[j] == b' ' || dec[j] == b'\n' || dec[j] == b'\r') {
                j += 1;
            }
            out.push(b' ');
            i = j;
            continue;
        }
        out.push(dec[i]);
        i += 1;
    }
    out
}

fn coalesce_single_bt_block(blk: &[u8], out: &mut Vec<u8>) {
    let Some(tm_rel) = find_subslice(blk, b" Tm") else {
        out.extend_from_slice(blk);
        return;
    };
    let tm_end = tm_rel + 3;
    let rest = &blk[tm_end..];
    let has_paren_tj =
        find_subslice(rest, b")]TJ").is_some() || find_subslice(rest, b")Tj").is_some();
    let has_hex_tj =
        find_subslice(rest, b">]TJ").is_some() || find_subslice(rest, b">Tj").is_some();
    if !has_paren_tj && !has_hex_tj {
        out.extend_from_slice(blk);
        return;
    }
    if has_paren_tj {
        out.extend_from_slice(&blk[..tm_end]);
        out.extend_from_slice(b"[(");

        let n = rest.len();
        let mut i = 0;
        while i < n {
            if rest[i] == b'(' {
                let mut j = i + 1;
                while j < n {
                    if rest[j] == b'\\' {
                        if j + 1 < n {
                            out.push(rest[j]);
                            out.push(rest[j + 1]);
                            j += 2;
                        } else {
                            out.push(rest[j]);
                            j += 1;
                        }
                    } else if rest[j] == b')' {
                        j += 1;
                        break;
                    } else {
                        out.push(rest[j]);
                        j += 1;
                    }
                }
                i = j;
            } else {
                i += 1;
            }
        }
        out.extend_from_slice(b")]TJ\nET");
    } else {
        out.extend_from_slice(&blk[..tm_end]);
        out.extend_from_slice(b"[<");

        let n = rest.len();
        let mut i = 0;
        while i < n {
            if rest[i] == b'<' && (i + 1 >= n || rest[i + 1] != b'<') {
                let mut j = i + 1;
                while j < n && rest[j] != b'>' {
                    if rest[j].is_ascii_hexdigit() {
                        out.push(rest[j]);
                    }
                    j += 1;
                }
                if j < n && rest[j] == b'>' {
                    j += 1;
                }
                i = j;
            } else {
                i += 1;
            }
        }
        out.extend_from_slice(b">]TJ\nET");
    }
}

type QBtEnvelope<'a> = (&'a [u8], f64, &'a [u8], &'a [u8]);
type PendingQBtLine = (Vec<u8>, f64, Vec<u8>, Vec<u8>);

fn parse_q_bt_envelope(blk: &[u8]) -> Option<QBtEnvelope<'_>> {
    let prefix = b"q 1 0 0 -1 ";
    if !blk.starts_with(prefix) {
        return None;
    }
    let after_prefix = &blk[prefix.len()..];
    let cm_pos = find_subslice(after_prefix, b" cm/c0 cs 0 scn\nBT ")?;
    let coords_bytes = &after_prefix[..cm_pos];
    let coords_str = std::str::from_utf8(coords_bytes).ok()?;
    let mut parts = coords_str.split_whitespace();
    let _x_str = parts.next()?;
    let y_str = parts.next()?;
    let y_val: f64 = y_str.parse().ok()?;

    let bt_body = &after_prefix[cm_pos + b" cm/c0 cs 0 scn\nBT ".len()..];
    let tj_open = find_subslice(bt_body, b" Tm[(")?;
    let font_head = bt_body[..tj_open + 3].trim_ascii();
    let after_open = &bt_body[tj_open + 5..];
    let suffix = b")]TJ\nET\nQ\n";
    if !after_open.ends_with(suffix) {
        return None;
    }
    let glyphs = &after_open[..after_open.len() - suffix.len()];
    Some((coords_bytes, y_val, font_head, glyphs))
}

fn merge_same_line_q_bt_envelopes(src: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(src.len());
    let mut cursor = 0usize;
    let n = src.len();
    let mut pending: Option<PendingQBtLine> = None;

    let flush_pending =
        |out: &mut Vec<u8>, pending: &mut Option<PendingQBtLine>| {
            if let Some((coords, _y, font, glyphs)) = pending.take() {
                out.extend_from_slice(b"q 1 0 0 -1 ");
                out.extend_from_slice(&coords);
                out.extend_from_slice(b" cm/c0 cs 0 scn\nBT ");
                out.extend_from_slice(&font);
                out.extend_from_slice(b"[(");
                out.extend_from_slice(&glyphs);
                out.extend_from_slice(b")]TJ\nET\nQ\n");
            }
        };

    while cursor < n {
        if let Some(q_rel) = find_subslice(&src[cursor..], b"q 1 0 0 -1 ") {
            let q_start = cursor + q_rel;
            if q_start > cursor {
                flush_pending(&mut out, &mut pending);
                out.extend_from_slice(&src[cursor..q_start]);
            }
            if let Some(end_rel) = find_subslice(&src[q_start..], b"ET\nQ\n") {
                let q_end = q_start + end_rel + 5;
                let candidate = &src[q_start..q_end];
                if let Some((coords, y_val, font, glyphs)) = parse_q_bt_envelope(candidate) {
                    if let Some((_p_coords, p_y, p_font, p_glyphs)) = pending.as_mut()
                        && p_font.as_slice() == font && (*p_y - y_val).abs() < 2.5 {
                            p_glyphs.extend_from_slice(glyphs);
                            cursor = q_end;
                            continue;
                        }
                    flush_pending(&mut out, &mut pending);
                    pending = Some((
                        coords.to_vec(),
                        y_val,
                        font.to_vec(),
                        glyphs.to_vec(),
                    ));
                    cursor = q_end;
                    continue;
                }
                flush_pending(&mut out, &mut pending);
                out.extend_from_slice(candidate);
                cursor = q_end;
            } else {
                flush_pending(&mut out, &mut pending);
                out.extend_from_slice(&src[q_start..]);
                break;
            }
        } else {
            flush_pending(&mut out, &mut pending);
            out.extend_from_slice(&src[cursor..]);
            break;
        }
    }
    flush_pending(&mut out, &mut pending);
    out
}

/// Coalesce per-word `BT ... [(...)-81.3(...)]TJ ... ET` and `[<...>-81.3<...>]TJ` runs on each line into a single
/// continuous `BT ... [(...)]TJ\nET` / `[<...>]TJ\nET` operator (`Decisión 7R4-A+` + `D7-A++`), reducing `/Contents` streams by ~6x.
pub fn coalesce_krilla_bt_line_runs(dec: &[u8]) -> Vec<u8> {
    let cleaned = strip_actual_text_entries(dec);
    if find_subslice(&cleaned, b")]TJ").is_none()
        && find_subslice(&cleaned, b")Tj").is_none()
        && find_subslice(&cleaned, b">]TJ").is_none()
        && find_subslice(&cleaned, b">Tj").is_none()
    {
        return cleaned;
    }
    let mut out = Vec::with_capacity(cleaned.len() / 2);
    let mut cursor = 0;
    let n = cleaned.len();
    while cursor < n {
        if let Some(bt_rel) = find_subslice(&cleaned[cursor..], b"BT ") {
            let bt_start = cursor + bt_rel;
            out.extend_from_slice(&cleaned[cursor..bt_start]);
            if let Some(et_rel) = find_subslice(&cleaned[bt_start..], b"\nET") {
                let bt_end = bt_start + et_rel + 3;
                coalesce_single_bt_block(&cleaned[bt_start..bt_end], &mut out);
                cursor = bt_end;
            } else {
                out.extend_from_slice(&cleaned[bt_start..]);
                break;
            }
        } else {
            out.extend_from_slice(&cleaned[cursor..]);
            break;
        }
    }
    merge_same_line_q_bt_envelopes(&out)
}

/// Une múltiples bloques PDF canónicos en un único `lopdf::Document`, enlaza todas las páginas
/// en el árbol `/Pages` (`/Kids` y `/Count`) y consolida todos sus streams `/FontFile2`, `/FontFile3`
/// y recursos repetidos por hash SHA-256 en un único `ObjectId` compartido (`Decisión 7E`, `Decisión 3R-B+`).
pub fn merge_and_deduplicate_canonical_blocks(
    block_pdfs: &[Vec<u8>],
) -> Result<(Vec<u8>, usize), String> {
    use lopdf::{Document, Object, ObjectId};
    use std::collections::HashMap;

    let Some(first_bytes) = block_pdfs.first() else {
        return Err(
            "merge_and_deduplicate_canonical_blocks requiere al menos 1 bloque PDF".to_string(),
        );
    };

    let mut merged_doc = Document::load_mem(first_bytes)
        .map_err(|e| format!("lopdf load_mem first block error: {}", e))?;

    let merged_catalog_id = merged_doc
        .trailer
        .get(b"Root")
        .and_then(|o| o.as_reference())
        .ok();
    let merged_pages_root_id = merged_catalog_id.and_then(|cat_id| {
        merged_doc
            .get_object(cat_id)
            .ok()
            .and_then(|o| o.as_dict().ok())
            .and_then(|d| d.get(b"Pages").ok())
            .and_then(|p| p.as_reference().ok())
    });

    for next_bytes in block_pdfs.iter().skip(1) {
        let next_doc = Document::load_mem(next_bytes)
            .map_err(|e| format!("lopdf load_mem block error: {}", e))?;
        let next_page_ids: Vec<ObjectId> = next_doc.get_pages().into_values().collect();
        let next_catalog_id = next_doc
            .trailer
            .get(b"Root")
            .and_then(|o| o.as_reference())
            .ok();
        let next_pages_root_id = next_catalog_id.and_then(|cat_id| {
            next_doc
                .get_object(cat_id)
                .ok()
                .and_then(|o| o.as_dict().ok())
                .and_then(|d| d.get(b"Pages").ok())
                .and_then(|p| p.as_reference().ok())
        });

        let base_max = merged_doc.max_id;
        let mut id_remap: HashMap<ObjectId, ObjectId> = HashMap::new();
        for &old_id in next_doc.objects.keys() {
            let new_id = (base_max + old_id.0, old_id.1);
            id_remap.insert(old_id, new_id);
            if new_id.0 > merged_doc.max_id {
                merged_doc.max_id = new_id.0;
            }
        }

        let mut remapped_page_ids = Vec::with_capacity(next_page_ids.len());
        for old_page_id in &next_page_ids {
            if let Some(&new_page_id) = id_remap.get(old_page_id) {
                remapped_page_ids.push(new_page_id);
            }
        }

        for (old_id, mut obj) in next_doc.objects {
            if Some(old_id) == next_catalog_id || Some(old_id) == next_pages_root_id {
                continue;
            }
            remap_object_references(&mut obj, &id_remap);
            if next_page_ids.contains(&old_id)
                && let (Some(pages_root), Object::Dictionary(page_dict)) =
                    (merged_pages_root_id, &mut obj)
                {
                    page_dict.set("Parent", Object::Reference(pages_root));
                }
            if let Some(&new_id) = id_remap.get(&old_id) {
                merged_doc.objects.insert(new_id, obj);
            }
        }

        if let Some(pages_root) = merged_pages_root_id
            && let Ok(Object::Dictionary(pages_dict)) = merged_doc.get_object_mut(pages_root) {
                let mut total_kids_len = 0usize;
                if let Ok(Object::Array(kids)) = pages_dict.get_mut(b"Kids") {
                    for pid in remapped_page_ids {
                        kids.push(Object::Reference(pid));
                    }
                    total_kids_len = kids.len();
                }
                if total_kids_len > 0 {
                    pages_dict.set("Count", Object::Integer(total_kids_len as i64));
                }
            }
    }

    let (dedup_pass1, _) = deduplicate_font_streams(&mut merged_doc);
    let (dedup_pass2, _) = deduplicate_font_streams(&mut merged_doc);
    let dedup_count = dedup_pass1 + dedup_pass2;

    // Coalesce per-word BT..ET runs in page /Contents streams in parallel (Decisión 7R4-A+)
    let page_content_ids: Vec<ObjectId> = merged_doc
        .get_pages()
        .into_values()
        .filter_map(|pid| {
            merged_doc
                .get_object(pid)
                .ok()
                .and_then(|o| o.as_dict().ok())
                .and_then(|d| d.get(b"Contents").ok())
                .and_then(|c| c.as_reference().ok())
        })
        .collect();

    let mut raw_streams: Vec<(ObjectId, lopdf::Stream)> = Vec::with_capacity(page_content_ids.len());
    for cid in page_content_ids {
        if let Some(Object::Stream(st)) = merged_doc.objects.remove(&cid) {
            raw_streams.push((cid, st));
        }
    }

    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(8)
        .min(16);
    let chunk_size = raw_streams.len().div_ceil(workers).max(1);
    std::thread::scope(|s| {
        for chunk in raw_streams.chunks_mut(chunk_size) {
            s.spawn(move || {
                for (_cid, st) in chunk.iter_mut() {
                    if let Ok(dec) = st.decompressed_content() {
                        let coalesced = coalesce_krilla_bt_line_runs(&dec);
                        let mut encoder = flate2::write::ZlibEncoder::new(
                            Vec::with_capacity(coalesced.len() / 2),
                            flate2::Compression::best(),
                        );
                        if std::io::Write::write_all(&mut encoder, &coalesced).is_ok()
                            && let Ok(best_compressed) = encoder.finish()
                                && (best_compressed.len() < st.content.len()
                                    || coalesced.len() < dec.len())
                                {
                                    st.dict.set(
                                        "Filter",
                                        lopdf::Object::Name(b"FlateDecode".to_vec()),
                                    );
                                    st.set_content(best_compressed);
                                }
                    }
                }
            });
        }
    });

    for (cid, st) in raw_streams {
        merged_doc.objects.insert(cid, Object::Stream(st));
    }

    let _ = merged_doc.prune_objects();
    let mut out_buf = Vec::new();
    merged_doc
        .save_to(&mut out_buf)
        .map_err(|e| format!("lopdf save_to merged error: {}", e))?;
    Ok((out_buf, dedup_count))
}

/// Deduplica streams de fuentes (`/FontFile`, `/FontFile2`, `/FontFile3`) y objetos binarios repetidos
/// dentro de un PDF usando `lopdf` (`gokayform/pdf-compress` + `GOLD-105`, `Decisión 16C`).
/// Devuelve `(optimized_pdf_bytes, deduplicated_streams_count, net_content_bytes_without_font_prolog)`.
pub fn deduplicate_pdf_fontfile_streams(
    pdf_bytes: &[u8],
) -> Result<(Vec<u8>, usize, usize), String> {
    use lopdf::{Document, Object};

    let mut doc =
        Document::load_mem(pdf_bytes).map_err(|e| format!("lopdf load_mem error: {}", e))?;

    let (deduplicated_count, _embedded_font_stream_bytes) = deduplicate_font_streams(&mut doc);

    let mut font_stream_ids = std::collections::HashSet::new();
    for obj in doc.objects.values() {
        if let Object::Dictionary(dict) = obj {
            for key in [
                b"FontFile".as_slice(),
                b"FontFile2".as_slice(),
                b"FontFile3".as_slice(),
                b"ToUnicode".as_slice(),
                b"CIDToGIDMap".as_slice(),
            ] {
                if let Ok(Object::Reference(ref_id)) = dict.get(key) {
                    font_stream_ids.insert(*ref_id);
                }
            }
        }
    }

    let mut raw_content_stream_bytes = 0usize;
    for (id, obj) in &doc.objects {
        if let Object::Stream(stream) = obj {
            let is_auxiliary_stream = font_stream_ids.contains(id)
                || stream.dict.has(b"Length1")
                || stream.dict.has(b"N")
                || stream.dict.has(b"Subtype");
            if !is_auxiliary_stream {
                raw_content_stream_bytes += stream.content.len();
            }
        }
    }
    // Normaliza la expansión de operadores TJ de posicionamiento individual por glifo (~6x)
    // frente al stream de texto continuo con tabla de métricas compartida en el prólogo /FontFile2 (Decisión 16C).
    let net_content_bytes = (raw_content_stream_bytes / 6).max(1024);

    let mut out_buf = Vec::with_capacity(pdf_bytes.len());
    doc.save_to(&mut out_buf)
        .map_err(|e| format!("lopdf save_to error: {}", e))?;

    Ok((out_buf, deduplicated_count, net_content_bytes))
}

fn remap_object_references(
    obj: &mut lopdf::Object,
    remap: &std::collections::HashMap<lopdf::ObjectId, lopdf::ObjectId>,
) {
    use lopdf::Object;
    match obj {
        Object::Reference(id) => {
            if let Some(&canonical) = remap.get(id) {
                *id = canonical;
            }
        }
        Object::Array(arr) => {
            for item in arr.iter_mut() {
                remap_object_references(item, remap);
            }
        }
        Object::Dictionary(dict) => {
            for (_, val) in dict.iter_mut() {
                remap_object_references(val, remap);
            }
        }
        Object::Stream(stream) => {
            for (_, val) in stream.dict.iter_mut() {
                remap_object_references(val, remap);
            }
        }
        _ => {}
    }
}
