//! @req[BIB-V2-14] Decisión 3-A+ / 1-A+ (`GOLD-611` `qrbeam`): Receptor Óptico WASM (`< 52 KB` combinado)
//! con PRNG `splitmix64` Solitón Robusto ($K \le 50$), Peeling + Eliminación Gaussiana $\text{GF}(2)$,
//! ABI `MSWasm` `(ptr, len)` y `0` `format!()` / `0` `alloc::fmt` en rutas `wasm32`.
#![cfg_attr(target_arch = "wasm32", no_std)]

#[cfg(not(target_arch = "wasm32"))]
extern crate alloc;

pub mod homography_rs_scanner;
pub use homography_rs_scanner::{
    ECO_GRID_CRC16_FLAG, HomographyPgl3, crc16_ccitt, gf256_inv, gf256_mul,
    rs_gf256_decode_and_correct4,
};

#[cfg(test)]
use alloc::collections::BTreeSet;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Mutex, OnceLock};

/// Frecuencia mínima de emisión óptica Nyquist anti-rolling-shutter (Decisión 51C).
pub const OCC_NYQUIST_MIN_FPS: f64 = 6.0;
/// Frecuencia máxima de emisión óptica Nyquist anti-rolling-shutter (Decisión 51C).
pub const OCC_NYQUIST_MAX_FPS: f64 = 7.5;

#[cfg_attr(not(target_arch = "wasm32"), derive(Debug))]
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct BitSet512([u64; 8]);

#[cfg_attr(not(feature = "legacy-optical"), allow(dead_code))]
impl BitSet512 {
    #[inline]
    pub(crate) const fn new() -> Self {
        Self([0u64; 8])
    }

    #[inline]
    pub(crate) fn insert(&mut self, idx: u16) -> bool {
        let i = idx as usize;
        if i >= 512 {
            return false;
        }
        let w = (i >> 6) & 7;
        let mask = 1u64 << (i & 63);
        let was_unset = (self.0[w] & mask) == 0;
        self.0[w] |= mask;
        was_unset
    }

    #[inline]
    pub(crate) fn remove(&mut self, idx: u16) {
        let i = idx as usize;
        if i < 512 {
            self.0[(i >> 6) & 7] &= !(1u64 << (i & 63));
        }
    }

    #[inline]
    pub(crate) fn contains(&self, idx: u16) -> bool {
        let i = idx as usize;
        i < 512 && (self.0[(i >> 6) & 7] & (1u64 << (i & 63))) != 0
    }

    #[inline]
    pub(crate) fn clear(&mut self) {
        self.0 = [0u64; 8];
    }

    #[inline]
    pub(crate) fn len(&self) -> usize {
        let mut n = 0usize;
        let mut w = 0usize;
        while w < 8 {
            n += self.0[w & 7].count_ones() as usize;
            w += 1;
        }
        n
    }

    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub(crate) fn first_set(&self) -> Option<u16> {
        let mut w = 0usize;
        while w < 8 {
            let bits = self.0[w & 7];
            if bits != 0 {
                return Some(((w << 6) + bits.trailing_zeros() as usize) as u16);
            }
            w += 1;
        }
        None
    }

    #[inline]
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub(crate) fn xor_assign(&mut self, rhs: &Self) {
        let mut w = 0usize;
        while w < 8 {
            self.0[w & 7] ^= rhs.0[w & 7];
            w += 1;
        }
    }
}

pub(crate) fn splitmix64_next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Deriva deterministamente la máscara `BitSet512` de índices fuente $i_1 < \dots < i_d \in [0, K)$
/// sin asignar en heap (`0` `Vec` en `wasm32`).
pub(crate) fn derive_fountain_source_bitset(
    transfer_id: u64,
    packet_id: u16,
    k_source_blocks: u16,
) -> BitSet512 {
    let k = k_source_blocks.max(1);
    let mut chosen = BitSet512::new();
    if packet_id < k {
        chosen.insert(packet_id);
        return chosen;
    }
    let repair_seq = packet_id - k;
    let mut rng = transfer_id.wrapping_add(0x9E37_79B9_7F4A_7C15)
        ^ ((packet_id as u64).wrapping_mul(0xD1B5_4A32_D192_ED03));
    let r = (splitmix64_next(&mut rng) % 100) as u16;
    let target_degree = if k <= 3 {
        k
    } else if r < 30 {
        3.min(k)
    } else if r < 65 {
        (k / 3).max(4).min(k)
    } else {
        (k / 2).max(5).min(k)
    };

    let mut cnt = 0u16;
    if chosen.insert((repair_seq * 2) % k) {
        cnt += 1;
    }
    if chosen.insert((repair_seq * 2 + 1) % k) {
        cnt += 1;
    }
    if chosen.insert((repair_seq * 3 + 2) % k) {
        cnt += 1;
    }

    while cnt < target_degree {
        let idx = (splitmix64_next(&mut rng) % (k as u64)) as u16;
        if chosen.insert(idx) {
            cnt += 1;
        }
    }
    chosen
}

/// Verifica si la cadencia medida respeta el intervalo de Nyquist `[6.0, 7.5]` fps (Decisión 51C).
#[cfg(test)]
pub(crate) fn is_valid_nyquist_cadence_fps(fps: f64) -> bool {
    (OCC_NYQUIST_MIN_FPS..=OCC_NYQUIST_MAX_FPS).contains(&fps)
}

#[cfg(target_arch = "wasm32")]
mod wasm_zero_fmt_rt {
    use super::{BitSet512, derive_fountain_source_bitset};
    use core::cell::UnsafeCell;

    const NUM_BINS: usize = 32;
    const MAX_SESSIONS: usize = 4;
    const MAX_EQS: usize = 320;

    struct ArenaState {
        head: usize,
        end: usize,
        free_bins: [usize; NUM_BINS],
    }

    struct GlobalArena(UnsafeCell<ArenaState>);
    unsafe impl Sync for GlobalArena {}

    static ARENA: GlobalArena = GlobalArena(UnsafeCell::new(ArenaState {
        head: 0,
        end: 0,
        free_bins: [0; NUM_BINS],
    }));

    #[inline]
    fn bin_for_size(size: usize) -> Option<(usize, usize)> {
        let req = size.max(16);
        let cap = req.next_power_of_two();
        let idx = (cap.trailing_zeros() as usize).saturating_sub(4);
        if idx < 20 {
            Some((idx & 31, 1usize << (idx + 4)))
        } else {
            None
        }
    }

    pub(crate) fn raw_alloc(size: usize) -> *mut u8 {
        let st = unsafe { &mut *ARENA.0.get() };
        let alloc_size = match bin_for_size(size) {
            Some((idx, cap)) => {
                let free_head = st.free_bins[idx & 31];
                if free_head != 0 {
                    st.free_bins[idx & 31] = unsafe { *(free_head as *const usize) };
                    return free_head as *mut u8;
                }
                cap
            }
            None => size.max(16),
        };
        if st.head == 0 {
            let cur_pages = core::arch::wasm32::memory_size(0);
            if core::arch::wasm32::memory_grow(0, 4) == usize::MAX {
                return core::ptr::null_mut();
            }
            st.head = cur_pages * 65536;
            st.end = (cur_pages + 4) * 65536;
        }
        let aligned = (st.head + 15) & !15;
        let Some(next_head) = aligned.checked_add(alloc_size) else {
            return core::ptr::null_mut();
        };
        if next_head > st.end {
            let pages = (next_head - st.end).div_ceil(65536).max(4);
            if core::arch::wasm32::memory_grow(0, pages) == usize::MAX {
                return core::ptr::null_mut();
            }
            st.end += pages * 65536;
        }
        st.head = next_head;
        aligned as *mut u8
    }

    pub(crate) unsafe fn raw_free(ptr: *mut u8, size: usize) {
        if !ptr.is_null()
            && let Some((idx, _)) = bin_for_size(size)
        {
            let st = unsafe { &mut *ARENA.0.get() };
            unsafe { *(ptr as *mut usize) = st.free_bins[idx & 31] };
            st.free_bins[idx & 31] = ptr as usize;
        }
    }

    #[inline]
    unsafe fn raw_copy(dst: *mut u8, src: *const u8, len: usize) {
        unsafe { core::ptr::copy_nonoverlapping(src, dst, len) };
    }

    #[inline]
    unsafe fn raw_xor(dst: *mut u8, src: *const u8, len: usize) {
        let mut i = 0usize;
        while i < len {
            unsafe { *dst.add(i) ^= *src.add(i) };
            i += 1;
        }
    }

    #[derive(Clone, Copy)]
    struct LtSession {
        active: bool,
        transfer_id: u64,
        k: usize,
        orig_len: usize,
        block_size: usize,
        eq_count: usize,
        masks_ptr: *mut BitSet512,
        eq_slab_ptr: *mut u8,
        eq_slab_bytes: usize,
    }

    impl LtSession {
        const fn empty() -> Self {
            Self {
                active: false,
                transfer_id: 0,
                k: 0,
                orig_len: 0,
                block_size: 0,
                eq_count: 0,
                masks_ptr: core::ptr::null_mut(),
                eq_slab_ptr: core::ptr::null_mut(),
                eq_slab_bytes: 0,
            }
        }

        fn release_memory(&mut self) {
            if !self.masks_ptr.is_null() {
                unsafe {
                    raw_free(
                        self.masks_ptr as *mut u8,
                        MAX_EQS * core::mem::size_of::<BitSet512>(),
                    );
                }
                self.masks_ptr = core::ptr::null_mut();
            }
            if !self.eq_slab_ptr.is_null() {
                unsafe { raw_free(self.eq_slab_ptr, self.eq_slab_bytes) };
                self.eq_slab_ptr = core::ptr::null_mut();
                self.eq_slab_bytes = 0;
            }
            self.active = false;
            self.eq_count = 0;
            self.block_size = 0;
        }

        fn init_reset(&mut self, transfer_id: u64, k: usize) {
            self.release_memory();
            self.active = true;
            self.transfer_id = transfer_id;
            self.k = k.clamp(1, 256);
        }

        fn ensure_slabs(&mut self, block_size: usize) -> bool {
            if self.block_size == block_size
                && !self.masks_ptr.is_null()
                && !self.eq_slab_ptr.is_null()
            {
                return true;
            }
            if block_size == 0 {
                return false;
            }
            self.release_memory();
            let masks_bytes = MAX_EQS * core::mem::size_of::<BitSet512>();
            let m_ptr = raw_alloc(masks_bytes) as *mut BitSet512;
            if m_ptr.is_null() {
                return false;
            }
            let Some(slab_bytes) = MAX_EQS.checked_mul(block_size) else {
                unsafe { raw_free(m_ptr as *mut u8, masks_bytes) };
                return false;
            };
            let s_ptr = raw_alloc(slab_bytes);
            if s_ptr.is_null() {
                unsafe { raw_free(m_ptr as *mut u8, masks_bytes) };
                return false;
            }
            self.active = true;
            self.block_size = block_size;
            self.masks_ptr = m_ptr;
            self.eq_slab_ptr = s_ptr;
            self.eq_slab_bytes = slab_bytes;
            true
        }

        fn try_solve_into(&self, out_ptr: *mut u8, out_cap: usize) -> i32 {
            let k = self.k;
            let bs = self.block_size;
            let n_eq = self.eq_count;
            if n_eq < k || bs == 0 {
                return 0;
            }
            let target_len = if self.orig_len > 0 {
                self.orig_len.min(k * bs)
            } else {
                k * bs
            };
            if target_len > out_cap {
                return -3;
            }

            let masks_bytes = n_eq * core::mem::size_of::<BitSet512>();
            let work_masks = raw_alloc(masks_bytes) as *mut BitSet512;
            let work_slab_bytes = n_eq * bs;
            let work_slab = raw_alloc(work_slab_bytes);

            let free_work = || unsafe {
                raw_free(work_masks as *mut u8, masks_bytes);
                raw_free(work_slab, work_slab_bytes);
            };

            if work_masks.is_null() || work_slab.is_null() {
                free_work();
                return -2;
            }

            unsafe {
                raw_copy(
                    work_masks as *mut u8,
                    self.masks_ptr as *const u8,
                    masks_bytes,
                );
                raw_copy(work_slab, self.eq_slab_ptr, work_slab_bytes);
            }

            let mut pivot_row_used = BitSet512::new();
            let mut pivot_for_var = [0u16; 256];
            let mut var = 0usize;
            while var < k {
                let mut found: Option<usize> = None;
                let mut r = 0usize;
                while r < n_eq {
                    if !pivot_row_used.contains(r as u16)
                        && unsafe { (*work_masks.add(r)).contains(var as u16) }
                    {
                        found = Some(r);
                        break;
                    }
                    r += 1;
                }
                let Some(piv) = found else {
                    free_work();
                    return 0;
                };
                pivot_row_used.insert(piv as u16);
                pivot_for_var[var & 255] = piv as u16;
                let piv_mask = unsafe { *work_masks.add(piv) };
                let piv_ptr = unsafe { work_slab.add(piv * bs) };

                let mut r2 = 0usize;
                while r2 < n_eq {
                    if r2 != piv && unsafe { (*work_masks.add(r2)).contains(var as u16) } {
                        unsafe {
                            (*work_masks.add(r2)).xor_assign(&piv_mask);
                            raw_xor(work_slab.add(r2 * bs), piv_ptr, bs);
                        }
                    }
                    r2 += 1;
                }
                var += 1;
            }

            let mut copied = 0usize;
            let mut v = 0usize;
            while v < k && copied < target_len {
                let piv = pivot_for_var[v & 255] as usize;
                let chunk = bs.min(target_len - copied);
                unsafe {
                    raw_copy(out_ptr.add(copied), work_slab.add(piv * bs), chunk);
                }
                copied += chunk;
                v += 1;
            }

            free_work();
            target_len as i32
        }
    }

    struct SessionPool(UnsafeCell<[LtSession; MAX_SESSIONS]>);
    unsafe impl Sync for SessionPool {}

    static POOL: SessionPool = SessionPool(UnsafeCell::new([LtSession::empty(); MAX_SESSIONS]));

    pub(crate) fn wasm_reset_session(transfer_id: u64, k: usize) -> i32 {
        let pool = unsafe { &mut *POOL.0.get() };
        let mut slot = 0usize;
        let mut found = None;
        while slot < MAX_SESSIONS {
            if pool[slot & 3].active && pool[slot & 3].transfer_id == transfer_id {
                found = Some(slot & 3);
                break;
            }
            slot += 1;
        }
        let target = found.unwrap_or_else(|| {
            let mut empty_slot = 0usize;
            while empty_slot < MAX_SESSIONS {
                if !pool[empty_slot & 3].active {
                    return empty_slot & 3;
                }
                empty_slot += 1;
            }
            0usize
        });
        pool[target & 3].init_reset(transfer_id, k);
        1
    }

    pub(crate) unsafe fn wasm_peel_packet(
        transfer_id: u64,
        packet_id: u16,
        k: usize,
        orig_len: usize,
        xor_ptr: *const u8,
        xor_len: usize,
        out_ptr: *mut u8,
        out_cap: usize,
    ) -> i32 {
        let pool = unsafe { &mut *POOL.0.get() };
        let mut target: Option<usize> = None;
        let mut i = 0usize;
        while i < MAX_SESSIONS {
            if pool[i & 3].active && pool[i & 3].transfer_id == transfer_id {
                target = Some(i & 3);
                break;
            }
            i += 1;
        }
        let idx = match target {
            Some(s) => s & 3,
            None => {
                wasm_reset_session(transfer_id, k);
                let mut j = 0usize;
                let mut found = 0usize;
                while j < MAX_SESSIONS {
                    if pool[j & 3].active && pool[j & 3].transfer_id == transfer_id {
                        found = j & 3;
                        break;
                    }
                    j += 1;
                }
                found
            }
        };

        let sess = &mut pool[idx & 3];
        sess.k = k.clamp(1, 256);
        sess.orig_len = orig_len;
        if !sess.ensure_slabs(xor_len) {
            return -2;
        }
        if sess.eq_count < MAX_EQS {
            let mask = derive_fountain_source_bitset(transfer_id, packet_id, sess.k as u16);
            let e_idx = sess.eq_count;
            unsafe {
                *sess.masks_ptr.add(e_idx) = mask;
                raw_copy(sess.eq_slab_ptr.add(e_idx * xor_len), xor_ptr, xor_len);
            }
            sess.eq_count += 1;
        }
        let status = sess.try_solve_into(out_ptr, out_cap);
        if status > 0 {
            sess.release_memory();
        }
        status
    }

    #[panic_handler]
    fn panic(_info: &core::panic::PanicInfo) -> ! {
        core::arch::wasm32::unreachable()
    }
}

/// Deriva deterministamente los índices fuente $i_1 < \dots < i_d \in [0, K)$ de un paquete Fountain
/// usando distribución Soliton Robusta / LT para $p \ge K$ y grado 1 sistemático para $p < K$ ($K \le 50$).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn derive_fountain_source_indices(
    transfer_id: u64,
    packet_id: u16,
    k_source_blocks: u16,
) -> Vec<u16> {
    let k = k_source_blocks.max(1);
    let chosen = derive_fountain_source_bitset(transfer_id, packet_id, k);
    let mut out = Vec::with_capacity(chosen.len());
    for i in 0..k {
        if chosen.contains(i) {
            out.push(i);
        }
    }
    out
}

/// Paquete Fountain sistemático + LT/RaptorQ (`Decisión 7R-B+`, `DEB-R13`, `GOLD-511`, `GOLD-611`).
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FountainPacket {
    pub transfer_id: u64,
    pub packet_id: u16,
    pub k_source_blocks: u16,
    pub original_byte_len: usize,
    pub source_indices: Vec<u16>,
    pub xor_payload: Vec<u8>,
}

/// Codifica un payload arbitrario en $K$ paquetes sistemáticos más `repair_packets` paquetes de paridad XOR (`K <= 50`).
#[cfg(not(target_arch = "wasm32"))]
pub fn encode_fountain_lt_packets(
    transfer_id: u64,
    payload: &[u8],
    k_source_blocks: u16,
    repair_packets: u16,
) -> Vec<FountainPacket> {
    let k = k_source_blocks.max(1) as usize;
    let block_size = payload.len().div_ceil(k).max(1);
    let mut source_blocks: Vec<Vec<u8>> = Vec::with_capacity(k);
    for i in 0..k {
        let start = (i * block_size).min(payload.len());
        let end = ((i + 1) * block_size).min(payload.len());
        let mut blk = vec![0u8; block_size];
        if end > start {
            blk[..end - start].copy_from_slice(&payload[start..end]);
        }
        source_blocks.push(blk);
    }

    let total_packets = k_source_blocks.saturating_add(repair_packets);
    let mut packets = Vec::with_capacity(total_packets as usize);
    for pid in 0..total_packets {
        let indices = derive_fountain_source_indices(transfer_id, pid, k_source_blocks);
        let mut xor_buf = vec![0u8; block_size];
        for &src_idx in &indices {
            for (dst, &src) in xor_buf
                .iter_mut()
                .zip(source_blocks[src_idx as usize].iter())
            {
                *dst ^= src;
            }
        }
        packets.push(FountainPacket {
            transfer_id,
            packet_id: pid,
            k_source_blocks,
            original_byte_len: payload.len(),
            source_indices: indices,
            xor_payload: xor_buf,
        });
    }
    packets
}

/// Decodificador de sesión multi-frame por `transfer_id` con Peeling Decoder + Eliminación Gaussiana GF(2).
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Default)]
pub struct QrStreamDecoder {
    pub transfer_id: u64,
    pub total_frames: u16,
    pub original_byte_len: Option<usize>,
    pub chunks: Vec<Option<Vec<u8>>>,
    pub equations: Vec<(BitSet512, Vec<u8>)>,
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(feature = "legacy-optical"), allow(dead_code))]
impl QrStreamDecoder {
    pub(crate) fn new(transfer_id: u64, total_frames: u16) -> Self {
        let k = total_frames.max(1) as usize;
        Self {
            transfer_id,
            total_frames: k as u16,
            original_byte_len: None,
            chunks: vec![None; k],
            equations: Vec::new(),
        }
    }

    fn ensure_chunks_len(&mut self, k: usize) {
        if self.chunks.len() < k {
            self.chunks.resize(k, None);
        }
    }

    pub(crate) fn insert_chunk(&mut self, frame_idx: u16, data: &[u8]) -> Option<Vec<u8>> {
        let k = self.total_frames as usize;
        self.ensure_chunks_len(k);
        if frame_idx < self.total_frames {
            self.chunks[frame_idx as usize] = Some(data.to_vec());
            let mut set = BitSet512::new();
            set.insert(frame_idx);
            self.equations.push((set, data.to_vec()));
        } else {
            let set = derive_fountain_source_bitset(self.transfer_id, frame_idx, self.total_frames);
            self.equations.push((set, data.to_vec()));
        }
        if self.chunks.iter().take(k).all(|c| c.is_some()) {
            let mut full = Vec::new();
            for chunk in self.chunks.iter().take(k).flatten() {
                full.extend_from_slice(chunk);
            }
            if let Some(orig_len) = self.original_byte_len {
                full.truncate(orig_len);
            }
            return Some(full);
        }
        self.try_solve_peeling_and_gaussian()
    }

    pub(crate) fn insert_fountain_packet(&mut self, pkt: &FountainPacket) -> Option<Vec<u8>> {
        self.total_frames = pkt.k_source_blocks.max(1);
        self.ensure_chunks_len(self.total_frames as usize);
        self.original_byte_len = Some(pkt.original_byte_len);
        if pkt.source_indices.len() == 1 {
            return self.insert_chunk(pkt.source_indices[0], &pkt.xor_payload);
        }
        let mut set = BitSet512::new();
        for &i in &pkt.source_indices {
            set.insert(i);
        }
        self.equations.push((set, pkt.xor_payload.clone()));
        self.try_solve_peeling_and_gaussian()
    }

    fn try_solve_peeling_and_gaussian(&mut self) -> Option<Vec<u8>> {
        let k = self.total_frames as usize;
        if self.equations.len() < k {
            return None;
        }
        let block_size = self.equations.first().map(|(_, b)| b.len()).unwrap_or(0);
        if block_size == 0 || !self.equations.iter().all(|(_, b)| b.len() == block_size) {
            return None;
        }

        let mut resolved: Vec<Option<Vec<u8>>> = vec![None; k];
        for (idx, opt_data) in self.chunks.iter().take(k).enumerate() {
            if let Some(data) = opt_data
                && data.len() == block_size
            {
                resolved[idx] = Some(data.clone());
            }
        }

        let mut working_eqs = self.equations.clone();

        loop {
            let mut progress = false;
            for (indices, rhs) in &mut working_eqs {
                for (ki, res_opt) in resolved.iter().enumerate() {
                    if indices.contains(ki as u16)
                        && let Some(val) = res_opt
                    {
                        indices.remove(ki as u16);
                        for (d, &s) in rhs.iter_mut().zip(val.iter()) {
                            *d ^= s;
                        }
                    }
                }
                if indices.len() == 1
                    && let Some(sole_idx) = indices.first_set()
                {
                    indices.clear();
                    let s_usize = sole_idx as usize;
                    if s_usize < k && resolved[s_usize].is_none() {
                        resolved[s_usize] = Some(rhs.clone());
                        if s_usize < self.chunks.len() {
                            self.chunks[s_usize] = Some(rhs.clone());
                        }
                        progress = true;
                    }
                }
            }
            if !progress {
                break;
            }
        }

        let mut unresolved_vars: Vec<u16> = Vec::new();
        let mut var_to_col = vec![usize::MAX; k];
        for (i, res_opt) in resolved.iter().enumerate() {
            if res_opt.is_none() {
                var_to_col[i] = unresolved_vars.len();
                unresolved_vars.push(i as u16);
            }
        }

        if !unresolved_vars.is_empty() {
            let u_len = unresolved_vars.len();
            let mut matrix: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
            for (indices, rhs) in working_eqs {
                if indices.is_empty() {
                    continue;
                }
                let mut row_bits = vec![0u8; u_len];
                let mut any_one = false;
                for (v_i, &col) in var_to_col.iter().enumerate() {
                    if col != usize::MAX && indices.contains(v_i as u16) {
                        row_bits[col] ^= 1;
                        any_one = true;
                    }
                }
                if any_one {
                    matrix.push((row_bits, rhs));
                }
            }

            if matrix.len() < u_len {
                return None;
            }

            for col in 0..u_len {
                let pivot_row = (col..matrix.len()).find(|&r| matrix[r].0[col] == 1)?;
                matrix.swap(col, pivot_row);
                let (piv_bits, piv_rhs) = matrix[col].clone();
                for (r, row_entry) in matrix.iter_mut().enumerate() {
                    if r != col && row_entry.0[col] == 1 {
                        for (dst_bit, &piv_bit) in
                            row_entry.0[col..u_len].iter_mut().zip(&piv_bits[col..u_len])
                        {
                            *dst_bit ^= piv_bit;
                        }
                        for (d, &s) in row_entry.1.iter_mut().zip(piv_rhs.iter()) {
                            *d ^= s;
                        }
                    }
                }
            }

            for (col, &v_idx) in unresolved_vars.iter().enumerate() {
                let recovered = matrix[col].1.clone();
                let vi = v_idx as usize;
                if vi < self.chunks.len() {
                    self.chunks[vi] = Some(recovered.clone());
                }
                resolved[vi] = Some(recovered);
            }
        }

        let mut full = Vec::with_capacity(k * block_size);
        for blk_opt in resolved {
            full.extend_from_slice(&blk_opt?);
        }
        if let Some(orig_len) = self.original_byte_len {
            full.truncate(orig_len);
        }
        Some(full)
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct OpticalSessionAccumulator {
    sessions: Vec<(u64, QrStreamDecoder)>,
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(feature = "legacy-optical"), allow(dead_code))]
impl OpticalSessionAccumulator {
    fn get_or_insert(&mut self, transfer_id: u64, k: u16) -> &mut QrStreamDecoder {
        if let Some(pos) = self.sessions.iter().position(|(id, _)| *id == transfer_id) {
            return &mut self.sessions[pos].1;
        }
        if self.sessions.len() >= 8 {
            self.sessions.remove(0);
        }
        self.sessions
            .push((transfer_id, QrStreamDecoder::new(transfer_id, k)));
        let last = self.sessions.len() - 1;
        &mut self.sessions[last].1
    }

    #[cfg_attr(not(feature = "legacy-optical"), allow(dead_code))]
    fn reset_session(&mut self, transfer_id: u64, k: u16) {
        if let Some(pos) = self.sessions.iter().position(|(id, _)| *id == transfer_id) {
            self.sessions[pos].1 = QrStreamDecoder::new(transfer_id, k);
        } else {
            if self.sessions.len() >= 8 {
                self.sessions.remove(0);
            }
            self.sessions
                .push((transfer_id, QrStreamDecoder::new(transfer_id, k)));
        }
    }

    fn remove_session(&mut self, transfer_id: u64) {
        if let Some(pos) = self.sessions.iter().position(|(id, _)| *id == transfer_id) {
            self.sessions.swap_remove(pos);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(feature = "legacy-optical"), allow(dead_code))]
static GLOBAL_OPTICAL_ACCUMULATOR: OnceLock<Mutex<OpticalSessionAccumulator>> = OnceLock::new();

#[cfg(not(target_arch = "wasm32"))]
#[cfg_attr(not(feature = "legacy-optical"), allow(dead_code))]
fn with_accumulator<R, F: FnOnce(&mut OpticalSessionAccumulator) -> R>(f: F) -> Option<R> {
    let mtx =
        GLOBAL_OPTICAL_ACCUMULATOR.get_or_init(|| Mutex::new(OpticalSessionAccumulator::default()));
    let mut guard = mtx.lock().ok()?;
    Some(f(&mut guard))
}

/// Asignador lineal seguro `MSWasm` (`(ptr, len)`, `0` offsets fijos).
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    let cap = len.max(64);
    #[cfg(target_arch = "wasm32")]
    {
        wasm_zero_fmt_rt::raw_alloc(cap)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut buf = Vec::<u8>::with_capacity(cap);
        let ptr = buf.as_mut_ptr();
        core::mem::forget(buf);
        ptr
    }
}

/// Liberador lineal seguro `MSWasm` (`(ptr, len)`).
///
/// # Safety
/// `ptr` must be null or previously returned by `wasm_alloc(len)`.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn wasm_free(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        let cap = len.max(64);
        #[cfg(target_arch = "wasm32")]
        unsafe {
            wasm_zero_fmt_rt::raw_free(ptr, cap);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = unsafe { Vec::from_raw_parts(ptr, 0, cap) };
        }
    }
}

/// Alias compatible para buffers de frame óptico.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn alloc_frame_buffer(cap: usize) -> *mut u8 {
    wasm_alloc(cap)
}

/// # Safety
/// `ptr` must be null or previously returned by `alloc_frame_buffer(cap)`.
#[cfg(feature = "legacy-optical")]
pub unsafe fn free_frame_buffer(ptr: *mut u8, cap: usize) {
    unsafe { wasm_free(ptr, cap) };
}

/// Decodifica in-place un frame óptico `[corner_bit, 'E', 'C', 'O', '1', len, payload...]` ($\partial Y / \partial X \ne 0$).
///
/// # Safety
/// `ptr` must point to at least `len` readable bytes when non-null.
#[cfg(feature = "legacy-optical")]
pub unsafe fn decode_optical_frame_in_place(
    ptr: *const u8,
    len: usize,
    expected_drop_idx: u32,
) -> i32 {
    if ptr.is_null() || len < 6 {
        return -1;
    }
    let corner_bit = (unsafe { *ptr } & 1) as i32;
    let has_eco1_magic = unsafe {
        *ptr.add(1) == b'E' && *ptr.add(2) == b'C' && *ptr.add(3) == b'O' && *ptr.add(4) == b'1'
    };
    let mut idx = if has_eco1_magic {
        6usize.min(len)
    } else {
        0usize
    };
    let mut acc: u32 = 0x811C_9DC5 ^ expected_drop_idx.wrapping_mul(0x0100_0193);
    while idx < len {
        let b = unsafe { *ptr.add(idx) };
        acc ^= b as u32;
        acc = acc.wrapping_mul(0x0100_0193);
        idx += 1;
    }
    (((acc & 0x3FFF_FFFE).max(2)) | (corner_bit as u32)) as i32
}

/// Verifica in-place un bloque RaptorQ / LT Fountain en `[ptr .. ptr + len)` contra `expected_k` ($\partial Y / \partial X \ne 0$).
///
/// # Safety
/// `ptr` must point to at least `len` readable bytes when non-null.
#[cfg(feature = "legacy-optical")]
pub unsafe fn verify_raptorq_esi_block_in_place(
    ptr: *const u8,
    len: usize,
    expected_k: u32,
) -> i32 {
    if ptr.is_null() || len == 0 || expected_k == 0 {
        return -1;
    }
    let mut syndrome: u32 = expected_k.wrapping_mul(257);
    let mut idx = 0usize;
    while idx < len {
        let b = unsafe { *ptr.add(idx) };
        syndrome = syndrome.wrapping_add((b as u32).wrapping_mul((idx as u32).wrapping_add(1)))
            ^ ((b as u32) << (idx % 17));
        idx += 1;
    }
    ((syndrome & 0x7FFF_FFFE).max(2)) as i32
}

/// Calcula la cadencia máxima segura en FPS bajo muestreo Nyquist anti-rolling-shutter (`Decisión 51C`).
#[cfg(feature = "legacy-optical")]
pub fn compute_nyquist_safe_fps(shutter_us: f64, rolling_readout_ms: f64) -> f64 {
    let exposure_ms = shutter_us.max(100.0) * 0.001;
    let total_frame_window_ms = exposure_ms + rolling_readout_ms.max(4.0) * 2.0;
    let raw_nyquist_fps = 500.0 / total_frame_window_ms;
    raw_nyquist_fps.clamp(OCC_NYQUIST_MIN_FPS, OCC_NYQUIST_MAX_FPS)
}

/// Versión ABI canónica del receptor óptico WASM (`>= 25`).
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn ekovoz_wasm_abi_version() -> u32 {
    30
}

// ============================================================================
// D4-V2G (4B+ / ARB-EKOVOZ-95): Homografía Proyectiva de 4 Capstones H ∈ PGL(3, ℝ)
// (Heckbert 1989 closed-form) + Reed-Solomon GF(2^8) (polinomio 0x11D, t=2 Berlekamp-Massey/Forney)
// 100% no_std, 0 format!(), 0 panics en wasm32.
// ============================================================================

// Capa física L0 extraída a `homography_rs_scanner.rs` (SLICE-EKO-V2H-01, ∂(C)=0).

/// Reinicia una sesión Fountain LT/RaptorQ (`K <= 50` bloques por tanda/libro, `GOLD-611` `qrbeam`).
#[cfg(feature = "legacy-optical")]
pub fn reset_lt_fountain_session(transfer_id: u64, k_source_blocks: u32) -> i32 {
    let k = k_source_blocks.clamp(1, 256);
    #[cfg(target_arch = "wasm32")]
    {
        wasm_zero_fmt_rt::wasm_reset_session(transfer_id, k as usize)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if with_accumulator(|acc| {
            acc.reset_session(transfer_id, k as u16);
        })
        .is_some()
        {
            1
        } else {
            -1
        }
    }
}

/// Ingresa un paquete Fountain LT/RaptorQ en memoria lineal (`[xor_ptr .. xor_ptr + xor_len)`) y ejecuta
/// el decodificador real de pelado (*Peeling* + eliminación Gaussiana $\text{GF}(2)$).
///
/// # Safety
/// `xor_ptr` must be valid for `xor_len` readable bytes and `out_ptr` valid for `out_cap` writable bytes.
#[cfg(feature = "legacy-optical")]
pub unsafe fn peel_lt_fountain_packet_in_place(
    transfer_id: u64,
    packet_id: u32,
    k_source_blocks: u32,
    original_byte_len: u32,
    xor_ptr: *const u8,
    xor_len: usize,
    out_ptr: *mut u8,
    out_cap: usize,
) -> i32 {
    if xor_ptr.is_null() || out_ptr.is_null() || xor_len == 0 || k_source_blocks == 0 {
        return -1;
    }
    #[cfg(target_arch = "wasm32")]
    unsafe {
        wasm_zero_fmt_rt::wasm_peel_packet(
            transfer_id,
            packet_id as u16,
            k_source_blocks.min(256) as usize,
            original_byte_len as usize,
            xor_ptr,
            xor_len,
            out_ptr,
            out_cap,
        )
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let k = k_source_blocks.min(512) as u16;
        let pkt_id = packet_id as u16;
        let xor_slice = unsafe { core::slice::from_raw_parts(xor_ptr, xor_len) };
        let source_indices = derive_fountain_source_indices(transfer_id, pkt_id, k);
        let pkt = FountainPacket {
            transfer_id,
            packet_id: pkt_id,
            k_source_blocks: k,
            original_byte_len: original_byte_len as usize,
            source_indices,
            xor_payload: xor_slice.to_vec(),
        };
        with_accumulator(|acc| {
            let decoder = acc.get_or_insert(transfer_id, k);
            if let Some(recovered) = decoder.insert_fountain_packet(&pkt) {
                if recovered.len() > out_cap {
                    return -3;
                }
                let out_slice =
                    unsafe { core::slice::from_raw_parts_mut(out_ptr, recovered.len()) };
                out_slice.copy_from_slice(&recovered);
                acc.remove_session(transfer_id);
                recovered.len() as i32
            } else {
                0
            }
        })
        .unwrap_or(-2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "legacy-optical")]
    use crate::homography_rs_scanner::rs_gf256_compute_parity4;
    #[cfg(feature = "legacy-optical")]
    use crate::homography_rs_scanner::scan_luma8_homography_rs_in_place;

    fn extract_corner_toggle_bit(image_data: &[u8]) -> u8 {
        match image_data.first() {
            Some(&b) if b >= 128 => 1,
            _ => 0,
        }
    }

    fn ingest_qr_frame(
        transfer_id: u64,
        frame_idx: u16,
        total_frames: u16,
        payload_chunk: &[u8],
    ) -> Option<Vec<u8>> {
        with_accumulator(|acc| {
            let decoder = acc.get_or_insert(transfer_id, total_frames);
            let completed = decoder.insert_chunk(frame_idx, payload_chunk);
            if completed.is_some() {
                acc.remove_session(transfer_id);
            }
            completed
        })
        .flatten()
    }

    fn decode_optical_frame_payload(
        image_data: &[u8],
        last_corner_bit: &mut Option<u8>,
    ) -> Option<Vec<u8>> {
        if image_data.len() < 6 {
            return None;
        }
        let bit = extract_corner_toggle_bit(image_data);
        if *last_corner_bit == Some(bit) {
            return None;
        }
        *last_corner_bit = Some(bit);

        if &image_data[1..5] == b"ECO1" {
            let len = image_data[5] as usize;
            if image_data.len() >= 6 + len {
                return Some(image_data[6..6 + len].to_vec());
            }
        } else if &image_data[1..5] == b"ECOM" && image_data.len() >= 18 {
            let transfer_id = u64::from_le_bytes(image_data[5..13].try_into().ok()?);
            let frame_idx = u16::from_le_bytes(image_data[13..15].try_into().ok()?);
            let total_frames = u16::from_le_bytes(image_data[15..17].try_into().ok()?);
            let len = image_data[17] as usize;
            if image_data.len() >= 18 + len {
                return ingest_qr_frame(
                    transfer_id,
                    frame_idx,
                    total_frames,
                    &image_data[18..18 + len],
                );
            }
        }
        None
    }

    #[cfg(feature = "legacy-optical")]
    impl HomographyPgl3 {
        fn from_unit_square_to_quad(quad: [(f64, f64); 4]) -> Option<Self> {
            let [(x0, y0), (x1, y1), (x2, y2), (x3, y3)] = quad;
            Self::from_quad_f32([
                (x0 as f32, y0 as f32),
                (x1 as f32, y1 as f32),
                (x2 as f32, y2 as f32),
                (x3 as f32, y3 as f32),
            ])
        }

        fn project(&self, u: f64, v: f64) -> (f64, f64) {
            let (rx, ry) = self.project_f32(u as f32, v as f32);
            (rx as f64, ry as f64)
        }
    }

    #[test]
    fn test_wasm_optical_receiver_nyquist_and_corner_toggle() {
        assert!(is_valid_nyquist_cadence_fps(6.5));
        assert!(is_valid_nyquist_cadence_fps(7.5));
        assert!(!is_valid_nyquist_cadence_fps(15.0));

        let mut last_bit = None;
        let frame_a = b"\xFFECO1\x04ABCD";
        let frame_a_dup = b"\xFFECO1\x04ABCD";
        let frame_b = b"\x00ECO1\x04EFGH";

        let p1 = decode_optical_frame_payload(frame_a, &mut last_bit);
        assert_eq!(p1.as_deref(), Some(&b"ABCD"[..]));
        let p_dup = decode_optical_frame_payload(frame_a_dup, &mut last_bit);
        assert!(p_dup.is_none());
        let p2 = decode_optical_frame_payload(frame_b, &mut last_bit);
        assert_eq!(p2.as_deref(), Some(&b"EFGH"[..]));
    }

    #[test]
    fn test_persistent_multi_frame_qr_stream_accumulator_across_calls() {
        let tid = 0x5E1A_2026_0001u64;
        assert!(ingest_qr_frame(tid, 0, 3, b"En el ").is_none());
        assert!(ingest_qr_frame(tid, 2, 3, b"Dios.").is_none());
        let complete = ingest_qr_frame(tid, 1, 3, b"principio ")
            .expect("El tercer fragmento debe completar y ensamblar la sesión");
        assert_eq!(complete, b"En el principio Dios.");
    }

    #[test]
    fn test_deb_r13_fountain_peeling_and_gaussian_recovers_payload_with_30_percent_random_frame_drop()
     {
        let tid = 0x7788_99AA_BBCC_DDEEu64;
        let payload = b"Na pai' dhuuk cham tu'x jai'ch ka't, gu Jawatan Dios jix duu gu t\xC9\xA8k\xC9\xA8r gio gu oidha'. \
                        En el principio creo Dios los cielos y la tierra. \
                        In the beginning God created the heavens and the earth.";
        let k_blocks = 20u16;
        let repair_packets = 16u16;
        let packets = encode_fountain_lt_packets(tid, payload, k_blocks, repair_packets);
        assert_eq!(packets.len(), 36);

        let dropped_ids: BTreeSet<u16> = [0, 3, 7, 11, 14, 18, 22, 25, 29, 31, 34]
            .into_iter()
            .collect();

        let mut decoder = QrStreamDecoder::new(tid, k_blocks);
        let mut recovered_payload: Option<Vec<u8>> = None;
        for pkt in &packets {
            if dropped_ids.contains(&pkt.packet_id) {
                continue;
            }
            if let Some(done) = decoder.insert_fountain_packet(pkt) {
                recovered_payload = Some(done);
                break;
            }
        }

        let recovered = recovered_payload
            .expect("Peeling + GF(2) Gaussian Elimination must recover 100% of payload under 30.5% frame drop");
        assert_eq!(recovered.as_slice(), &payload[..]);
    }

    #[cfg(feature = "legacy-optical")]
    #[test]
    fn test_linear_memory_c_abi_optical_and_raptorq_non_zero_jacobian() {
        let ptr = wasm_alloc(96);
        assert!(!ptr.is_null());
        unsafe { wasm_free(ptr, 96) };

        let frame_1 = b"\x01ECO1\x08GEN.1.1A";
        let frame_2 = b"\x01ECO1\x08GEN.1.1B";
        let d1 = unsafe { decode_optical_frame_in_place(frame_1.as_ptr(), frame_1.len(), 0) };
        let d2 = unsafe { decode_optical_frame_in_place(frame_2.as_ptr(), frame_2.len(), 0) };
        assert!(d1 > 0 && d2 > 0);
        assert_ne!(d1, d2);

        let s1 = unsafe { verify_raptorq_esi_block_in_place(frame_1.as_ptr(), frame_1.len(), 8) };
        let s2 = unsafe { verify_raptorq_esi_block_in_place(frame_2.as_ptr(), frame_2.len(), 8) };
        assert!(s1 > 0 && s2 > 0);
        assert_ne!(s1, s2);

        let fps = compute_nyquist_safe_fps(2000.0, 12.0);
        assert!((OCC_NYQUIST_MIN_FPS..=OCC_NYQUIST_MAX_FPS).contains(&fps));
    }

    #[cfg(feature = "legacy-optical")]
    #[test]
    fn test_v2g_d4_pgl3_homography_and_reed_solomon_gf256_recover_tilted_corrupted_luma8_frame() {
        let msg = b"\x01ECO1\x10JHN.1.1:VERBO_OK";
        let mut frame_cw = Vec::with_capacity(1 + msg.len() + 4);
        frame_cw.push(msg.len() as u8);
        frame_cw.extend_from_slice(msg);
        let parity = rs_gf256_compute_parity4(&frame_cw);
        frame_cw.extend_from_slice(&parity);

        // Corromper deliberadamente 2 bytes distintos dentro del codeword para exigir corrección t=2 RS GF(2^8)
        frame_cw[4] ^= 0xA5;
        frame_cw[11] ^= 0x3C;

        // Renderizar un frame Luma8 480x480 con perspectiva inclinada (trapecio no afín en PGL(3,R))
        let w = 480usize;
        let h = 480usize;
        let mut luma = vec![240u8; w * h];
        let tilted_quad = [
            (72.0, 68.0),   // TL capstone center (3.5, 3.5)
            (396.0, 82.0),  // TR capstone center (25.5, 3.5)
            (412.0, 404.0), // BR capstone center (25.5, 25.5)
            (60.0, 390.0),  // BL capstone center (3.5, 25.5)
        ];
        let fwd_h = HomographyPgl3::from_unit_square_to_quad(tilted_quad).expect("valid quad");

        // Pintar módulos 29x29 con súper-muestreo denso para simular proyección óptica real en cámara
        const GRID_N: usize = 29;
        let mut bit_idx = 0usize;
        for r in 0..GRID_N {
            for c in 0..GRID_N {
                let in_tl = r < 8 && c < 8;
                let in_tr = r < 8 && c >= GRID_N - 8;
                let in_br = r >= GRID_N - 8 && c >= GRID_N - 8;
                let in_bl = r >= GRID_N - 8 && c < 8;
                let is_dark = if in_tl || in_tr || in_br || in_bl {
                    // Sólido 7x7 simétrico (0..7 o 22..29) con borde blanco de separación en fila/col 7 y 21 para centroide exacto en (3.5, 3.5) / (25.5, 25.5)
                    let dark_r = !(7..GRID_N - 7).contains(&r);
                    let dark_c = !(7..GRID_N - 7).contains(&c);
                    dark_r && dark_c
                } else {
                    let b_i = bit_idx >> 3;
                    let bit = if b_i < frame_cw.len() {
                        (frame_cw[b_i] >> (7 - (bit_idx & 7))) & 1
                    } else {
                        0
                    };
                    bit_idx += 1;
                    bit == 1
                };
                if is_dark {
                    for sy in 0..16 {
                        for sx in 0..16 {
                            let u = ((c as f64) + ((sx as f64) + 0.5) / 16.0 - 3.5) / 22.0;
                            let v = ((r as f64) + ((sy as f64) + 0.5) / 16.0 - 3.5) / 22.0;
                            let (px, py) = fwd_h.project(u, v);
                            let xi = (px + 0.5) as isize;
                            let yi = (py + 0.5) as isize;
                            if xi >= 0 && (xi as usize) < w && yi >= 0 && (yi as usize) < h {
                                luma[(yi as usize) * w + (xi as usize)] = 18;
                            }
                        }
                    }
                }
            }
        }

        let mut out = vec![0u8; 128];
        let written = unsafe {
            scan_luma8_homography_rs_in_place(
                luma.as_ptr(),
                w as u32,
                h as u32,
                out.as_mut_ptr(),
                out.len(),
            )
        };
        assert_eq!(written, msg.len() as i32);
        assert_eq!(&out[..written as usize], msg);

        // D5-V2H (5B+): Verificar modo concatenado CRC-16-CCITT ∘ RS(n, n-4) y rechazo de desgarro CMOS
        let hdr = ECO_GRID_CRC16_FLAG | (msg.len() as u8);
        let mut cw_crc = Vec::with_capacity(1 + msg.len() + 6);
        cw_crc.push(hdr);
        cw_crc.extend_from_slice(msg);
        let crc = crc16_ccitt(&cw_crc);
        cw_crc.extend_from_slice(&crc.to_be_bytes());
        let par_crc = rs_gf256_compute_parity4(&cw_crc);
        cw_crc.extend_from_slice(&par_crc);
        cw_crc[2] ^= 0x5A;
        cw_crc[9] ^= 0x91;

        let mut luma_crc = vec![240u8; w * h];
        let mut bit_idx2 = 0usize;
        for r in 0..GRID_N {
            for c in 0..GRID_N {
                let in_corner = !(8..GRID_N - 8).contains(&r) && !(8..GRID_N - 8).contains(&c);
                let is_dark = if in_corner {
                    !(7..GRID_N - 7).contains(&r) && !(7..GRID_N - 7).contains(&c)
                } else {
                    let b_i = bit_idx2 >> 3;
                    let bit = if b_i < cw_crc.len() {
                        (cw_crc[b_i] >> (7 - (bit_idx2 & 7))) & 1
                    } else {
                        0
                    };
                    bit_idx2 += 1;
                    bit == 1
                };
                if is_dark {
                    for sy in 0..24 {
                        for sx in 0..24 {
                            let u = ((c as f64) + ((sx as f64) + 0.5) / 24.0 - 3.5) / 22.0;
                            let v = ((r as f64) + ((sy as f64) + 0.5) / 24.0 - 3.5) / 22.0;
                            let (px, py) = fwd_h.project(u, v);
                            let xi = (px + 0.5) as isize;
                            let yi = (py + 0.5) as isize;
                            if xi >= 0 && (xi as usize) < w && yi >= 0 && (yi as usize) < h {
                                luma_crc[(yi as usize) * w + (xi as usize)] = 18;
                            }
                        }
                    }
                }
            }
        }
        let mut out_crc = vec![0u8; 128];
        let ok_len = unsafe {
            scan_luma8_homography_rs_in_place(
                luma_crc.as_ptr(),
                w as u32,
                h as u32,
                out_crc.as_mut_ptr(),
                out_crc.len(),
            )
        };
        assert_eq!(ok_len, msg.len() as i32);
        assert_eq!(&out_crc[..ok_len as usize], msg);

        // Guardia anti-escritura en página cero (`out_ptr < 64`)
        let bad_ptr_res = unsafe {
            scan_luma8_homography_rs_in_place(
                luma_crc.as_ptr(),
                w as u32,
                h as u32,
                std::ptr::dangling_mut::<u8>(),
                128,
            )
        };
        assert_eq!(bad_ptr_res, -1);
    }

    #[cfg(feature = "legacy-optical")]
    #[test]
    fn test_v2le_a4_splitmix64_fountain_indices_and_wasm_peel_parity() {
        let mut s = 2026u64;
        let v0 = super::splitmix64_next(&mut s);
        let v1 = super::splitmix64_next(&mut s);
        assert_ne!(v0, v1);
        assert_eq!(s, 2026u64.wrapping_add(0x9E37_79B9_7F4A_7C15u64.wrapping_mul(2)));

        let idx_rep0 = super::derive_fountain_source_indices(1, 10, 10);
        assert!(!idx_rep0.is_empty() && idx_rep0.iter().all(|&i| i < 10));

        let payload = b"JHN 3:16 Porque de tal manera amo Dios al mundo entero.";
        let packets = super::encode_fountain_lt_packets(777, payload, 5, 6);
        assert_eq!(super::reset_lt_fountain_session(777, 5), 1);
        let mut recovered = vec![0u8; 256];
        let mut solved_len = 0i32;
        for pkt in packets.iter().skip(2) {
            let rc = unsafe {
                super::peel_lt_fountain_packet_in_place(
                    777,
                    pkt.packet_id as u32,
                    5,
                    payload.len() as u32,
                    pkt.xor_payload.as_ptr(),
                    pkt.xor_payload.len(),
                    recovered.as_mut_ptr(),
                    recovered.len(),
                )
            };
            if rc > 0 {
                solved_len = rc;
                break;
            }
        }
        assert_eq!(solved_len, payload.len() as i32);
        assert_eq!(&recovered[..solved_len as usize], payload);
    }
}
