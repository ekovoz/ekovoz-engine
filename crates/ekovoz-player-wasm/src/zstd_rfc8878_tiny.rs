//! @req[BIB-V2-14] Decodificador `RFC 8878 Zstandard` soberano `no_std + alloc` (`< 6 KB` en WASM)
//! libre de `core::fmt`, `unwrap()`, literales de error internos y desenrollado innecesario.
//! Soporta frames `Zstd` (`0xFD2FB528`), `Raw_Block`, `RLE_Block` y `Compressed_Block`
//! (`Huffman` 1/4 streams + pesos `FSE` entrelazados + secuencias `FSE` `LL/OF/ML` + `repeat_offsets`).

use alloc::vec;
use alloc::vec::Vec;

pub const ZSTD_MAGIC: u32 = 0xFD2F_B528;
pub const MAX_ZSTD_WINDOW_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_ZSTD_BLOCK_SIZE: usize = 128 * 1024;
pub const MAX_EV3_FRAME0_OUT_BYTES: usize = 1024 * 1024;
pub const MAX_EKPACK_BOOK_OUT_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_FONT_OUT_BYTES: usize = 16 * 1024 * 1024;
const SKIPPABLE_MAGIC_MASK: u32 = 0xFFFF_FFF0;
const SKIPPABLE_MAGIC_BASE: u32 = 0x184D_2A50;

const HUFF_MAX_BITS: u8 = 11;
const LL_MAX_LOG: u8 = 9;
const ML_MAX_LOG: u8 = 9;
const OF_MAX_LOG: u8 = 8;
const MAX_LL_CODE: u8 = 35;
const MAX_ML_CODE: u8 = 52;
const MAX_OF_CODE: u8 = 31;

const LL_DEFAULT_PROBS: [i16; 36] = [
    4, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 2, 1, 1, 1, 1, 1,
    -1, -1, -1, -1,
];

const ML_DEFAULT_PROBS: [i16; 53] = [
    1, 4, 3, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1, -1, -1,
];

const OF_DEFAULT_PROBS: [i16; 29] = [
    1, 1, 1, 1, 1, 1, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, -1, -1, -1, -1, -1,
];

#[inline]
fn highest_bit_set_u32(x: u32) -> u32 {
    32 - x.leading_zeros()
}

struct FwdBitReader<'a> {
    src: &'a [u8],
    bit_pos: usize,
}

impl<'a> FwdBitReader<'a> {
    #[inline]
    fn new(src: &'a [u8]) -> Self {
        Self { src, bit_pos: 0 }
    }

    fn get_bits(&mut self, n: u8) -> Option<u32> {
        let count = n as usize;
        if self.bit_pos + count > self.src.len() * 8 {
            return None;
        }
        let mut out = 0u32;
        let mut i = 0usize;
        while i < count {
            let bp = self.bit_pos + i;
            let byte = *self.src.get(bp >> 3)?;
            out |= (((byte >> (bp & 7)) & 1) as u32) << i;
            i += 1;
        }
        self.bit_pos += count;
        Some(out)
    }

    #[inline]
    fn return_bits(&mut self, n: usize) {
        self.bit_pos = self.bit_pos.saturating_sub(n);
    }

    #[inline]
    fn bytes_consumed(&self) -> usize {
        self.bit_pos.div_ceil(8)
    }
}

struct RevBitReader<'a> {
    src: &'a [u8],
    index: usize,
    bits_consumed: u8,
    extra_bits: usize,
    bit_container: u64,
}

impl<'a> RevBitReader<'a> {
    fn new(src: &'a [u8]) -> Self {
        Self {
            src,
            index: src.len(),
            bits_consumed: 64,
            extra_bits: 0,
            bit_container: 0,
        }
    }

    #[inline]
    fn bits_remaining(&self) -> isize {
        (self.index as isize) * 8 + (64 - self.bits_consumed as isize) - (self.extra_bits as isize)
    }

    #[inline(never)]
    fn load_le_u64(slice: &[u8], offset: usize) -> u64 {
        let mut acc = 0u64;
        let mut k = 0usize;
        while k < 8 {
            if let Some(&b) = slice.get(offset + k) {
                acc |= (b as u64) << (k * 8);
            }
            k += 1;
        }
        acc
    }

    #[inline(never)]
    fn refill(&mut self) {
        let bytes_consumed = (self.bits_consumed as usize) >> 3;
        if bytes_consumed == 0 {
            return;
        }
        if self.index >= bytes_consumed {
            self.index -= bytes_consumed;
            self.bits_consumed &= 7;
            self.bit_container = Self::load_le_u64(self.src, self.index);
        } else if self.index > 0 {
            self.bit_container = Self::load_le_u64(self.src, 0);
            self.bits_consumed -= (self.index as u8) * 8;
            self.index = 0;
            self.bit_container <<= self.bits_consumed;
            self.extra_bits += self.bits_consumed as usize;
            self.bits_consumed = 0;
        } else if self.bits_consumed < 64 {
            self.bit_container <<= self.bits_consumed;
            self.extra_bits += self.bits_consumed as usize;
            self.bits_consumed = 0;
        } else {
            self.extra_bits += self.bits_consumed as usize;
            self.bits_consumed = 0;
            self.bit_container = 0;
        }
    }

    #[inline(never)]
    fn get_bits(&mut self, n: u8) -> u64 {
        if n == 0 {
            return 0;
        }
        if self.bits_consumed + n > 64 {
            self.refill();
        }
        let mask = (1u64 << n) - 1;
        let shift = 64 - self.bits_consumed - n;
        let val = (self.bit_container >> shift) & mask;
        self.bits_consumed += n;
        val
    }

    fn skip_sentinel_padding(&mut self) -> Option<()> {
        let mut skipped = 0usize;
        loop {
            let v = self.get_bits(1);
            skipped += 1;
            if v == 1 {
                return Some(());
            }
            if skipped > 8 {
                return None;
            }
        }
    }
}

#[derive(Clone, Copy, Default)]
struct FseEntry {
    base_line: u32,
    num_bits: u8,
    symbol: u8,
}

#[derive(Clone, Default)]
struct FseTable {
    accuracy_log: u8,
    decode: Vec<FseEntry>,
}

impl FseTable {
    #[inline(never)]
    fn build_from_probs(acc_log: u8, probs: &[i16], max_symbol: u8) -> Option<Self> {
        if acc_log == 0 || probs.len() > (max_symbol as usize) + 1 {
            return None;
        }
        let table_size = 1usize << acc_log;
        let mut decode = vec![FseEntry::default(); table_size];
        let mut negative_idx = table_size;

        for (sym, &p) in probs.iter().enumerate() {
            if p == -1 {
                if negative_idx == 0 {
                    return None;
                }
                negative_idx -= 1;
                if let Some(slot) = decode.get_mut(negative_idx) {
                    *slot = FseEntry {
                        base_line: 0,
                        num_bits: acc_log,
                        symbol: sym as u8,
                    };
                }
            }
        }

        let step = (table_size >> 1) + (table_size >> 3) + 3;
        let mask = table_size - 1;
        let mut pos = 0usize;
        for (sym, &p) in probs.iter().enumerate() {
            if p <= 0 {
                continue;
            }
            for _ in 0..p {
                if let Some(slot) = decode.get_mut(pos) {
                    slot.symbol = sym as u8;
                }
                pos = (pos + step) & mask;
                while pos >= negative_idx {
                    pos = (pos + step) & mask;
                }
            }
        }
        if pos != 0 {
            return None;
        }

        let mut sym_counts = vec![0u32; probs.len()];
        for entry in decode.iter_mut().take(negative_idx) {
            let sym = entry.symbol as usize;
            let prob = *probs.get(sym)? as u32;
            let state_num = *sym_counts.get(sym)?;
            if let Some(cnt) = sym_counts.get_mut(sym) {
                *cnt = state_num + 1;
            }

            let hb = highest_bit_set_u32(prob);
            if hb == 0 {
                return None;
            }
            let shift = if (1u32 << (hb - 1)) == prob {
                hb - 1
            } else {
                hb
            };
            let s_masked = shift & 31;
            let num_slices = 1u32 << s_masked;
            let double_slices = num_slices.saturating_sub(prob);
            let single_slices = prob.saturating_sub(double_slices);
            let slice_w = (table_size as u32) >> s_masked;
            let nb_hb = highest_bit_set_u32(slice_w);
            if nb_hb == 0 {
                return None;
            }
            let nb = (nb_hb - 1) as u8;
            if state_num < double_slices {
                entry.base_line = single_slices * slice_w + state_num * slice_w * 2;
                entry.num_bits = nb + 1;
            } else {
                entry.base_line = (state_num - double_slices) * slice_w;
                entry.num_bits = nb;
            }
        }

        Some(Self {
            accuracy_log: acc_log,
            decode,
        })
    }

    #[inline(never)]
    fn read_from_stream(source: &[u8], max_log: u8, max_symbol: u8) -> Option<(Self, usize)> {
        let mut br = FwdBitReader::new(source);
        let acc_log = 5 + (br.get_bits(4)? as u8);
        if acc_log > max_log {
            return None;
        }
        let prob_sum = 1u32 << acc_log;
        let mut prob_counter = 0u32;
        let mut probs: Vec<i16> = Vec::with_capacity(64);

        while prob_counter < prob_sum {
            let max_rem = prob_sum - prob_counter + 1;
            let bits_to_read = highest_bit_set_u32(max_rem) as u8;
            let unchecked = br.get_bits(bits_to_read)?;
            let low_thresh = ((1u32 << bits_to_read) - 1) - max_rem;
            let mask = (1u32 << (bits_to_read - 1)) - 1;
            let small = unchecked & mask;
            let val = if small < low_thresh {
                br.return_bits(1);
                small
            } else if unchecked > mask {
                unchecked - low_thresh
            } else {
                unchecked
            };
            let prob = (val as i16) - 1;
            probs.push(prob);
            if prob != 0 {
                if prob > 0 {
                    prob_counter += prob as u32;
                } else {
                    prob_counter += 1;
                }
            } else {
                loop {
                    let skip = br.get_bits(2)? as usize;
                    probs.resize(probs.len() + skip, 0);
                    if skip != 3 {
                        break;
                    }
                }
            }
            if probs.len() > (max_symbol as usize) + 1 {
                return None;
            }
        }
        if prob_counter != prob_sum {
            return None;
        }
        let table = Self::build_from_probs(acc_log, &probs, max_symbol)?;
        Some((table, br.bytes_consumed()))
    }
}

struct FseState<'a> {
    table: &'a FseTable,
    entry: FseEntry,
}

impl<'a> FseState<'a> {
    fn init(table: &'a FseTable, br: &mut RevBitReader<'_>) -> Option<Self> {
        if table.accuracy_log == 0 || table.decode.is_empty() {
            return None;
        }
        let idx = br.get_bits(table.accuracy_log) as usize;
        let entry = *table.decode.get(idx)?;
        Some(Self { table, entry })
    }

    #[inline]
    fn symbol(&self) -> u8 {
        self.entry.symbol
    }

    #[inline]
    fn update(&mut self, br: &mut RevBitReader<'_>) -> Option<()> {
        let add = br.get_bits(self.entry.num_bits) as u32;
        let next_idx = (self.entry.base_line + add) as usize;
        self.entry = *self.table.decode.get(next_idx)?;
        Some(())
    }
}

#[derive(Clone, Copy, Default)]
struct HuffEntry {
    symbol: u8,
    num_bits: u8,
}

#[derive(Clone, Default)]
struct HuffTable {
    max_num_bits: u8,
    decode: Vec<HuffEntry>,
}

impl HuffTable {
    #[inline(never)]
    fn read_from_stream(source: &[u8]) -> Option<(Self, usize)> {
        let &header = source.first()?;
        let mut weights: Vec<u8> = Vec::with_capacity(256);
        

        let bytes_used: usize = if header < 128 {
            let comp_total = header as usize;
            let sub = source.get(1..1 + comp_total)?;
            let (fse_tbl, fse_bytes) = FseTable::read_from_stream(sub, 6, 255)?;
            let stream_sub = sub.get(fse_bytes..)?;
            let mut br = RevBitReader::new(stream_sub);
            br.skip_sentinel_padding()?;
            let mut dec1 = FseState::init(&fse_tbl, &mut br)?;
            let mut dec2 = FseState::init(&fse_tbl, &mut br)?;
            loop {
                weights.push(dec1.symbol());
                dec1.update(&mut br)?;
                if br.bits_remaining() <= -1 {
                    weights.push(dec2.symbol());
                    break;
                }
                weights.push(dec2.symbol());
                dec2.update(&mut br)?;
                if br.bits_remaining() <= -1 {
                    weights.push(dec1.symbol());
                    break;
                }
                if weights.len() > 255 {
                    return None;
                }
            }
            1 + comp_total
        } else {
            let num_weights = (header - 127) as usize;
            let needed = num_weights.div_ceil(2);
            let raw = source.get(1..1 + needed)?;
            for idx in 0..num_weights {
                let b = *raw.get(idx >> 1)?;
                weights.push(if (idx & 1) == 0 { b >> 4 } else { b & 0x0F });
            }
            1 + needed
        };

        let mut weight_sum = 0u32;
        for &w in &weights {
            if w > HUFF_MAX_BITS {
                return None;
            }
            if w > 0 {
                weight_sum += 1u32 << (w - 1);
            }
        }
        if weight_sum == 0 {
            return None;
        }
        let max_bits = highest_bit_set_u32(weight_sum) as u8;
        if max_bits > HUFF_MAX_BITS {
            return None;
        }
        let left_over = (1u32 << max_bits).saturating_sub(weight_sum);
        if left_over == 0 || !left_over.is_power_of_two() {
            return None;
        }
        let last_weight = highest_bit_set_u32(left_over) as u8;

        let mut sym_bits = vec![0u8; weights.len() + 1];
        for (i, &w) in weights.iter().enumerate() {
            if let Some(slot) = sym_bits.get_mut(i) {
                *slot = if w > 0 { max_bits + 1 - w } else { 0 };
            }
        }
        if let Some(last_slot) = sym_bits.get_mut(weights.len()) {
            *last_slot = max_bits + 1 - last_weight;
        }

        let mut bit_ranks = [0usize; 16];
        for &nb in &sym_bits {
            if let Some(rk) = bit_ranks.get_mut(nb as usize) {
                *rk += 1;
            }
        }
        let mut rank_idx = [0usize; 16];
        let mut b = max_bits as usize;
        while b >= 1 {
            let mb = b & 15;
            rank_idx[(b - 1) & 15] =
                rank_idx[mb] + bit_ranks[mb] * (1usize << ((max_bits as usize).saturating_sub(b)));
            b -= 1;
        }
        let table_len = 1usize << max_bits;
        if rank_idx[0] != table_len {
            return None;
        }

        let mut decode = vec![HuffEntry::default(); table_len];
        for (sym, &nb) in sym_bits.iter().enumerate() {
            if nb != 0 {
                let mnb = (nb as usize) & 15;
                let base = rank_idx[mnb];
                let span = 1usize << max_bits.saturating_sub(nb);
                rank_idx[mnb] += span;
                if let Some(slice) = decode.get_mut(base..base + span) {
                    for slot in slice {
                        *slot = HuffEntry {
                            symbol: sym as u8,
                            num_bits: nb,
                        };
                    }
                }
            }
        }

        Some((
            Self {
                max_num_bits: max_bits,
                decode,
            },
            bytes_used,
        ))
    }

    #[inline(never)]
    fn decode_single_stream(&self, stream: &[u8], out: &mut Vec<u8>) -> Option<()> {
        if self.max_num_bits == 0 || self.decode.is_empty() {
            return None;
        }
        let mut br = RevBitReader::new(stream);
        br.skip_sentinel_padding()?;
        let mask = (self.decode.len() - 1) as u64;
        let mut state = br.get_bits(self.max_num_bits);
        let limit = -(self.max_num_bits as isize);
        while br.bits_remaining() > limit {
            let entry = *self.decode.get((state & mask) as usize)?;
            out.push(entry.symbol);
            let add = br.get_bits(entry.num_bits);
            state = ((state << entry.num_bits) & mask) | add;
        }
        if br.bits_remaining() != limit {
            return None;
        }
        Some(())
    }
}

#[derive(Default)]
struct SeqTablesState {
    ll_table: FseTable,
    of_table: FseTable,
    ml_table: FseTable,
    ll_rle: Option<u8>,
    of_rle: Option<u8>,
    ml_rle: Option<u8>,
}

#[inline]
fn lookup_ll_code(code: u8) -> Option<(u32, u8)> {
    if code <= 15 {
        return Some((code as u32, 0));
    }
    if code > MAX_LL_CODE {
        return None;
    }
    const LL_BASE: [u32; 20] = [
        16, 18, 20, 22, 24, 28, 32, 40, 48, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384,
        32768, 65536,
    ];
    const LL_BITS: [u8; 20] = [
        1, 1, 1, 1, 2, 2, 3, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
    ];
    let idx = (code - 16) as usize;
    Some((*LL_BASE.get(idx)?, *LL_BITS.get(idx)?))
}

#[inline]
fn lookup_ml_code(code: u8) -> Option<(u32, u8)> {
    if code <= 31 {
        return Some((code as u32 + 3, 0));
    }
    if code > MAX_ML_CODE {
        return None;
    }
    const ML_BASE: [u32; 21] = [
        35, 37, 39, 41, 43, 47, 51, 59, 67, 83, 99, 131, 259, 515, 1027, 2051, 4099, 8195, 16387,
        32771, 65539,
    ];
    const ML_BITS: [u8; 21] = [
        1, 1, 1, 1, 2, 2, 3, 3, 4, 4, 5, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
    ];
    let idx = (code - 32) as usize;
    Some((*ML_BASE.get(idx)?, *ML_BITS.get(idx)?))
}

#[inline]
fn resolve_offset_with_history(offset_val: u32, lit_len: u32, hist: &mut [u32; 3]) -> u32 {
    let actual = if lit_len > 0 {
        match offset_val {
            1 => hist[0],
            2 => hist[1],
            3 => hist[2],
            _ => offset_val - 3,
        }
    } else {
        match offset_val {
            1 => hist[1],
            2 => hist[2],
            3 => hist[0].saturating_sub(1),
            _ => offset_val - 3,
        }
    };
    if lit_len > 0 {
        match offset_val {
            1 => {}
            2 => {
                hist[1] = hist[0];
                hist[0] = actual;
            }
            _ => {
                hist[2] = hist[1];
                hist[1] = hist[0];
                hist[0] = actual;
            }
        }
    } else {
        match offset_val {
            1 => {
                hist[1] = hist[0];
                hist[0] = actual;
            }
            _ => {
                hist[2] = hist[1];
                hist[1] = hist[0];
                hist[0] = actual;
            }
        }
    }
    actual
}

#[inline(never)]
fn decode_literals_section(
    block: &[u8],
    huff_state: &mut Option<HuffTable>,
    literals_out: &mut Vec<u8>,
) -> Option<usize> {
    let &b0 = block.first()?;
    literals_out.clear();
    let ls_type = b0 & 3;
    let size_fmt = (b0 >> 2) & 3;

    if ls_type == 0 || ls_type == 1 {
        let (regen_size, hdr_len) = match size_fmt {
            0 | 2 => ((b0 >> 3) as usize, 1usize),
            1 => {
                let &b1 = block.get(1)?;
                (((b0 as usize) >> 4) | ((b1 as usize) << 4), 2usize)
            }
            _ => {
                let &b1 = block.get(1)?;
                let &b2 = block.get(2)?;
                (
                    ((b0 as usize) >> 4) | ((b1 as usize) << 4) | ((b2 as usize) << 12),
                    3usize,
                )
            }
        };
        if ls_type == 0 {
            if regen_size > MAX_ZSTD_BLOCK_SIZE {
                return None;
            }
            let raw = block.get(hdr_len..hdr_len + regen_size)?;
            literals_out.extend_from_slice(raw);
            return Some(hdr_len + regen_size);
        } else {
            if regen_size > MAX_ZSTD_BLOCK_SIZE {
                return None;
            }
            let &rle_b = block.get(hdr_len)?;
            literals_out.resize(regen_size, rle_b);
            return Some(hdr_len + 1);
        }
    }

    let (num_streams, regen_size, comp_size, hdr_len) = match size_fmt {
        0 | 1 => {
            let &b1 = block.get(1)?;
            let &b2 = block.get(2)?;
            let v = ((b0 as usize) | ((b1 as usize) << 8) | ((b2 as usize) << 16)) >> 4;
            (
                if size_fmt == 0 { 1usize } else { 4usize },
                v & 0x3FF,
                (v >> 10) & 0x3FF,
                3usize,
            )
        }
        2 => {
            let &b1 = block.get(1)?;
            let &b2 = block.get(2)?;
            let &b3 = block.get(3)?;
            let v = (u32::from_le_bytes([b0, b1, b2, b3]) >> 4) as usize;
            (4usize, v & 0x3FFF, (v >> 14) & 0x3FFF, 4usize)
        }
        _ => {
            let &b1 = block.get(1)?;
            let &b2 = block.get(2)?;
            let &b3 = block.get(3)?;
            let &b4 = block.get(4)?;
            let lo = (u32::from_le_bytes([b0, b1, b2, b3]) >> 4) as u64;
            let v = lo | ((b4 as u64) << 28);
            (
                4usize,
                (v & 0x3FFFF) as usize,
                ((v >> 18) & 0x3FFFF) as usize,
                5usize,
            )
        }
    };

    if regen_size > MAX_ZSTD_BLOCK_SIZE {
        return None;
    }
    let lit_payload = block.get(hdr_len..hdr_len + comp_size)?;
    let mut tree_used = 0usize;
    if ls_type == 2 {
        let (tbl, used) = HuffTable::read_from_stream(lit_payload)?;
        *huff_state = Some(tbl);
        tree_used = used;
    }
    let huff_tbl = huff_state.as_ref()?;
    let streams_src = lit_payload.get(tree_used..)?;
    literals_out.reserve(regen_size);

    if num_streams == 1 {
        huff_tbl.decode_single_stream(streams_src, literals_out)?;
    } else {
        let hdr6 = streams_src.get(..6)?;
        let j1 = u16::from_le_bytes([hdr6[0], hdr6[1]]) as usize;
        let j2 = j1 + u16::from_le_bytes([hdr6[2], hdr6[3]]) as usize;
        let j3 = j2 + u16::from_le_bytes([hdr6[4], hdr6[5]]) as usize;
        let body = streams_src.get(6..)?;
        huff_tbl.decode_single_stream(body.get(..j1)?, literals_out)?;
        huff_tbl.decode_single_stream(body.get(j1..j2)?, literals_out)?;
        huff_tbl.decode_single_stream(body.get(j2..j3)?, literals_out)?;
        huff_tbl.decode_single_stream(body.get(j3..)?, literals_out)?;
    }

    if literals_out.len() != regen_size {
        return None;
    }
    Some(hdr_len + comp_size)
}

struct SeqTableSpec<'a> {
    max_log: u8,
    max_sym: u8,
    default_acc: u8,
    default_probs: &'a [i16],
}

#[inline(never)]
fn update_single_seq_table(
    mode: u8,
    src: &[u8],
    spec: SeqTableSpec<'_>,
    tbl: &mut FseTable,
    rle_slot: &mut Option<u8>,
) -> Option<usize> {
    match mode {
        0 => {
            *tbl = FseTable::build_from_probs(spec.default_acc, spec.default_probs, spec.max_sym)?;
            *rle_slot = None;
            Some(0)
        }
        1 => {
            let &sym = src.first()?;
            if sym > spec.max_sym {
                return None;
            }
            *rle_slot = Some(sym);
            Some(1)
        }
        2 => {
            let (new_tbl, used) = FseTable::read_from_stream(src, spec.max_log, spec.max_sym)?;
            *tbl = new_tbl;
            *rle_slot = None;
            Some(used)
        }
        3 => {
            if rle_slot.is_none() && tbl.accuracy_log == 0 {
                return None;
            }
            Some(0)
        }
        _ => None,
    }
}

#[inline(never)]
fn decode_compressed_block(
    block: &[u8],
    huff_state: &mut Option<HuffTable>,
    seq_state: &mut SeqTablesState,
    offset_hist: &mut [u32; 3],
    literals_buf: &mut Vec<u8>,
    out: &mut Vec<u8>,
    max_total_len: usize,
) -> Option<()> {
    let lit_used = decode_literals_section(block, huff_state, literals_buf)?;
    let seq_sec = block.get(lit_used..)?;
    let &s0 = seq_sec.first()?;
    let (num_seq, mut pos) = if s0 == 0 {
        (0usize, 1usize)
    } else if s0 < 128 {
        (s0 as usize, 1usize)
    } else if s0 < 255 {
        let &s1 = seq_sec.get(1)?;
        ((((s0 - 128) as usize) << 8) + (s1 as usize), 2usize)
    } else {
        let &s1 = seq_sec.get(1)?;
        let &s2 = seq_sec.get(2)?;
        ((s1 as usize) + ((s2 as usize) << 8) + 0x7F00, 3usize)
    };

    if num_seq == 0 {
        if pos != seq_sec.len() {
            return None;
        }
        if out.len().checked_add(literals_buf.len())? > max_total_len {
            return None;
        }
        out.extend_from_slice(literals_buf);
        return Some(());
    }

    let &modes = seq_sec.get(pos)?;
    pos += 1;
    if (modes & 3) != 0 {
        return None;
    }
    let ll_mode = (modes >> 6) & 3;
    let of_mode = (modes >> 4) & 3;
    let ml_mode = (modes >> 2) & 3;

    pos += update_single_seq_table(
        ll_mode,
        seq_sec.get(pos..)?,
        SeqTableSpec {
            max_log: LL_MAX_LOG,
            max_sym: MAX_LL_CODE,
            default_acc: 6,
            default_probs: &LL_DEFAULT_PROBS,
        },
        &mut seq_state.ll_table,
        &mut seq_state.ll_rle,
    )?;
    pos += update_single_seq_table(
        of_mode,
        seq_sec.get(pos..)?,
        SeqTableSpec {
            max_log: OF_MAX_LOG,
            max_sym: MAX_OF_CODE,
            default_acc: 5,
            default_probs: &OF_DEFAULT_PROBS,
        },
        &mut seq_state.of_table,
        &mut seq_state.of_rle,
    )?;
    pos += update_single_seq_table(
        ml_mode,
        seq_sec.get(pos..)?,
        SeqTableSpec {
            max_log: ML_MAX_LOG,
            max_sym: MAX_ML_CODE,
            default_acc: 6,
            default_probs: &ML_DEFAULT_PROBS,
        },
        &mut seq_state.ml_table,
        &mut seq_state.ml_rle,
    )?;

    let mut br = RevBitReader::new(seq_sec.get(pos..)?);
    br.skip_sentinel_padding()?;

    let mut ll_dec = if seq_state.ll_rle.is_none() {
        Some(FseState::init(&seq_state.ll_table, &mut br)?)
    } else {
        None
    };
    let mut of_dec = if seq_state.of_rle.is_none() {
        Some(FseState::init(&seq_state.of_table, &mut br)?)
    } else {
        None
    };
    let mut ml_dec = if seq_state.ml_rle.is_none() {
        Some(FseState::init(&seq_state.ml_table, &mut br)?)
    } else {
        None
    };

    let mut lit_cursor = 0usize;
    for seq_idx in 0..num_seq {
        let ll_code = match seq_state.ll_rle {
            Some(c) => c,
            None => ll_dec.as_ref()?.symbol(),
        };
        let ml_code = match seq_state.ml_rle {
            Some(c) => c,
            None => ml_dec.as_ref()?.symbol(),
        };
        let of_code = match seq_state.of_rle {
            Some(c) => c,
            None => of_dec.as_ref()?.symbol(),
        };
        if of_code > MAX_OF_CODE {
            return None;
        }
        let (ll_base, ll_bits) = lookup_ll_code(ll_code)?;
        let (ml_base, ml_bits) = lookup_ml_code(ml_code)?;

        let of_extra = br.get_bits(of_code) as u32;
        let ml_extra = br.get_bits(ml_bits) as u32;
        let ll_extra = br.get_bits(ll_bits) as u32;

        let offset_val = (1u32 << of_code) + of_extra;
        let ll = ll_base + ll_extra;
        let ml = ml_base + ml_extra;

        if seq_idx + 1 < num_seq {
            if let Some(ref mut d) = ll_dec {
                d.update(&mut br)?;
            }
            if let Some(ref mut d) = ml_dec {
                d.update(&mut br)?;
            }
            if let Some(ref mut d) = of_dec {
                d.update(&mut br)?;
            }
        }
        if br.bits_remaining() < 0 {
            return None;
        }

        if ll > 0 {
            let ll_us = ll as usize;
            let next_lit = lit_cursor.checked_add(ll_us)?;
            let lit_chunk = literals_buf.get(lit_cursor..next_lit)?;
            if out.len().checked_add(lit_chunk.len())? > max_total_len {
                return None;
            }
            out.extend_from_slice(lit_chunk);
            lit_cursor = next_lit;
        }

        let actual_off = resolve_offset_with_history(offset_val, ll, offset_hist) as usize;
        if actual_off == 0 || actual_off > out.len() {
            return None;
        }
        let match_len = ml as usize;
        if out.len().checked_add(match_len)? > max_total_len {
            return None;
        }
        let start = out.len() - actual_off;
        out.reserve(match_len);
        for k in 0..match_len {
            let b = *out.get(start + k)?;
            out.push(b);
        }
    }

    if br.bits_remaining() != 0 {
        return None;
    }

    if let Some(rem) = literals_buf.get(lit_cursor..)
        && !rem.is_empty()
    {
        if out.len().checked_add(rem.len())? > max_total_len {
            return None;
        }
        out.extend_from_slice(rem);
    }

    Some(())
}

#[inline(never)]
fn decode_zstd_inner(input: &[u8], raw_dict: &[u8], max_out_bytes: usize) -> Option<Vec<u8>> {
    if input.len() < 4 {
        return None;
    }
    let max_out_clamped = max_out_bytes.min(MAX_FONT_OUT_BYTES);
    let mut pos = 0usize;
    let mut out: Vec<u8> = Vec::from(raw_dict);
    let dict_prefix_len = out.len();
    let max_total_len = dict_prefix_len.checked_add(max_out_clamped)?;
    let mut literals_scratch: Vec<u8> = Vec::new();

    while pos < input.len() {
        let m4 = input.get(pos..pos + 4)?;
        let magic = u32::from_le_bytes([m4[0], m4[1], m4[2], m4[3]]);
        pos += 4;

        if (magic & SKIPPABLE_MAGIC_MASK) == SKIPPABLE_MAGIC_BASE {
            let s4 = input.get(pos..pos + 4)?;
            let skip_len = u32::from_le_bytes([s4[0], s4[1], s4[2], s4[3]]) as usize;
            pos = pos.checked_add(4)?;
            let end_skip = pos.checked_add(skip_len)?;
            let _ = input.get(pos..end_skip)?;
            pos = end_skip;
            continue;
        }

        if magic != ZSTD_MAGIC {
            return None;
        }
        let &fhd = input.get(pos)?;
        pos += 1;

        let fcs_flag = fhd >> 6;
        let single_segment = ((fhd >> 5) & 1) != 0;
        let unused_or_reserved = (fhd >> 3) & 3;
        let content_checksum = ((fhd >> 2) & 1) != 0;
        let dict_id_flag = fhd & 3;

        if unused_or_reserved != 0 {
            return None;
        }

        if !single_segment {
            let &wd = input.get(pos)?;
            pos += 1;
            let exponent = (wd >> 3) as u32;
            let mantissa = (wd & 7) as u64;
            let window_base = 1u64.checked_shl(10 + exponent)?;
            let window_size = window_base.checked_add((window_base >> 3) * mantissa)?;
            if window_size > (MAX_ZSTD_WINDOW_BYTES as u64) {
                return None;
            }
        }

        let dict_bytes = match dict_id_flag {
            0 => 0usize,
            1 => 1usize,
            2 => 2usize,
            _ => 4usize,
        };
        let dict_slice = input.get(pos..pos + dict_bytes)?;
        for &db in dict_slice {
            if db != 0 {
                return None;
            }
        }
        pos += dict_bytes;

        let fcs_len = match fcs_flag {
            0 => usize::from(single_segment),
            1 => 2usize,
            2 => 4usize,
            _ => 8usize,
        };
        let fcs_slice = input.get(pos..pos + fcs_len)?;
        let expected_fcs: Option<usize> = match fcs_slice {
            [] => None,
            &[b0] => Some(b0 as usize),
            &[b0, b1] => Some((u16::from_le_bytes([b0, b1]) as usize) + 256),
            &[b0, b1, b2, b3] => {
                let v = u32::from_le_bytes([b0, b1, b2, b3]) as u64;
                if v > (max_out_clamped as u64) {
                    return None;
                }
                Some(v as usize)
            }
            &[b0, b1, b2, b3, b4, b5, b6, b7] => {
                let v = u64::from_le_bytes([b0, b1, b2, b3, b4, b5, b6, b7]);
                if v > (max_out_clamped as u64) {
                    return None;
                }
                Some(v as usize)
            }
            _ => return None,
        };
        pos += fcs_len;

        let frame_out_start = out.len();
        let used_so_far = frame_out_start - dict_prefix_len;
        let rem_allowed = max_out_clamped.checked_sub(used_so_far)?;
        if let Some(cap) = expected_fcs {
            if cap > rem_allowed {
                return None;
            }
            if single_segment && cap > MAX_ZSTD_WINDOW_BYTES {
                return None;
            }
            out.reserve(cap);
        }

        let mut huff_state: Option<HuffTable> = None;
        let mut seq_state = SeqTablesState::default();
        let mut offset_hist: [u32; 3] = [1, 4, 8];

        loop {
            let &[bh0, bh1, bh2] = input.get(pos..pos + 3)? else {
                return None;
            };
            let bh = (bh0 as u32) | ((bh1 as u32) << 8) | ((bh2 as u32) << 16);
            pos += 3;
            let last_block = (bh & 1) != 0;
            let block_type = (bh >> 1) & 3;
            let block_size = (bh >> 3) as usize;
            if block_size > MAX_ZSTD_BLOCK_SIZE {
                return None;
            }

            let cur_decompressed = out.len() - dict_prefix_len;
            match block_type {
                0 => {
                    if block_size > max_out_clamped.saturating_sub(cur_decompressed) {
                        return None;
                    }
                    let blk_end = pos.checked_add(block_size)?;
                    let raw = input.get(pos..blk_end)?;
                    out.extend_from_slice(raw);
                    pos = blk_end;
                }
                1 => {
                    if block_size > max_out_clamped.saturating_sub(cur_decompressed) {
                        return None;
                    }
                    let &byte = input.get(pos)?;
                    pos += 1;
                    let target_len = out.len().checked_add(block_size)?;
                    if target_len > max_total_len {
                        return None;
                    }
                    out.resize(target_len, byte);
                }
                2 => {
                    let blk_end = pos.checked_add(block_size)?;
                    let blk = input.get(pos..blk_end)?;
                    decode_compressed_block(
                        blk,
                        &mut huff_state,
                        &mut seq_state,
                        &mut offset_hist,
                        &mut literals_scratch,
                        &mut out,
                        max_total_len,
                    )?;
                    pos = blk_end;
                }
                _ => return None,
            }

            if last_block {
                break;
            }
        }

        if content_checksum {
            let _ = input.get(pos..pos + 4)?;
            pos += 4;
        }

        if let Some(fcs) = expected_fcs
            && out.len() - frame_out_start != fcs
        {
            return None;
        }
    }

    if dict_prefix_len == 0 {
        Some(out)
    } else {
        out.get(dict_prefix_len..).map(Vec::from)
    }
}

/// Decodifica un frame `RFC 8878 Zstandard` con diccionario crudo y cota dura de salida (`D2-V2LE`, `RFC 9659`).
pub fn decode_zstd_rfc8878_frame_with_dict_bounded(
    input: &[u8],
    raw_dict: &[u8],
    max_out_bytes: usize,
) -> Result<Vec<u8>, &'static str> {
    decode_zstd_inner(input, raw_dict, max_out_bytes).ok_or("E_ZSTD")
}

/// Decodifica un frame `RFC 8878 Zstandard` con diccionario de contenido crudo (`<= 8 MiB` por defecto).
pub fn decode_zstd_rfc8878_frame_with_dict(
    input: &[u8],
    raw_dict: &[u8],
) -> Result<Vec<u8>, &'static str> {
    decode_zstd_rfc8878_frame_with_dict_bounded(input, raw_dict, MAX_EKPACK_BOOK_OUT_BYTES)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn build_rle_multi_block_frame(blocks: usize, block_len: u32, declare_fcs: Option<u64>) -> Vec<u8> {
        let mut frame = Vec::new();
        frame.extend_from_slice(&ZSTD_MAGIC.to_le_bytes());
        match declare_fcs {
            None => {
                frame.push(0x00); // !single_segment, fcs_flag=0 (1B? wait: single_segment=0 & fcs_flag=0 => 0 bytes FCS)
                frame.push(0x00); // Window_Descriptor 1 KiB
            }
            Some(fcs) => {
                frame.push(0xE0); // single_segment=1, fcs_flag=3 => 8-byte u64 FCS
                frame.extend_from_slice(&fcs.to_le_bytes());
            }
        }
        for idx in 0..blocks {
            let last = if idx + 1 == blocks { 1u32 } else { 0u32 };
            let bh: u32 = last | (1 << 1) | (block_len << 3);
            frame.push((bh & 0xFF) as u8);
            frame.push(((bh >> 8) & 0xFF) as u8);
            frame.push(((bh >> 16) & 0xFF) as u8);
            frame.push(b'Z');
        }
        frame
    }

    #[test]
    fn test_d4_rc_ssot_1mib_control_frame_and_u64_zip_bomb_guard() {
        assert_eq!(MAX_EV3_FRAME0_OUT_BYTES, 1_048_576);
        // 5 x 120 KiB = 600 KiB (> 512 KiB anterior, <= 1 MiB nuevo)
        let ok_600k = build_rle_multi_block_frame(5, 120 * 1024, Some((5 * 120 * 1024) as u64));
        let out = decode_zstd_rfc8878_frame_with_dict_bounded(&ok_600k, &[], MAX_EV3_FRAME0_OUT_BYTES)
            .expect("Frame >512 KiB y <= 1 MiB debe decodificar limpiamente en WASM");
        assert_eq!(out.len(), 5 * 120 * 1024);

        // Zip-bomb u64 > MAX_EV3_FRAME0_OUT_BYTES rechazado ANTES de reservar memoria
        let bomb_u64 = build_rle_multi_block_frame(1, 16, Some((MAX_EV3_FRAME0_OUT_BYTES as u64) + 1));
        assert!(
            decode_zstd_rfc8878_frame_with_dict_bounded(&bomb_u64, &[], MAX_EV3_FRAME0_OUT_BYTES)
                .is_err(),
            "Frame > 1 MiB en u64 FCS debe ser rechazado antes de reservar memoria"
        );
    }
}
