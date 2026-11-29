//! Inyector SFNT de tablas `OS/2` y `cmap` Format 4 sobre subconjuntos tipográficos PDF (`SLICE-EKO-V2K-02`, `D12-V2K+`).
//!
//! Extraído limpiamente desde `pdf_builder.rs` (`C2`, `∂(C)=0`) preservando el comportamiento exacto
//! para encabezados Web `/F3` Bold en `subsetter`.

use std::collections::BTreeMap;

pub(crate) fn sfnt_table_checksum(data: &[u8]) -> u32 {
    let mut sum: u32 = 0;
    let (chunks, rem) = data.as_chunks::<4>();
    for &c in chunks {
        sum = sum.wrapping_add(u32::from_be_bytes(c));
    }
    if !rem.is_empty() {
        let mut tail = [0u8; 4];
        tail[..rem.len()].copy_from_slice(rem);
        sum = sum.wrapping_add(u32::from_be_bytes(tail));
    }
    sum
}

pub(crate) fn extract_sfnt_table<'a>(sfnt: &'a [u8], target_tag: &[u8; 4]) -> Option<&'a [u8]> {
    if sfnt.len() < 12 {
        return None;
    }
    let num_tables = u16::from_be_bytes([sfnt[4], sfnt[5]]) as usize;
    if sfnt.len() < 12 + num_tables * 16 {
        return None;
    }
    for i in 0..num_tables {
        let rec = 12 + i * 16;
        if &sfnt[rec..rec + 4] == target_tag {
            let off =
                u32::from_be_bytes([sfnt[rec + 8], sfnt[rec + 9], sfnt[rec + 10], sfnt[rec + 11]])
                    as usize;
            let len = u32::from_be_bytes([
                sfnt[rec + 12],
                sfnt[rec + 13],
                sfnt[rec + 14],
                sfnt[rec + 15],
            ]) as usize;
            if off + len <= sfnt.len() {
                return Some(&sfnt[off..off + len]);
            }
        }
    }
    None
}

pub(crate) fn build_format4_cmap_table(pairs: &BTreeMap<u16, u16>) -> Vec<u8> {
    let mut segments: Vec<(u16, u16, i16)> = Vec::new();
    for (&cp, &gid) in pairs {
        let delta = gid.wrapping_sub(cp) as i16;
        if let Some(last) = segments.last_mut()
            && cp == last.1.saturating_add(1)
            && delta == last.2
        {
            last.1 = cp;
        } else {
            segments.push((cp, cp, delta));
        }
    }
    segments.push((0xFFFF, 0xFFFF, 1));

    let seg_count = segments.len() as u16;
    let seg_count_x2 = seg_count * 2;
    let entry_selector = seg_count.ilog2() as u16;
    let search_range = 2 * (1u16 << entry_selector);
    let range_shift = seg_count_x2 - search_range;
    let subtable_len = (16 + 8 * segments.len()) as u16;

    let mut out = Vec::with_capacity(20 + subtable_len as usize);
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&2u16.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&3u16.to_be_bytes());
    out.extend_from_slice(&20u32.to_be_bytes());
    out.extend_from_slice(&3u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&20u32.to_be_bytes());

    out.extend_from_slice(&4u16.to_be_bytes());
    out.extend_from_slice(&subtable_len.to_be_bytes());
    out.extend_from_slice(&0u16.to_be_bytes());
    out.extend_from_slice(&seg_count_x2.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());
    for &(_, end_c, _) in &segments {
        out.extend_from_slice(&end_c.to_be_bytes());
    }
    out.extend_from_slice(&0u16.to_be_bytes());
    for &(start_c, _, _) in &segments {
        out.extend_from_slice(&start_c.to_be_bytes());
    }
    for &(_, _, delta) in &segments {
        out.extend_from_slice(&delta.to_be_bytes());
    }
    for _ in &segments {
        out.extend_from_slice(&0u16.to_be_bytes());
    }
    out
}

pub(crate) fn inject_os2_and_format4_cmap_into_subset_sfnt(
    orig_sfnt: &[u8],
    subset_sfnt: &[u8],
    cmap_pairs: &BTreeMap<u16, u16>,
) -> Result<Vec<u8>, String> {
    if subset_sfnt.len() < 12 {
        return Err("Invalid subset SFNT header".to_string());
    }
    let sfnt_ver = [
        subset_sfnt[0],
        subset_sfnt[1],
        subset_sfnt[2],
        subset_sfnt[3],
    ];
    let num_tables = u16::from_be_bytes([subset_sfnt[4], subset_sfnt[5]]) as usize;
    let mut tables: BTreeMap<[u8; 4], Vec<u8>> = BTreeMap::new();
    for i in 0..num_tables {
        let rec = 12 + i * 16;
        let tag = [
            subset_sfnt[rec],
            subset_sfnt[rec + 1],
            subset_sfnt[rec + 2],
            subset_sfnt[rec + 3],
        ];
        let off = u32::from_be_bytes([
            subset_sfnt[rec + 8],
            subset_sfnt[rec + 9],
            subset_sfnt[rec + 10],
            subset_sfnt[rec + 11],
        ]) as usize;
        let len = u32::from_be_bytes([
            subset_sfnt[rec + 12],
            subset_sfnt[rec + 13],
            subset_sfnt[rec + 14],
            subset_sfnt[rec + 15],
        ]) as usize;
        if off + len <= subset_sfnt.len() {
            tables.insert(tag, subset_sfnt[off..off + len].to_vec());
        }
    }
    if !tables.contains_key(b"OS/2")
        && let Some(os2) = extract_sfnt_table(orig_sfnt, b"OS/2")
    {
        tables.insert(*b"OS/2", os2.to_vec());
    }
    if !tables.contains_key(b"cmap") {
        tables.insert(*b"cmap", build_format4_cmap_table(cmap_pairs));
    }

    let k_len = tables.len() as u16;
    let entry_selector = k_len.ilog2() as u16;
    let search_range = (1u16 << entry_selector) * 16;
    let range_shift = k_len * 16 - search_range;
    let dir_size = 12 + tables.len() * 16;
    let body_cap: usize = tables.values().map(|v| (v.len() + 3) & !3).sum();
    let mut out = Vec::with_capacity(dir_size + body_cap);
    out.extend_from_slice(&sfnt_ver);
    out.extend_from_slice(&k_len.to_be_bytes());
    out.extend_from_slice(&search_range.to_be_bytes());
    out.extend_from_slice(&entry_selector.to_be_bytes());
    out.extend_from_slice(&range_shift.to_be_bytes());

    let mut cur_offset = dir_size as u32;
    for (tag, bytes) in &tables {
        let head_zeroed;
        let csum_src = if tag == b"head" && bytes.len() >= 12 {
            let mut hz = bytes.clone();
            hz[8..12].copy_from_slice(&[0, 0, 0, 0]);
            head_zeroed = hz;
            head_zeroed.as_slice()
        } else {
            bytes.as_slice()
        };
        let csum = sfnt_table_checksum(csum_src);
        let len = bytes.len() as u32;
        out.extend_from_slice(tag);
        out.extend_from_slice(&csum.to_be_bytes());
        out.extend_from_slice(&cur_offset.to_be_bytes());
        out.extend_from_slice(&len.to_be_bytes());
        cur_offset += (len + 3) & !3;
    }
    let mut head_adj_offset: Option<usize> = None;
    for (tag, bytes) in &tables {
        if tag == b"head" && bytes.len() >= 12 {
            head_adj_offset = Some(out.len() + 8);
        }
        out.extend_from_slice(bytes);
        while !out.len().is_multiple_of(4) {
            out.push(0);
        }
    }
    if let Some(adj_pos) = head_adj_offset {
        out[adj_pos..adj_pos + 4].copy_from_slice(&[0, 0, 0, 0]);
        let whole_csum = sfnt_table_checksum(&out);
        let check_adj = 0xB1B0_AFBAu32.wrapping_sub(whole_csum);
        out[adj_pos..adj_pos + 4].copy_from_slice(&check_adj.to_be_bytes());
    }
    Ok(out)
}
