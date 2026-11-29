//! @req[BIB-V2-14] Verificador `Ed25519` (`RFC 8032` + `FIPS 180-4 SHA-512`) soberano `no_std`
//! libre de tablas precomputadas estáticas, libre de `u128` (`__multi3`) y libre de desenrollado de bucles.
//! Utiliza limbs `[i64; 16]` estilo `TweetNaCl` (`Bernstein et al.`) e instrucciones `i64` nativas WASM MVP,
//! adición completa unificada en coordenadas extendidas de Twisted Edwards (`Hisil et al. 2008`, $a = -1$)
//! y verificación cofactorizada $[8]([S]B) = [8](R + [k]A)$ sobre $\mathbb{F}_{2^{255}-19}$.

use core::hint::black_box;

const SHA512_H0: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];

const SHA512_K: [u64; 80] = [
    0x428a2f98d728ae22,
    0x7137449123ef65cd,
    0xb5c0fbcfec4d3b2f,
    0xe9b5dba58189dbbc,
    0x3956c25bf348b538,
    0x59f111f1b605d019,
    0x923f82a4af194f9b,
    0xab1c5ed5da6d8118,
    0xd807aa98a3030242,
    0x12835b0145706fbe,
    0x243185be4ee4b28c,
    0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f,
    0x80deb1fe3b1696b1,
    0x9bdc06a725c71235,
    0xc19bf174cf692694,
    0xe49b69c19ef14ad2,
    0xefbe4786384f25e3,
    0x0fc19dc68b8cd5b5,
    0x240ca1cc77ac9c65,
    0x2de92c6f592b0275,
    0x4a7484aa6ea6e483,
    0x5cb0a9dcbd41fbd4,
    0x76f988da831153b5,
    0x983e5152ee66dfab,
    0xa831c66d2db43210,
    0xb00327c898fb213f,
    0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2,
    0xd5a79147930aa725,
    0x06ca6351e003826f,
    0x142929670a0e6e70,
    0x27b70a8546d22ffc,
    0x2e1b21385c26c926,
    0x4d2c6dfc5ac42aed,
    0x53380d139d95b3df,
    0x650a73548baf63de,
    0x766a0abb3c77b2a8,
    0x81c2c92e47edaee6,
    0x92722c851482353b,
    0xa2bfe8a14cf10364,
    0xa81a664bbc423001,
    0xc24b8b70d0f89791,
    0xc76c51a30654be30,
    0xd192e819d6ef5218,
    0xd69906245565a910,
    0xf40e35855771202a,
    0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8,
    0x1e376c085141ab53,
    0x2748774cdf8eeb99,
    0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63,
    0x4ed8aa4ae3418acb,
    0x5b9cca4f7763e373,
    0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc,
    0x78a5636f43172f60,
    0x84c87814a1f0ab72,
    0x8cc702081a6439ec,
    0x90befffa23631e28,
    0xa4506cebde82bde9,
    0xbef9a3f7b2c67915,
    0xc67178f2e372532b,
    0xca273eceea26619c,
    0xd186b8c721c0c207,
    0xeada7dd6cde0eb1e,
    0xf57d4f7fee6ed178,
    0x06f067aa72176fba,
    0x0a637dc5a2c898a6,
    0x113f9804bef90dae,
    0x1b710b35131c471b,
    0x28db77f523047d84,
    0x32caab7b40c72493,
    0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6,
    0x597f299cfc657e2a,
    0x5fcb6fab3ad6faec,
    0x6c44198c4a475817,
];

/// Orden primo del subgrupo $L = 2^{252} + 27742317777372353535851937790883648493$ en little-endian.
const L_SCALAR_LE: [u8; 32] = [
    0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10,
];

const EXP_P_MINUS_2_LE: [u8; 32] = [
    0xeb, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f,
];

const EXP_P_MINUS_5_DIV_8_LE: [u8; 32] = [
    0xfd, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x0f,
];

const EXP_P_MINUS_1_DIV_4_LE: [u8; 32] = [
    0xfb, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x1f,
];

#[inline]
fn copy_bytes(dst: &mut [u8], src: &[u8]) {
    let n = dst.len().min(src.len());
    let mut i = 0usize;
    while i < n {
        if let (Some(d), Some(&s)) = (dst.get_mut(i), src.get(i)) {
            *d = s;
        }
        i += 1;
    }
}

pub struct Sha512State {
    h: [u64; 8],
    buf: [u8; 128],
    buf_len: usize,
    total_bytes: u64,
}

impl Default for Sha512State {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha512State {
    pub const fn new() -> Self {
        Self {
            h: SHA512_H0,
            buf: [0u8; 128],
            buf_len: 0,
            total_bytes: 0,
        }
    }

    #[inline(never)]
    pub fn update(&mut self, data: &[u8]) {
        self.total_bytes = self.total_bytes.wrapping_add(data.len() as u64);
        for &b in data {
            self.buf[self.buf_len & 127] = b;
            self.buf_len += 1;
            if self.buf_len == 128 {
                let block = self.buf;
                self.compress_block(&block);
                self.buf_len = 0;
            }
        }
    }

    #[inline(never)]
    pub fn finalize(mut self) -> [u8; 64] {
        let bit_len_lo = self.total_bytes.wrapping_mul(8);
        let bit_len_hi = self.total_bytes >> 61;

        self.buf[self.buf_len & 127] = 0x80;
        self.buf_len += 1;

        if self.buf_len > 112 {
            while self.buf_len < 128 {
                self.buf[self.buf_len & 127] = 0;
                self.buf_len += 1;
            }
            let block = self.buf;
            self.compress_block(&block);
            self.buf_len = 0;
        }
        while self.buf_len < 112 {
            self.buf[self.buf_len & 127] = 0;
            self.buf_len += 1;
        }
        if let Some(dst) = self.buf.get_mut(112..120) {
            copy_bytes(dst, &bit_len_hi.to_be_bytes());
        }
        if let Some(dst) = self.buf.get_mut(120..128) {
            copy_bytes(dst, &bit_len_lo.to_be_bytes());
        }
        let final_block = self.buf;
        self.compress_block(&final_block);

        let mut out = [0u8; 64];
        let n8 = black_box(8usize);
        let mut i = 0usize;
        while i < n8 {
            let mi = i & 7;
            let be = self.h[mi].to_be_bytes();
            let mut k = 0usize;
            while k < 8 {
                let mk = k & 7;
                out[(mi * 8 + mk) & 63] = be[mk];
                k += 1;
            }
            i += 1;
        }
        out
    }

    #[inline(never)]
    fn compress_block(&mut self, block: &[u8; 128]) {
        let mut w = [0u64; 128];
        let n16 = black_box(16usize);
        let n80 = black_box(80usize);
        let mut i = 0usize;
        while i < n16 {
            let mi = i & 15;
            let off = mi * 8;
            w[mi] = u64::from_be_bytes([
                block[off & 127],
                block[(off + 1) & 127],
                block[(off + 2) & 127],
                block[(off + 3) & 127],
                block[(off + 4) & 127],
                block[(off + 5) & 127],
                block[(off + 6) & 127],
                block[(off + 7) & 127],
            ]);
            i += 1;
        }
        while i < n80 {
            let mi = i & 127;
            let x = w[(i.wrapping_sub(15)) & 127];
            let s0 = x.rotate_right(1) ^ x.rotate_right(8) ^ (x >> 7);
            let y = w[(i.wrapping_sub(2)) & 127];
            let s1 = y.rotate_right(19) ^ y.rotate_right(61) ^ (y >> 6);
            w[mi] = w[(i.wrapping_sub(16)) & 127]
                .wrapping_add(s0)
                .wrapping_add(w[(i.wrapping_sub(7)) & 127])
                .wrapping_add(s1);
            i += 1;
        }

        let mut a = self.h[0];
        let mut b = self.h[1];
        let mut c = self.h[2];
        let mut d = self.h[3];
        let mut e = self.h[4];
        let mut f = self.h[5];
        let mut g = self.h[6];
        let mut h = self.h[7];

        let mut r = 0usize;
        while r < n80 {
            let sum1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ ((!e) & g);
            let kv = SHA512_K.get(r).copied().unwrap_or(0);
            let t1 = h
                .wrapping_add(sum1)
                .wrapping_add(ch)
                .wrapping_add(kv)
                .wrapping_add(w[r & 127]);
            let sum0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = sum0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
            r += 1;
        }

        self.h[0] = self.h[0].wrapping_add(a);
        self.h[1] = self.h[1].wrapping_add(b);
        self.h[2] = self.h[2].wrapping_add(c);
        self.h[3] = self.h[3].wrapping_add(d);
        self.h[4] = self.h[4].wrapping_add(e);
        self.h[5] = self.h[5].wrapping_add(f);
        self.h[6] = self.h[6].wrapping_add(g);
        self.h[7] = self.h[7].wrapping_add(h);
    }
}

type Fe = [i64; 16];

const FE_ZERO: Fe = [0; 16];
const FE_ONE: Fe = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

#[inline]
fn fe_from_u32(v: u32) -> Fe {
    let mut out = FE_ZERO;
    out[0] = (v & 0xffff) as i64;
    out[1] = (v >> 16) as i64;
    out
}

#[inline(never)]
fn car25519(o: &mut Fe) {
    let n16 = black_box(16usize);
    let mut i = 0usize;
    while i < n16 {
        let m = i & 15;
        o[m] += 1 << 16;
        let c = o[m] >> 16;
        if m < 15 {
            o[(m + 1) & 15] += c - 1;
        } else {
            o[0] += 38 * (c - 1);
        }
        o[m] -= c << 16;
        i += 1;
    }
}

#[inline(never)]
fn fe_add(a: &Fe, b: &Fe) -> Fe {
    let mut out = FE_ZERO;
    let n16 = black_box(16usize);
    let mut i = 0usize;
    while i < n16 {
        let m = i & 15;
        out[m] = a[m] + b[m];
        i += 1;
    }
    out
}

#[inline(never)]
fn fe_sub(a: &Fe, b: &Fe) -> Fe {
    let mut out = FE_ZERO;
    let n16 = black_box(16usize);
    let mut i = 0usize;
    while i < n16 {
        let m = i & 15;
        out[m] = a[m] - b[m];
        i += 1;
    }
    out
}

#[inline]
fn fe_neg(a: &Fe) -> Fe {
    fe_sub(&FE_ZERO, a)
}

#[inline(never)]
fn fe_mul(a: &Fe, b: &Fe) -> Fe {
    let mut t = [0i64; 32];
    let n16 = black_box(16usize);
    let mut i = 0usize;
    while i < n16 {
        let ai = a[i & 15];
        let mut j = 0usize;
        while j < n16 {
            t[((i & 15) + (j & 15)) & 31] += ai * b[j & 15];
            j += 1;
        }
        i += 1;
    }
    let n15 = black_box(15usize);
    let mut k = 0usize;
    while k < n15 {
        let mk = k & 15;
        t[mk] += 38 * t[(mk + 16) & 31];
        k += 1;
    }
    let mut out = FE_ZERO;
    let mut m = 0usize;
    while m < n16 {
        out[m & 15] = t[m & 15];
        m += 1;
    }
    car25519(&mut out);
    car25519(&mut out);
    car25519(&mut out);
    out
}

#[inline]
fn fe_sq(a: &Fe) -> Fe {
    fe_mul(a, a)
}

#[inline(never)]
fn fe_pow_le(base: &Fe, exp_le: &[u8; 32]) -> Fe {
    let mut result = FE_ONE;
    let mut b_idx = black_box(31isize);
    while b_idx >= 0 {
        let byte = exp_le[(b_idx as usize) & 31];
        let mut bit = 7isize;
        while bit >= 0 {
            result = fe_sq(&result);
            if ((byte >> bit) & 1) != 0 {
                result = fe_mul(&result, base);
            }
            bit -= 1;
        }
        b_idx -= 1;
    }
    result
}

#[inline]
fn fe_inv(a: &Fe) -> Fe {
    fe_pow_le(a, &EXP_P_MINUS_2_LE)
}

#[inline(never)]
fn pack25519(n: &Fe) -> [u8; 32] {
    let mut t = *n;
    car25519(&mut t);
    car25519(&mut t);
    car25519(&mut t);
    let mut m = FE_ZERO;
    let n15 = black_box(15usize);
    let n16 = black_box(16usize);
    let mut pass = 0usize;
    while pass < black_box(2usize) {
        m[0] = t[0] - 0xffed;
        let mut i = 1usize;
        while i < n15 {
            let mi = i & 15;
            let prev = (i - 1) & 15;
            m[mi] = t[mi] - 0xffff - ((m[prev] >> 16) & 1);
            m[prev] &= 0xffff;
            i += 1;
        }
        m[15] = t[15] - 0x7fff - ((m[14] >> 16) & 1);
        let b = (m[15] >> 16) & 1;
        m[14] &= 0xffff;
        m[15] &= 0x7fff;
        let mask = !(b - 1);
        let mut j = 0usize;
        while j < n16 {
            let mj = j & 15;
            t[mj] = (t[mj] & mask) | (m[mj] & !mask);
            j += 1;
        }
        pass += 1;
    }
    let mut out = [0u8; 32];
    let mut k = 0usize;
    while k < n16 {
        let mk = k & 15;
        out[(2 * mk) & 31] = (t[mk] & 0xff) as u8;
        out[(2 * mk + 1) & 31] = ((t[mk] >> 8) & 0xff) as u8;
        k += 1;
    }
    out
}

#[inline]
fn fe_eq(a: &Fe, b: &Fe) -> bool {
    pack25519(a) == pack25519(b)
}

#[inline]
fn fe_is_zero(a: &Fe) -> bool {
    pack25519(a) == [0u8; 32]
}

#[inline(never)]
fn unpack25519_canonical(s: &[u8; 32]) -> Option<(Fe, u8)> {
    let x_sign = (s[31] >> 7) & 1;
    let mut clean = *s;
    clean[31] &= 0x7f;
    let mut y = FE_ZERO;
    let n16 = black_box(16usize);
    let mut i = 0usize;
    while i < n16 {
        let mi = i & 15;
        y[mi] = (clean[(2 * mi) & 31] as i64) | ((clean[(2 * mi + 1) & 31] as i64) << 8);
        i += 1;
    }
    if pack25519(&y) != clean {
        return None;
    }
    Some((y, x_sign))
}

#[derive(Clone, Copy)]
struct GeExt {
    x: Fe,
    y: Fe,
    z: Fe,
    t: Fe,
}

struct CurveConsts {
    d: Fe,
    d2: Fe,
    sqrt_m1: Fe,
}

#[inline(never)]
fn curve_consts() -> CurveConsts {
    let d = fe_neg(&fe_mul(
        &fe_from_u32(121_665),
        &fe_inv(&fe_from_u32(121_666)),
    ));
    let d2 = fe_add(&d, &d);
    let sqrt_m1 = fe_pow_le(&fe_from_u32(2), &EXP_P_MINUS_1_DIV_4_LE);
    CurveConsts { d, d2, sqrt_m1 }
}

fn ge_neutral() -> GeExt {
    GeExt {
        x: FE_ZERO,
        y: FE_ONE,
        z: FE_ONE,
        t: FE_ZERO,
    }
}

#[inline(never)]
fn point_decompress(s: &[u8; 32], cc: &CurveConsts) -> Option<GeExt> {
    let (y, x_sign) = unpack25519_canonical(s)?;
    let y2 = fe_sq(&y);
    let u = fe_sub(&y2, &FE_ONE);
    let v = fe_add(&fe_mul(&cc.d, &y2), &FE_ONE);

    let v2 = fe_sq(&v);
    let v3 = fe_mul(&v2, &v);
    let v7 = fe_mul(&fe_sq(&v3), &v);
    let uv3 = fe_mul(&u, &v3);
    let uv7 = fe_mul(&u, &v7);

    let mut x = fe_mul(&uv3, &fe_pow_le(&uv7, &EXP_P_MINUS_5_DIV_8_LE));
    let vx2 = fe_mul(&v, &fe_sq(&x));
    if !fe_eq(&vx2, &u) {
        if fe_eq(&vx2, &fe_neg(&u)) {
            x = fe_mul(&x, &cc.sqrt_m1);
        } else {
            return None;
        }
    }
    if fe_is_zero(&x) && x_sign == 1 {
        return None;
    }
    if (pack25519(&x)[0] & 1) != x_sign {
        x = fe_neg(&x);
    }
    let t = fe_mul(&x, &y);
    Some(GeExt { x, y, z: FE_ONE, t })
}

/// Adición completa y unificada en coordenadas extendidas (`Hisil et al. 2008` §3.1, $a = -1$).
#[inline(never)]
fn ge_add(p: &GeExt, q: &GeExt, d2: &Fe) -> GeExt {
    let a = fe_mul(&fe_sub(&p.y, &p.x), &fe_sub(&q.y, &q.x));
    let b = fe_mul(&fe_add(&p.y, &p.x), &fe_add(&q.y, &q.x));
    let c = fe_mul(&fe_mul(&p.t, d2), &q.t);
    let z1z2 = fe_mul(&p.z, &q.z);
    let d = fe_add(&z1z2, &z1z2);
    let e = fe_sub(&b, &a);
    let f = fe_sub(&d, &c);
    let g = fe_add(&d, &c);
    let h = fe_add(&b, &a);
    GeExt {
        x: fe_mul(&e, &f),
        y: fe_mul(&g, &h),
        t: fe_mul(&e, &h),
        z: fe_mul(&f, &g),
    }
}

#[inline(never)]
fn ge_mul8(p: &GeExt, d2: &Fe) -> GeExt {
    let p2 = ge_add(p, p, d2);
    let p4 = ge_add(&p2, &p2, d2);
    ge_add(&p4, &p4, d2)
}

#[inline(never)]
fn ge_scalarmult_le(base: &GeExt, scalar_le: &[u8], d2: &Fe) -> GeExt {
    let mut acc = ge_neutral();
    let mut idx = black_box(scalar_le.len());
    while idx > 0 {
        idx -= 1;
        let Some(&byte) = scalar_le.get(idx) else {
            continue;
        };
        let mut bit = 7isize;
        while bit >= 0 {
            acc = ge_add(&acc, &acc, d2);
            if ((byte >> bit) & 1) != 0 {
                acc = ge_add(&acc, base, d2);
            }
            bit -= 1;
        }
    }
    acc
}

#[inline(never)]
fn ge_pack(p: &GeExt) -> [u8; 32] {
    let zi = fe_inv(&p.z);
    let x = fe_mul(&p.x, &zi);
    let y = fe_mul(&p.y, &zi);
    let mut out = pack25519(&y);
    out[31] ^= (pack25519(&x)[0] & 1) << 7;
    out
}

fn is_canonical_scalar_s(s: &[u8; 32]) -> bool {
    let mut i = black_box(31isize);
    while i >= 0 {
        let idx = (i as usize) & 31;
        if s[idx] < L_SCALAR_LE[idx] {
            return true;
        }
        if s[idx] > L_SCALAR_LE[idx] {
            return false;
        }
        i -= 1;
    }
    false
}

/// Verifica una firma `Ed25519` (`RFC 8032`) sobre `(pub_key_32, message, sig_64)` sin `std` ni `format!()`.
pub fn verify_ed25519_rfc8032(pub_key_32: &[u8], message: &[u8], sig_64: &[u8]) -> bool {
    if pub_key_32.len() != 32 || sig_64.len() != 64 {
        return false;
    }
    let mut pk_bytes = [0u8; 32];
    copy_bytes(&mut pk_bytes, pub_key_32);
    let mut sig_r_bytes = [0u8; 32];
    if let Some(sr) = sig_64.get(..32) {
        copy_bytes(&mut sig_r_bytes, sr);
    }
    let mut sig_s_bytes = [0u8; 32];
    if let Some(ss) = sig_64.get(32..64) {
        copy_bytes(&mut sig_s_bytes, ss);
    }

    if !is_canonical_scalar_s(&sig_s_bytes) {
        return false;
    }

    let cc = curve_consts();
    let Some(a_pt) = point_decompress(&pk_bytes, &cc) else {
        return false;
    };
    let Some(r_pt) = point_decompress(&sig_r_bytes, &cc) else {
        return false;
    };

    let mut neutral_bytes = [0u8; 32];
    neutral_bytes[0] = 1;
    if ge_pack(&ge_mul8(&a_pt, &cc.d2)) == neutral_bytes {
        return false;
    }

    let base_y_bytes = pack25519(&fe_mul(&fe_from_u32(4), &fe_inv(&fe_from_u32(5))));
    let Some(base_pt) = point_decompress(&base_y_bytes, &cc) else {
        return false;
    };

    let mut hasher = Sha512State::new();
    hasher.update(&sig_r_bytes);
    hasher.update(&pk_bytes);
    hasher.update(message);
    let k_digest = hasher.finalize();

    let lhs = ge_mul8(&ge_scalarmult_le(&base_pt, &sig_s_bytes, &cc.d2), &cc.d2);
    let ka = ge_scalarmult_le(&a_pt, &k_digest, &cc.d2);
    let rhs = ge_mul8(&ge_add(&r_pt, &ka, &cc.d2), &cc.d2);

    ge_pack(&lhs) == ge_pack(&rhs)
}
