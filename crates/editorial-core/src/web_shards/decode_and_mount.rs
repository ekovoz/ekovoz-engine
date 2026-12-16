use super::*;

#[cfg(test)]
use std::path::PathBuf;

/// Decodifica y verifica `Ed25519` + `schema_crc32` de un capítulo individual dentro de `matrix_tier0.ekpack`.
pub fn decode_matrix_chapter_from_ekpack(
    ekpack_bytes: &[u8],
    book_usfm: &str,
    chapter: u16,
) -> Result<Value, String> {
    let preamble = EkpackPreamble32::from_bytes(ekpack_bytes)?;
    let f0_start = preamble.frame0_offset as usize;
    let f0_end = f0_start + (preamble.frame0_byte_len as usize);
    if ekpack_bytes.len() < f0_end || preamble.frame0_byte_len < 4 {
        return Err("Truncated matrix_tier0.ekpack Frame 0".to_string());
    }
    let actual_f0_len =
        u32::from_le_bytes(ekpack_bytes[f0_start..f0_start + 4].try_into().unwrap()) as usize;
    if actual_f0_len == 0 || 4 + actual_f0_len > preamble.frame0_byte_len as usize {
        return Err("Invalid matrix_tier0.ekpack Frame 0 inner length".to_string());
    }
    let hdr_raw = zstd::decode_all(std::io::Cursor::new(
        &ekpack_bytes[f0_start + 4..f0_start + 4 + actual_f0_len],
    ))
    .map_err(|e| format!("Failed decoding matrix_tier0 Frame 0: {}", e))?;
    let hdr: Value = serde_json::from_slice(&hdr_raw).map_err(|e| e.to_string())?;

    let pk_hex = hdr["ed25519_public_key_hex"].as_str().unwrap_or_default();
    let sig_hex = hdr["ed25519_signature_hex"].as_str().unwrap_or_default();
    let content_hex = hdr["content_digest_sha256_hex"].as_str().unwrap_or_default();
    let merkle_hex = hdr["merkle_root_sha256_hex"].as_str().unwrap_or_default();
    let frame_dir_hex = hdr["frame_dir_sha256_hex"].as_str().unwrap_or_default();
    let frame_hashes_b64 = hdr["frame_hashes_b64"].as_str().unwrap_or_default();
    if pk_hex.len() != 64 || sig_hex.len() != 128 {
        return Err("Invalid Ed25519 hex lengths in matrix_tier0 Frame 0".to_string());
    }
    if !pk_hex.eq_ignore_ascii_case(&crate::pack::sovereign_ekpack_ed25519_public_key_hex()) {
        return Err(
            "SecurityError: matrix_tier0.ekpack public key mismatch against pinned sovereign key"
                .to_string(),
        );
    }
    if frame_dir_hex.len() != 64 || frame_hashes_b64.is_empty() {
        return Err(
            "SecurityError: matrix_tier0.ekpack missing frame_dir_sha256_hex or frame_hashes_b64"
                .to_string(),
        );
    }
    let raw_frame_hashes = crate::pack::compact_b64::b64_decode(frame_hashes_b64)
        .map_err(|e| format!("Invalid frame_hashes_b64 in matrix_tier0 Frame 0: {}", e))?;
    if raw_frame_hashes.is_empty() || raw_frame_hashes.len() % 32 != 0 {
        return Err("Invalid raw_frame_hashes byte length in matrix_tier0 Frame 0".to_string());
    }
    let mut pk = [0u8; 32];
    for i in 0..32 {
        pk[i] = u8::from_str_radix(&pk_hex[i * 2..i * 2 + 2], 16).map_err(|e| e.to_string())?;
    }
    let mut sig = [0u8; 64];
    for i in 0..64 {
        sig[i] = u8::from_str_radix(&sig_hex[i * 2..i * 2 + 2], 16).map_err(|e| e.to_string())?;
    }
    let sign_msg = format!(
        "{}:{}:{}:{}",
        MATRIX_TIER0_SIGN_PREFIX, content_hex, merkle_hex, frame_dir_hex
    );
    if !Signer::verify_signature(&pk, sign_msg.as_bytes(), &sig) {
        return Err("SecurityError: matrix_tier0.ekpack Ed25519 verification failed".to_string());
    }

    let df_check = hdr["dict_frame"]
        .as_array()
        .ok_or_else(|| "Missing dict_frame in matrix_tier0 header".to_string())?;
    let rf_check = hdr["realia_frame"]
        .as_array()
        .ok_or_else(|| "Missing realia_frame in matrix_tier0 header".to_string())?;
    let books = hdr["books"]
        .as_array()
        .ok_or_else(|| "Missing books directory in matrix_tier0 Frame 0".to_string())?;
    let win_ranges_obj = hdr["win_ranges"]
        .as_object()
        .ok_or_else(|| "Missing win_ranges directory in matrix_tier0 Frame 0".to_string())?;
    let dict_fidx = df_check
        .get(3)
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "Missing dict_frame frame_idx in matrix_tier0 Frame 0".to_string())?;
    let realia_fidx = rf_check
        .get(3)
        .and_then(|v| v.as_u64())
        .ok_or_else(|| "Missing realia_frame frame_idx in matrix_tier0 Frame 0".to_string())?;
    let mut expected_dir = Sha256::new();
    expected_dir.update(&raw_frame_hashes);
    expected_dir.update(b"\n");
    expected_dir.update(format!("D:{}|R:{}\n", dict_fidx, realia_fidx).as_bytes());
    for row in books {
        let bk = row.get(0).and_then(|v| v.as_str()).unwrap_or_default();
        let fidx = row
            .get(4)
            .and_then(|v| v.as_u64())
            .ok_or_else(|| format!("Missing frame_idx for book {} in matrix_tier0", bk))?;
        expected_dir.update(format!("B:{}:{}\n", bk, fidx).as_bytes());
    }
    let sorted_win_keys: BTreeMap<&str, &Vec<Value>> = win_ranges_obj
        .iter()
        .filter_map(|(k, v)| v.as_array().map(|a| (k.as_str(), a)))
        .collect();
    for (book_key, wins) in sorted_win_keys {
        for w in wins {
            let cf = w.get(0).and_then(|v| v.as_u64()).unwrap_or(0);
            let cl = w.get(1).and_then(|v| v.as_u64()).unwrap_or(0);
            let fidx = w
                .get(4)
                .and_then(|v| v.as_u64())
                .ok_or_else(|| format!("Missing win_ranges frame_idx for {}", book_key))?;
            expected_dir.update(format!("W:{}:{}:{}:{}\n", book_key, cf, cl, fidx).as_bytes());
        }
    }
    if !format!("{:x}", expected_dir.finalize()).eq_ignore_ascii_case(frame_dir_hex) {
        return Err(
            "SecurityError: matrix_tier0.ekpack Frame 0 directory digest mismatch".to_string(),
        );
    }

    let frame_count = raw_frame_hashes.len() / 32;
    let verify_frame_sha256 = |idx_opt: Option<u64>, slice: &[u8], label: &str| -> Result<(), String> {
        let idx = idx_opt
            .map(|n| n as usize)
            .ok_or_else(|| format!("SecurityError: missing matrix_tier0 frame index for {}", label))?;
        if idx >= frame_count {
            return Err(format!(
                "SecurityError: out-of-range matrix_tier0 frame index {} for {}",
                idx, label
            ));
        }
        let expected = &raw_frame_hashes[idx * 32..(idx + 1) * 32];
        if Sha256::digest(slice).as_slice() != expected {
            return Err(format!(
                "SecurityError: matrix_tier0 frame SHA-256 mismatch for {}",
                label
            ));
        }
        Ok(())
    };

    let b_entry = books
        .iter()
        .find(|row| {
            row[0]
                .as_str()
                .is_some_and(|b| b.eq_ignore_ascii_case(book_usfm))
        })
        .ok_or_else(|| format!("Book {} not found in matrix_tier0.ekpack", book_usfm))?;
    let book_start_off = b_entry[1].as_u64().unwrap_or(0) as usize;
    let b_key_upper = book_usfm.to_ascii_uppercase();
    let (off, blen, chap_fidx) = if let Some(wins) = hdr["win_ranges"]
        .as_object()
        .and_then(|m| m.get(&b_key_upper))
        .and_then(|v| v.as_array())
    {
        let mut prefix_sum = 0usize;
        let mut found = None;
        for w in wins {
            let cf = w[0].as_u64().unwrap_or(0) as u16;
            let cl = w[1].as_u64().unwrap_or(0) as u16;
            let wlen = w[2].as_u64().unwrap_or(0) as usize;
            let woff = w
                .get(3)
                .and_then(|v| v.as_u64())
                .map(|x| x as usize)
                .unwrap_or(book_start_off + prefix_sum);
            let wfidx = w.get(4).and_then(|v| v.as_u64());
            if chapter >= cf && chapter <= cl {
                found = Some((woff, wlen, wfidx));
                break;
            }
            prefix_sum = woff.saturating_sub(book_start_off) + wlen;
        }
        found.ok_or_else(|| {
            format!(
                "Chapter {}:{} out of bounds in win_ranges",
                book_usfm, chapter
            )
        })?
    } else {
        (
            book_start_off,
            b_entry[2].as_u64().unwrap_or(0) as usize,
            b_entry.get(4).and_then(|v| v.as_u64()),
        )
    };
    if off + blen > ekpack_bytes.len() || blen == 0 {
        return Err("Book/window byte range out of bounds in matrix_tier0.ekpack".to_string());
    }
    verify_frame_sha256(chap_fidx, &ekpack_bytes[off..off + blen], "chapter_frame")?;
    let b_raw = zstd::decode_all(std::io::Cursor::new(&ekpack_bytes[off..off + blen]))
        .map_err(|e| format!("Failed decoding matrix book frame: {}", e))?;
    let b_val: Value = serde_json::from_slice(&b_raw).map_err(|e| e.to_string())?;
    let ch_entry = b_val[1]
        .as_array()
        .and_then(|arr| {
            arr.iter().find(|c| {
                c[0].as_u64() == Some(chapter as u64)
                    && c.get(3)
                        .and_then(|v| v.as_str())
                        .is_none_or(|bk| bk.eq_ignore_ascii_case(book_usfm))
            })
        })
        .ok_or_else(|| {
            format!(
                "Chapter {}:{} not found in matrix_tier0.ekpack",
                book_usfm, chapter
            )
        })?;
    let b_code = ch_entry
        .get(3)
        .and_then(|v| v.as_str())
        .or_else(|| b_val[0].as_str())
        .unwrap_or(book_usfm);

    let df = hdr["dict_frame"]
        .as_array()
        .ok_or_else(|| "Missing dict_frame in matrix_tier0 header".to_string())?;
    let d_off = df.first().and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let d_len = df.get(1).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    if d_off + d_len > ekpack_bytes.len() || d_len == 0 {
        return Err("dict_frame byte range out of bounds in matrix_tier0.ekpack".to_string());
    }
    verify_frame_sha256(
        df.get(3).and_then(|v| v.as_u64()),
        &ekpack_bytes[d_off..d_off + d_len],
        "dict_frame",
    )?;
    let dict_raw = zstd::decode_all(std::io::Cursor::new(&ekpack_bytes[d_off..d_off + d_len]))
        .map_err(|e| format!("Failed decoding matrix_tier0 dict_frame: {}", e))?;
    let dict_val: Value = serde_json::from_slice(&dict_raw).map_err(|e| e.to_string())?;

    let closed_pool = dict_val["closed_strings"]
        .as_array()
        .ok_or_else(|| "Missing closed_strings in matrix_tier0 v4 dict_frame".to_string())?;
    let book_strings = b_val[2]
        .as_array()
        .ok_or_else(|| "Missing book_strings in matrix_tier0 v4 book frame".to_string())?;
    let book_lexemes = b_val[3]
        .as_array()
        .ok_or_else(|| "Missing book_lexemes in matrix_tier0 v4 book frame".to_string())?;
    let book_realia_obj = &b_val[4];
    let book_prags = b_val[5].as_array();

    let get_closed = |idx: usize| -> String {
        closed_pool
            .get(idx)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    };
    let get_local = |idx: usize| -> String {
        book_strings
            .get(idx)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string()
    };

    let book_num_u8 = ch_entry
        .get(4)
        .and_then(|v| v.as_u64())
        .or_else(|| b_val.get(6).and_then(|v| v.as_u64()))
        .map(|n| n as u8)
        .or_else(|| {
            books
                .iter()
                .position(|r| r[0].as_str().is_some_and(|b| b.eq_ignore_ascii_case(b_code)))
                .map(|idx| (idx + 1) as u8)
        })
        .unwrap_or(1);
    let mac_bc = format!("{:02}{:03}", book_num_u8, chapter);

    let idx_rows = ch_entry[1]
        .as_array()
        .ok_or_else(|| "Missing idx_rows in matrix_tier0 chapter array".to_string())?;
    let mut hydrated_rows = Vec::with_capacity(idx_rows.len());
    let is_columnar_soa = ch_entry
        .as_array()
        .is_some_and(|a| a.len() >= 12 && idx_rows.first().is_none_or(|v| v.is_number()));

    if is_columnar_soa {
        let w_deltas = ch_entry[3].as_array();
        let l_surfs = ch_entry[4].as_array();
        let lex_ids = ch_entry[5].as_array();
        let g_06s = ch_entry[6].as_array();
        let l_10s = ch_entry[7].as_array();
        let g_11s = ch_entry[8].as_array();
        let l_12s = ch_entry[9].as_array();
        let l_13s = ch_entry[10].as_array();
        let l_14s = ch_entry[11].as_array();
        let col_u = |arr: Option<&Vec<Value>>, idx: usize| -> usize {
            arr.and_then(|a| a.get(idx))
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as usize
        };
        let mut cur_v: i64 = 1;
        let mut cur_w: i64 = 1;
        for (i, vd_val) in idx_rows.iter().enumerate() {
            let vd = vd_val.as_i64().unwrap_or(0);
            let wd = w_deltas
                .and_then(|a| a.get(i))
                .and_then(|v| v.as_i64())
                .unwrap_or(1);
            if i == 0 {
                cur_v = vd;
                cur_w = wd;
            } else if vd != 0 {
                cur_v += vd;
                cur_w = wd;
            } else {
                cur_w += wd;
            }
            let v_num = cur_v.max(1) as u64;
            let word_pos = cur_w.max(1) as u64;
            let mac_bcv = format!("{:02}{:03}{:03}", book_num_u8, chapter, v_num);
            let l_surf = col_u(l_surfs, i);
            let lex_id = col_u(lex_ids, i);
            let g_06 = col_u(g_06s, i);
            let l_10 = col_u(l_10s, i);
            let g_11 = col_u(g_11s, i);
            let l_12 = col_u(l_12s, i);
            let l_13 = col_u(l_13s, i);
            let l_14 = col_u(l_14s, i);

            let lt = book_lexemes.get(lex_id).and_then(|v| v.as_array());
            let l_at = |k: usize| -> usize {
                lt.and_then(|a| a.get(k))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize
            };
            let c07_full = get_local(l_at(3))
                .replace("~C:", "CONCEPTICON:")
                .replace("~S:", "SDBH:")
                .replace("~L:", "LN:");
            let c10_exp = get_local(l_10).replace('^', &mac_bcv).replace('%', &mac_bc);
            let c10_full = if let Some(sfx) = c10_exp.strip_prefix('~') {
                format!("{}.{}.{}.{}", b_code, chapter, v_num, sfx)
            } else {
                c10_exp
            };
            let c12_full = get_local(l_12)
                .replace('^', &mac_bcv)
                .replace('%', &mac_bc)
                .replace("~E:", "EVID:")
                .replace("~F:", "REF:");
            let c13_full = get_local(l_13)
                .replace('^', &mac_bcv)
                .replace('%', &mac_bc)
                .replace("~P:", "PRIM:")
                .replace("~F:", "REF:");
            let c14_full = get_local(l_14)
                .replace("~U", "UNIVERSAL_TRANSPARENT:NONE")
                .replace("~R:", "REALIA_GLOSS_REQUIRED:")
                .replace("~M:", "METROLOGY_GLOSS_REQUIRED:")
                .replace("~V:", "VOICE:");

            hydrated_rows.push(json!([
                v_num,
                get_local(l_surf),
                get_local(l_at(0)),
                get_local(l_at(2)),
                get_closed(g_06),
                c07_full,
                get_local(l_at(4)),
                get_local(l_at(5)),
                c10_full,
                get_closed(g_11),
                c12_full,
                c13_full,
                c14_full,
                word_pos,
                get_local(l_at(1)),
            ]));
        }
    } else {
        for (fallback_idx, r) in idx_rows.iter().enumerate() {
            let v_num = r[0].as_u64().unwrap_or(1);
            let mac_bcv = format!("{:02}{:03}{:03}", book_num_u8, chapter, v_num);
            let word_pos = r[1].as_u64().unwrap_or((fallback_idx + 1) as u64);
            let l_surf = r[2].as_u64().unwrap_or(0) as usize;
            let lex_id = r[3].as_u64().unwrap_or(0) as usize;
            let lt = book_lexemes.get(lex_id).and_then(|v| v.as_array());
            let l_at = |k: usize| -> usize {
                lt.and_then(|a| a.get(k))
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize
            };
            let (g_06, l_10, g_11, l_12, l_13, l_14) = if let Some(prags) = book_prags {
                let pid = r[4].as_u64().unwrap_or(0) as usize;
                let pt = prags.get(pid).and_then(|v| v.as_array());
                let p_len = pt.map(|a| a.len()).unwrap_or(0);
                let p_at = |k: usize| -> usize {
                    pt.and_then(|a| a.get(k))
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as usize
                };
                if p_len >= 6 {
                    (p_at(0), p_at(1), p_at(2), p_at(3), p_at(4), p_at(5))
                } else {
                    (p_at(0), p_at(1), p_at(2), p_at(3), l_at(6), p_at(4))
                }
            } else {
                (
                    r[4].as_u64().unwrap_or(0) as usize,
                    r[5].as_u64().unwrap_or(0) as usize,
                    r[6].as_u64().unwrap_or(0) as usize,
                    r[7].as_u64().unwrap_or(0) as usize,
                    l_at(6),
                    r[8].as_u64().unwrap_or(0) as usize,
                )
            };

            let c07_full = get_local(l_at(3))
                .replace("~C:", "CONCEPTICON:")
                .replace("~S:", "SDBH:")
                .replace("~L:", "LN:");
            let c10_exp = get_local(l_10).replace('^', &mac_bcv).replace('%', &mac_bc);
            let c10_full = if let Some(sfx) = c10_exp.strip_prefix('~') {
                format!("{}.{}.{}.{}", b_code, chapter, v_num, sfx)
            } else {
                c10_exp
            };
            let c12_full = get_local(l_12)
                .replace('^', &mac_bcv)
                .replace('%', &mac_bc)
                .replace("~E:", "EVID:")
                .replace("~F:", "REF:");
            let c13_full = get_local(l_13)
                .replace('^', &mac_bcv)
                .replace('%', &mac_bc)
                .replace("~P:", "PRIM:")
                .replace("~F:", "REF:");
            let c14_full = get_local(l_14)
                .replace("~U", "UNIVERSAL_TRANSPARENT:NONE")
                .replace("~R:", "REALIA_GLOSS_REQUIRED:")
                .replace("~M:", "METROLOGY_GLOSS_REQUIRED:")
                .replace("~V:", "VOICE:");
            hydrated_rows.push(json!([
                v_num,
                get_local(l_surf),
                get_local(l_at(0)),
                get_local(l_at(2)),
                get_closed(g_06),
                c07_full,
                get_local(l_at(4)),
                get_local(l_at(5)),
                c10_full,
                get_closed(g_11),
                c12_full,
                c13_full,
                c14_full,
                word_pos,
                get_local(l_at(1)),
            ]));
        }
    }

    let shared_realia_val: Option<Value> = if let Some(rf) = hdr["realia_frame"].as_array() {
        let r_off = rf.first().and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let r_len = rf.get(1).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        if r_len > 0 && r_off + r_len <= ekpack_bytes.len() {
            verify_frame_sha256(
                rf.get(3).and_then(|v| v.as_u64()),
                &ekpack_bytes[r_off..r_off + r_len],
                "realia_frame",
            )?;
            zstd::decode_all(std::io::Cursor::new(&ekpack_bytes[r_off..r_off + r_len]))
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
        } else {
            None
        }
    } else {
        None
    };
    let realia_lookup = shared_realia_val.as_ref().unwrap_or(book_realia_obj);

    let mut realia: Vec<Value> = Vec::new();
    if let Some(strongs_arr) = ch_entry[2].as_array() {
        for sc in strongs_arr {
            if let Some(code) = sc.as_str()
                && let Some(entries) = realia_lookup[code].as_array()
            {
                realia.extend(entries.iter().cloned());
            }
        }
    }

    Ok(json!({
        "book": b_code,
        "chapter": chapter,
        "schema_crc32": hdr["schema_crc32"].as_u64().unwrap_or(MATRIX_TIER0_SCHEMA_CRC32 as u64),
        "columns": MATRIX_ROW_COLUMNS,
        "col_descriptors": hdr["col_descriptors"],
        "rows": hydrated_rows,
        "realia": realia,
        "attribution": hdr["attribution"].as_str().unwrap_or(MATRIX_ATTRIBUTION),
    }))
}

pub const UNIFIED_PACKS_MOUNT_DIR: &str = "packs";
pub const UNIFIED_PACKS_SIGN_PREFIX: &str = "EKOVOZ_SAME_ORIGIN_PACKS_MOUNT_V1";

/// Ruteo canónico `Same-Origin` (`D1-V2G`): toda lengua viva o clásica resuelve a `packs/<lang>.ekpack`
/// sin dispersión `FNV-1a % 7` ni subdominios inexistentes (`packs-01..07`).
pub fn route_iso639_to_packs_mount(iso_code: &str) -> String {
    let clean = iso_code.trim();
    format!("{}/{}.ekpack", UNIFIED_PACKS_MOUNT_DIR, clean)
}

/// Materializa el montaje unificado `Same-Origin` `packs/` (`packs/<lang>.ekpack` + `packs/packs_manifest.json`)
/// firmado criptográficamente con `Ed25519` (`D1-V2G`, eliminando `DEBRIS-V2G-02a`).
pub fn materialize_unified_same_origin_packs_mount(
    workspace_root: &Path,
    out_packs_dir: &Path,
) -> Result<WebShardReport, String> {
    materialize_unified_same_origin_packs_mount_with_policy(
        workspace_root,
        out_packs_dir,
        crate::signature::SigningKeyPolicy::ReleaseRequired,
    )
}

pub fn materialize_unified_same_origin_packs_mount_with_policy(
    workspace_root: &Path,
    out_packs_dir: &Path,
    key_policy: crate::signature::SigningKeyPolicy,
) -> Result<WebShardReport, String> {
    fs::create_dir_all(out_packs_dir).map_err(|e| e.to_string())?;
    let resolved = crate::signature::resolve_ekpack_signing_key(key_policy)?;
    let pk_hex = resolved
        .keypair
        .pk
        .as_ref()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>();

    let mut report = WebShardReport::default();
    let mut entries: Vec<Value> = Vec::new();
    let mut routes: BTreeMap<String, Value> = BTreeMap::new();

    // Sincronizar cualquier semilla `.ekpack` presente en `web/data/packs` hacia `out_packs_dir` si aún no existe allí
    let seed_packs_dir = workspace_root.join("web/data/packs");
    if seed_packs_dir.is_dir() {
        let mut seed_files: Vec<_> = fs::read_dir(&seed_packs_dir)
            .map_err(|e| format!("No se pudo leer {}: {}", seed_packs_dir.display(), e))?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("ekpack"))
            .collect();
        seed_files.sort();
        for seed_path in seed_files {
            let fname = seed_path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string();
            if fname == "matrix_tier0.ekpack" || fname == "es-1909.ekpack" {
                continue;
            }
            let dst_path = out_packs_dir.join(&fname);
            if out_packs_dir != seed_packs_dir {
                let raw = fs::read(&seed_path)
                    .map_err(|e| format!("Error leyendo {}: {}", seed_path.display(), e))?;
                write_atomic(&dst_path, &raw)?;
            }
        }
    }

    let mut pack_files: Vec<_> = fs::read_dir(out_packs_dir)
        .map_err(|e| format!("No se pudo leer {}: {}", out_packs_dir.display(), e))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("ekpack"))
        .collect();
    pack_files.sort();

    for pack_path in pack_files {
        let file_name = pack_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        if file_name == "matrix_tier0.ekpack" {
            continue;
        }
        let lang_stem = pack_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        let raw_bytes = fs::read(&pack_path)
            .map_err(|e| format!("Error leyendo {}: {}", pack_path.display(), e))?;
        let mut hasher = Sha256::new();
        hasher.update(&raw_bytes);
        let sha256_hex = format!("{:x}", hasher.finalize());
        let rel_url = route_iso639_to_packs_mount(&lang_stem);

        report.files_written += 1;
        report.bytes_written += raw_bytes.len() as u64;
        report.verses_or_rows += 1;

        routes.insert(
            lang_stem.clone(),
            json!({
                "mount": UNIFIED_PACKS_MOUNT_DIR,
                "url": rel_url,
                "origin_url": format!("https://ekovoz.github.io/{}", rel_url),
                "bytes": raw_bytes.len(),
                "sha256": sha256_hex,
            }),
        );
        entries.push(json!({
            "lang": lang_stem,
            "file": file_name,
            "url": rel_url,
            "bytes": raw_bytes.len(),
            "sha256": sha256_hex,
        }));
    }

    let entries_bytes = serde_json::to_vec(&entries).map_err(|e| e.to_string())?;
    let mut digest = Sha256::new();
    digest.update(&entries_bytes);
    let entries_sha256 = format!("{:x}", digest.finalize());
    let msg = format!("{}:{}:{}", UNIFIED_PACKS_SIGN_PREFIX, UNIFIED_PACKS_MOUNT_DIR, entries_sha256);
    let sig = Signer::sign_payload(&resolved.keypair, msg.as_bytes());
    let sig_hex = sig.as_ref().iter().map(|b| format!("{:02x}", b)).collect::<String>();

    let manifest_doc = json!({
        "schema": "ekovoz.same_origin_packs_manifest.v1",
        "mount": UNIFIED_PACKS_MOUNT_DIR,
        "pack_mounts": [
            {
                "id": "same_origin_packs",
                "base_url": "packs",
                "origin_url": "https://ekovoz.github.io/packs",
                "priority": 1
            },
            {
                "id": "embedded_seeds",
                "base_url": "data/packs",
                "origin_url": "https://ekovoz.github.io/data/packs",
                "priority": 2
            }
        ],
        "pack_count": entries.len(),
        "packs": entries,
        "routes": routes,
        "entries_sha256": entries_sha256,
        "ed25519_public_key_hex": pk_hex,
        "ed25519_signature_hex": sig_hex,
    });
    let manifest_bytes = serde_json::to_vec_pretty(&manifest_doc).map_err(|e| e.to_string())?;
    write_atomic(&out_packs_dir.join("packs_manifest.json"), &manifest_bytes)?;
    report.files_written += 1;
    report.bytes_written += manifest_bytes.len() as u64;

    Ok(report)
}

/// Mide la transferencia fría `HTTP 206 Range` exacta (`Preamble32 + Frame0 + dict_frame + BookFrame`)
/// para abrir cualquier libro de `matrix_tier0.ekpack` v4 (`D3-V2F`).
pub fn measure_cold_http206_bytes_for_book(raw: &[u8], book_code: &str) -> Result<usize, String> {
    let pre = EkpackPreamble32::from_bytes(raw)?;
    let f0_start = pre.frame0_offset as usize;
    if raw.len() < f0_start + 4 {
        return Err("matrix_tier0.ekpack truncado en Frame 0".to_string());
    }
    let actual_f0 =
        u32::from_le_bytes(raw[f0_start..f0_start + 4].try_into().map_err(|_| "f0 len")?) as usize;
    let hdr_raw = zstd::decode_all(&raw[f0_start + 4..f0_start + 4 + actual_f0])
        .map_err(|e| format!("zstd Frame 0: {e}"))?;
    let hdr: Value = serde_json::from_slice(&hdr_raw).map_err(|e| format!("json Frame 0: {e}"))?;
    let dict_len = hdr["dict_frame"][1]
        .as_u64()
        .ok_or_else(|| "matrix_tier0.ekpack no es v4 de dos niveles (falta dict_frame)".to_string())?
        as usize;
    let b_len = hdr["books"]
        .as_array()
        .ok_or_else(|| "falta books en Frame 0".to_string())?
        .iter()
        .find(|r| r[0].as_str() == Some(book_code))
        .ok_or_else(|| format!("libro {book_code} ausente en Frame 0"))?[2]
        .as_u64()
        .ok_or_else(|| format!("longitud inválida para {book_code}"))? as usize;
    Ok(EkpackPreamble32::SIZE + (pre.frame0_byte_len as usize) + dict_len + b_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root")
            .to_path_buf()
    }

    struct HermeticTempDir(PathBuf);

    impl std::ops::Deref for HermeticTempDir {
        type Target = Path;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl Drop for HermeticTempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn test_out_dir(name: &str) -> HermeticTempDir {
        let dir = std::env::temp_dir().join(format!(
            "ekovoz_web_shards_tests_{}_{}",
            name,
            std::process::id()
        ));
        let _fresh = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create hermetic temp dir");
        HermeticTempDir(dir)
    }

    fn read_json(path: &Path) -> Value {
        let raw = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {}", path.display(), e));
        serde_json::from_str(&raw).expect("JSON válido")
    }

    #[test]
    #[ignore = "heavy: 300dpi/corpus stress — run with cargo test --release -- --ignored"]
    fn test_v2f_d3_matrix_tier0_ekpack_two_tier_cold_http206_under_95kb_and_15_field_bijective_rows()
    {
        let out_dir = test_out_dir("matrix_v4_two_tier");
        let pack_path = out_dir.join("matrix_tier0.ekpack");
        let rep = emit_matrix_tier0_ekpack(&workspace_root(), &pack_path).expect("emit matrix v4");
        assert!(rep.verses_or_rows >= 444_000);
        let raw = fs::read(&pack_path).expect("read matrix_tier0.ekpack");
        let pre = EkpackPreamble32::from_bytes(&raw).unwrap();
        let f0_start = pre.frame0_offset as usize;
        let actual_f0 =
            u32::from_le_bytes(raw[f0_start..f0_start + 4].try_into().unwrap()) as usize;
        let hdr_raw = zstd::decode_all(&raw[f0_start + 4..f0_start + 4 + actual_f0]).unwrap();
        let hdr: Value = serde_json::from_slice(&hdr_raw).unwrap();
        assert_eq!(
            hdr["schema_crc32"].as_u64(),
            Some(MATRIX_TIER0_SCHEMA_CRC32 as u64)
        );
        assert_eq!(hdr["col_descriptors"].as_array().unwrap().len(), 15);

        let dict_len = hdr["dict_frame"][1].as_u64().unwrap() as usize;
        assert!(
            dict_len <= 28_000,
            "Tier-1 closed grammatical dict_frame must be <= 28 KB, got {} B",
            dict_len
        );
        for bk in ["ROM", "MAT", "MRK", "JHN"] {
            let b_len = hdr["books"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r[0].as_str() == Some(bk))
                .unwrap()[2]
                .as_u64()
                .unwrap() as usize;
            let cold_bytes =
                EkpackPreamble32::SIZE + (pre.frame0_byte_len as usize) + dict_len + b_len;
            assert!(
                cold_bytes < MAX_COLD_HTTP206_MATRIX_BYTES,
                "Cold HTTP 206 bytes for {} must be < 95 KB, got {} B",
                bk,
                cold_bytes
            );
        }

        let mat1 = decode_matrix_chapter_from_ekpack(&raw, "MAT", 1).unwrap();
        assert_eq!(mat1["rows"][0][1].as_str(), Some("Βίβλος"));
        assert_eq!(mat1["rows"][0][3].as_str(), Some("G0976"));
        assert_eq!(mat1["rows"][0][13].as_u64(), Some(1));
        assert!(!mat1["rows"][0][14].as_str().unwrap_or_default().is_empty());

        let gen1 = decode_matrix_chapter_from_ekpack(&raw, "GEN", 1).unwrap();
        let gen1_w1_surf = gen1["rows"][0][1].as_str().unwrap_or_default();
        let gen1_w1_strong = gen1["rows"][0][3].as_str().unwrap_or_default();
        assert!(gen1_w1_surf.contains('/'), "GEN 1:1#1 surface: {gen1_w1_surf}");
        assert!(gen1_w1_strong.contains("H9003") && gen1_w1_strong.contains("H7225"));
    }

    #[test]
    fn normalize_strong_code_pads_and_rejects() {
        assert_eq!(normalize_strong_code("H09003").as_deref(), Some("H9003"));
        assert_eq!(normalize_strong_code("g3972").as_deref(), Some("G3972"));
        assert_eq!(normalize_strong_code("H853").as_deref(), Some("H0853"));
        assert_eq!(normalize_strong_code("∅"), None);
        assert_eq!(normalize_strong_code(""), None);
    }

    #[test]
    fn unified_same_origin_packs_mount_materializes_signed_manifest_zero_fnv1a_shards() {
        assert_eq!(route_iso639_to_packs_mount("es"), "packs/es.ekpack");
        assert_eq!(route_iso639_to_packs_mount("ar"), "packs/ar.ekpack");
        assert_eq!(route_iso639_to_packs_mount("zh-Hans"), "packs/zh-Hans.ekpack");

        let root = workspace_root();
        let seed_dir = root.join("web/data/packs");
        let seed_before: Vec<String> = if seed_dir.is_dir() {
            let mut v: Vec<String> = fs::read_dir(&seed_dir)
                .unwrap()
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            v.sort();
            v
        } else {
            Vec::new()
        };

        let out = test_out_dir("unified_same_origin_packs");
        assert!(
            !out.starts_with(&root),
            "SLICE-HRV-EKO-04: test_out_dir must stay isolated in OS temp, got {}",
            out.display()
        );
        let rep = materialize_unified_same_origin_packs_mount_with_policy(
            &root,
            &out,
            crate::signature::SigningKeyPolicy::EphemeralDevOnly,
        )
        .expect("materialize unified same-origin packs");
        let seed_after: Vec<String> = if seed_dir.is_dir() {
            let mut v: Vec<String> = fs::read_dir(&seed_dir)
                .unwrap()
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().to_string())
                .collect();
            v.sort();
            v
        } else {
            Vec::new()
        };
        assert_eq!(
            seed_before, seed_after,
            "SLICE-HRV-EKO-04: web/data/packs must not be mutated during unit test"
        );
        assert!(rep.files_written >= 2);
        let manifest = read_json(&out.join("packs_manifest.json"));
        assert_eq!(
            manifest["schema"].as_str(),
            Some("ekovoz.same_origin_packs_manifest.v1")
        );
        assert_eq!(manifest["mount"].as_str(), Some(UNIFIED_PACKS_MOUNT_DIR));
        assert_eq!(
            manifest["pack_mounts"].as_array().map(|a| a.len()),
            Some(2)
        );
        assert_eq!(
            manifest["ed25519_public_key_hex"]
                .as_str()
                .map(|s| s.len()),
            Some(64)
        );
        assert_eq!(
            manifest["ed25519_signature_hex"]
                .as_str()
                .map(|s| s.len()),
            Some(128)
        );
    }
}
