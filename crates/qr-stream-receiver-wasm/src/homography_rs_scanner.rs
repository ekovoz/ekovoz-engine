//! Capa Física `L0` sin estado: Homografía Proyectiva $\mathbf{H} \in \text{PGL}(3, \mathbb{R})$ y
//! Código Concatenado `CRC-16-CCITT ∘ RS(n, n-4)` en $\text{GF}(2^8)$ (`0x11D`) sobre `ECO-GRID 29×29`
//! (`D5-V2H = 5B+`, `ARB-EKOVOZ-99`, `SDCVO/code-to-qr-code`, $\partial(C) = 0$).

/// Bandera en `raw_bytes[0]` que indica sobre-protección concatenada `CRC-16-CCITT` (`2 B`) antes de `RS(n, n-4)`.
pub const ECO_GRID_CRC16_FLAG: u8 = 0x80;

#[cfg_attr(target_arch = "wasm32", inline(never))]
pub fn gf256_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    let mut i = 0u8;
    while i < 8 {
        if (b & 1) != 0 {
            p ^= a;
        }
        let hi = a & 0x80;
        a <<= 1;
        if hi != 0 {
            a ^= 0x1D; // x^8 + x^4 + x^3 + x^2 + 1 (0x11D)
        }
        b >>= 1;
        i += 1;
    }
    p
}

#[cfg_attr(target_arch = "wasm32", inline(never))]
pub fn gf256_inv(mut base: u8) -> u8 {
    if base == 0 {
        return 0;
    }
    let mut res = 1u8;
    let mut exp = 254u8;
    while exp > 0 {
        if (exp & 1) != 0 {
            res = gf256_mul(res, base);
        }
        base = gf256_mul(base, base);
        exp >>= 1;
    }
    res
}

/// Calcula los `4` bytes de paridad sistemática `RS(n, n-4)` sobre $\text{GF}(2^8)$ con raíces `[1, 2, 4, 8]`.
#[cfg(test)]
#[inline]
pub fn rs_gf256_compute_parity4(data: &[u8]) -> [u8; 4] {
    const GEN: [u8; 4] = [15, 54, 120, 64];
    let mut rem = [0u8; 4];
    for &b in data {
        let fb = b ^ rem[0];
        rem[0] = rem[1] ^ gf256_mul(GEN[0], fb);
        rem[1] = rem[2] ^ gf256_mul(GEN[1], fb);
        rem[2] = rem[3] ^ gf256_mul(GEN[2], fb);
        rem[3] = gf256_mul(GEN[3], fb);
    }
    rem
}

/// Checksum interno `CRC-16-CCITT` (`0x1021`, init `0xFFFF`) para rechazar falsas correcciones RS
/// ante cuadros partidos por *CMOS Rolling Shutter* ($P_{\text{falso}} \le 2^{-16}$).
#[inline]
pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in data {
        crc ^= (b as u16) << 8;
        let mut bit = 0u8;
        while bit < 8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
            bit += 1;
        }
    }
    crc
}

/// Decodifica y corrige in-place hasta $t = 2$ símbolos corruptos en un bloque sistemático `RS(n, n-4)` (`n <= 255`).
pub fn rs_gf256_decode_and_correct4(codeword: &mut [u8]) -> bool {
    let n = codeword.len();
    if !(5..=255).contains(&n) {
        return false;
    }
    let roots = [1u8, 2u8, 4u8, 8u8];
    let mut syn = [0u8; 4];
    let mut all_zero = true;
    let mut r_idx = 0usize;
    while r_idx < 4 {
        let root = roots[r_idx & 3];
        let mut acc = 0u8;
        for &b in codeword.iter() {
            acc = gf256_mul(acc, root) ^ b;
        }
        syn[r_idx & 3] = acc;
        if acc != 0 {
            all_zero = false;
        }
        r_idx += 1;
    }
    if all_zero {
        return true;
    }

    let det = gf256_mul(syn[1], syn[1]) ^ gf256_mul(syn[0], syn[2]);
    let (sigma1, sigma2, expected_roots) = if det == 0 {
        if syn[0] == 0 {
            return false;
        }
        let x1 = gf256_mul(syn[1], gf256_inv(syn[0]));
        if x1 == 0 || gf256_mul(syn[1], x1) != syn[2] || gf256_mul(syn[2], x1) != syn[3] {
            return false;
        }
        (x1, 0u8, 1usize)
    } else {
        let det_inv = gf256_inv(det);
        (
            gf256_mul(
                gf256_mul(syn[1], syn[2]) ^ gf256_mul(syn[0], syn[3]),
                det_inv,
            ),
            gf256_mul(
                gf256_mul(syn[2], syn[2]) ^ gf256_mul(syn[1], syn[3]),
                det_inv,
            ),
            2usize,
        )
    };

    let mut err_k = [0usize; 2];
    let mut err_x = [0u8; 2];
    let mut found = 0usize;
    let mut k = 0usize;
    let mut xk = 1u8;
    let mut xk_inv = 1u8;
    while k < n {
        let eval = 1u8 ^ gf256_mul(sigma1, xk_inv) ^ gf256_mul(sigma2, gf256_mul(xk_inv, xk_inv));
        if eval == 0 {
            if found < 2 {
                err_k[found & 1] = k;
                err_x[found & 1] = xk;
            }
            found += 1;
        }
        xk = gf256_mul(xk, 2);
        xk_inv = gf256_mul(xk_inv, 0x8E);
        k += 1;
    }
    if found != expected_roots {
        return false;
    }
    if expected_roots == 1 {
        let Some(s0) = codeword.get_mut(n - 1 - err_k[0]) else {
            return false;
        };
        *s0 ^= syn[0];
        return true;
    }
    let dx = err_x[0] ^ err_x[1];
    if dx == 0 {
        return false;
    }
    let e1 = gf256_mul(gf256_mul(syn[0], err_x[0]) ^ syn[1], gf256_inv(dx));
    let e0 = syn[0] ^ e1;
    let Some(s0) = codeword.get_mut(n - 1 - err_k[0]) else {
        return false;
    };
    *s0 ^= e0;
    let Some(s1) = codeword.get_mut(n - 1 - err_k[1]) else {
        return false;
    };
    *s1 ^= e1;
    true
}

/// Matriz de homografía proyectiva $\mathbf{H} \in \text{PGL}(3, \mathbb{R})$ desde el cuadrado unitario $[0, 1]^2$
/// hacia el cuadrilátero de los 4 capstones detectados $(x_0,y_0)..(x_3,y_3)$ (`Heckbert 1989`).
#[derive(Clone, Copy)]
pub struct HomographyPgl3 {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
    pub g: f32,
    pub h: f32,
}

impl HomographyPgl3 {
    pub fn from_quad_f32(quad: [(f32, f32); 4]) -> Option<Self> {
        let [(x0, y0), (x1, y1), (x2, y2), (x3, y3)] = quad;
        let dx1 = x1 - x2;
        let dx2 = x3 - x2;
        let sx = x0 - x1 + x2 - x3;
        let dy1 = y1 - y2;
        let dy2 = y3 - y2;
        let sy = y0 - y1 + y2 - y3;
        let det = dx1 * dy2 - dx2 * dy1;
        if det.abs() < 1e-5 {
            return None;
        }
        let inv_det = 1.0 / det;
        let g = (sx * dy2 - sy * dx2) * inv_det;
        let h = (dx1 * sy - dy1 * sx) * inv_det;
        Some(Self {
            a: x1 - x0 + g * x1,
            b: x3 - x0 + h * x3,
            c: x0,
            d: y1 - y0 + g * y1,
            e: y3 - y0 + h * y3,
            f: y0,
            g,
            h,
        })
    }

    #[inline]
    pub fn project_f32(&self, u: f32, v: f32) -> (f32, f32) {
        let denom = self.g * u + self.h * v + 1.0;
        if denom.abs() < 1e-6 {
            return (self.c, self.f);
        }
        let inv = 1.0 / denom;
        (
            (self.a * u + self.b * v + self.c) * inv,
            (self.d * u + self.e * v + self.f) * inv,
        )
    }
}

/// Escanea in-place un frame `Luma8` (`width × height`, ej. `480×480` desde `getUserMedia`),
/// localiza los 4 capstones `7×7` en los 4 cuadrantes, aplica homografía $\mathbf{H} \in \text{PGL}(3, \mathbb{R})$ sobre la malla `29×29`,
/// corrige errores Reed-Solomon $\text{GF}(2^8)$ (`t=2`), verifica `CRC-16-CCITT` contra cuadros partidos CMOS
/// y escribe el payload verificado en `[out_ptr .. out_ptr + out_cap)`.
/// # Safety
/// `luma_ptr` must be valid for reads of `width * height` bytes, and `out_ptr` must be valid for writes of `out_cap` bytes and non-null (>= 64).
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn scan_luma8_homography_rs_in_place(
    luma_ptr: *const u8,
    width: u32,
    height: u32,
    out_ptr: *mut u8,
    out_cap: usize,
) -> i32 {
    let w = width as usize;
    let h = height as usize;
    let total_px = w.saturating_mul(h);
    if luma_ptr.is_null()
        || out_ptr.is_null()
        || (out_ptr as usize) < 64
        || w < 29
        || h < 29
        || total_px == 0
        || total_px > 4_194_304
        || out_cap < 8
    {
        return -1;
    }
    let luma = unsafe { core::slice::from_raw_parts(luma_ptr, total_px) };

    let mut sum_luma = 0u32;
    for &px in luma {
        sum_luma = sum_luma.wrapping_add(px as u32);
    }
    let threshold = ((sum_luma / (total_px as u32)).clamp(32, 224)) as u8;

    let half_w = w >> 1;
    let half_h = h >> 1;
    let mut capstones = [(0.0f32, 0.0f32); 4];
    let mut q_idx = 0usize;
    while q_idx < 4 {
        let is_right = q_idx == 1 || q_idx == 2;
        let is_bottom = q_idx >= 2;
        let qx0 = if is_right { half_w } else { 0 };
        let qx1 = if is_right { w } else { half_w };
        let qy0 = if is_bottom { half_h } else { 0 };
        let qy1 = if is_bottom { h } else { half_h };

        let mut best_dist = usize::MAX;
        let mut seed_x = 0usize;
        let mut seed_y = 0usize;
        let mut y = qy0;
        while y < qy1 {
            let dy = if is_bottom { qy1 - 1 - y } else { y - qy0 };
            if dy < best_dist {
                let row_off = y * w;
                let mut x = qx0;
                while x < qx1 {
                    let dx = if is_right { qx1 - 1 - x } else { x - qx0 };
                    let d = dx + dy;
                    if d < best_dist && unsafe { *luma_ptr.add(row_off + x) } < threshold {
                        best_dist = d;
                        seed_x = x;
                        seed_y = y;
                    }
                    x += 1;
                }
            }
            y += 1;
        }
        if best_dist == usize::MAX {
            return 0;
        }

        let (mut bx0, mut bx1, mut by0, mut by1) = (seed_x, seed_x, seed_y, seed_y);
        let mut grown = true;
        while grown {
            grown = false;
            let mut dir = 0u8;
            while dir < 4 {
                let (can, x0, x1, y0, y1) = match dir {
                    0 => (
                        bx0 > qx0,
                        bx0.saturating_sub(1),
                        bx0.saturating_sub(1),
                        by0,
                        by1,
                    ),
                    1 => (bx1 + 1 < qx1, bx1 + 1, bx1 + 1, by0, by1),
                    2 => (
                        by0 > qy0,
                        bx0,
                        bx1,
                        by0.saturating_sub(1),
                        by0.saturating_sub(1),
                    ),
                    _ => (by1 + 1 < qy1, bx0, bx1, by1 + 1, by1 + 1),
                };
                if can {
                    let mut yy = y0;
                    'scan: while yy <= y1 {
                        let ro = yy * w;
                        let mut xx = x0;
                        while xx <= x1 {
                            if unsafe { *luma_ptr.add(ro + xx) } < threshold {
                                match dir {
                                    0 => bx0 -= 1,
                                    1 => bx1 += 1,
                                    2 => by0 -= 1,
                                    _ => by1 += 1,
                                }
                                grown = true;
                                break 'scan;
                            }
                            xx += 1;
                        }
                        yy += 1;
                    }
                }
                dir += 1;
            }
        }

        let mut sx = 0u32;
        let mut sy = 0u32;
        let mut cnt = 0u32;
        let mut cy = by0;
        while cy <= by1 {
            let row_off = cy * w;
            let mut cx = bx0;
            while cx <= bx1 {
                if unsafe { *luma_ptr.add(row_off + cx) } < threshold {
                    sx = sx.wrapping_add(cx as u32);
                    sy = sy.wrapping_add(cy as u32);
                    cnt = cnt.wrapping_add(1);
                }
                cx += 1;
            }
            cy += 1;
        }
        if cnt == 0 {
            return 0;
        }
        let inv_cnt = 1.0f32 / (cnt as f32);
        capstones[q_idx & 3] = ((sx as f32) * inv_cnt, (sy as f32) * inv_cnt);
        q_idx += 1;
    }

    let Some(homography) = HomographyPgl3::from_quad_f32(capstones) else {
        return 0;
    };

    const GRID_N: usize = 29;
    const CAP_MIN: f32 = 3.5;
    const INV_CAP_SPAN: f32 = 1.0 / 22.0;

    let mut raw_bytes = [0u8; 88];
    let mut bit_cursor = 0usize;
    let mut r = 0usize;
    while r < GRID_N {
        let mut c = 0usize;
        while c < GRID_N {
            let in_corner = !(8..GRID_N - 8).contains(&r) && !(8..GRID_N - 8).contains(&c);
            if !in_corner {
                if let Some(slot) = raw_bytes.get_mut(bit_cursor >> 3) {
                    let u = ((c as f32) + 0.5 - CAP_MIN) * INV_CAP_SPAN;
                    let v = ((r as f32) + 0.5 - CAP_MIN) * INV_CAP_SPAN;
                    let (px_f, py_f) = homography.project_f32(u, v);
                    let px_i = (px_f + 0.5) as isize;
                    let py_i = (py_f + 0.5) as isize;
                    if px_i >= 0 && (px_i as usize) < w && py_i >= 0 && (py_i as usize) < h {
                        let idx = (py_i as usize)
                            .saturating_mul(w)
                            .saturating_add(px_i as usize);
                        if let Some(&lum) = luma.get(idx)
                            && lum < threshold
                        {
                            *slot |= 1u8 << (7 - (bit_cursor & 7));
                        }
                    }
                }
                bit_cursor += 1;
            }
            c += 1;
        }
        r += 1;
    }

    let header0 = raw_bytes[0];
    let payload_len = (header0 & 0x7F) as usize;
    let cw_len = 5 + payload_len + (((header0 >> 6) & 2) as usize);
    if payload_len == 0 || payload_len > 66 || payload_len > out_cap || cw_len > 73 {
        return 0;
    }
    let Some(cw_slice) = raw_bytes.get_mut(..cw_len) else {
        return 0;
    };
    if !rs_gf256_decode_and_correct4(cw_slice) {
        return -2;
    }
    let Some(&corrected_header) = cw_slice.first() else {
        return -2;
    };
    let corrected_len = (corrected_header & 0x7F) as usize;
    let expected_cw_len = 5 + corrected_len + (((corrected_header >> 6) & 2) as usize);
    if corrected_len == 0 || expected_cw_len != cw_len || corrected_len > out_cap {
        return -2;
    }
    if (corrected_header & ECO_GRID_CRC16_FLAG) != 0 {
        let Some(data_span) = cw_slice.get(..1 + corrected_len) else {
            return -2;
        };
        let (Some(&hi), Some(&lo)) = (
            cw_slice.get(1 + corrected_len),
            cw_slice.get(2 + corrected_len),
        ) else {
            return -2;
        };
        if crc16_ccitt(data_span) != u16::from_be_bytes([hi, lo]) {
            return -3;
        }
    }
    unsafe { core::ptr::copy_nonoverlapping(cw_slice.as_ptr().add(1), out_ptr, corrected_len) };
    corrected_len as i32
}
