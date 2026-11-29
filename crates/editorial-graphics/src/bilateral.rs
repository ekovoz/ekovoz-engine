use image::GrayImage;

/// Aplica filtro bilateral optimizado con tabla de búsqueda (LUT en caché L1)
/// para mantener bordes nítidos y limpiar polvo de grafito en tiempo ultra rápido.
///
/// Parámetros canónicos D5-C:
/// - Diámetro d=5 (radio r=2, ventana 5x5)
/// - sigma_color = 50.0
/// - sigma_space = 50.0
/// - Clamping a blanco puro para valores residuales de gris claro (>= 245)
pub fn apply_bilateral_filter(img: &GrayImage) -> GrayImage {
    let (width, height) = img.dimensions();
    if width == 0 || height == 0 {
        return img.clone();
    }

    let w = width as usize;
    let h = height as usize;

    // 1. Precomputar LUT de pesos (dist_sq en [0, 8], diff en [0, 255])
    // Peso = exp( - (dist_sq / (2 * 50^2) + diff^2 / (2 * 50^2)) )
    const TWO_SIGMA_SQ: f32 = 2.0 * 50.0 * 50.0; // 5000.0
    let mut lut = [[0.0f32; 256]; 9];
    for (dist_sq, lut_row) in lut.iter_mut().enumerate() {
        for (diff, cell) in lut_row.iter_mut().enumerate() {
            let exponent = -((dist_sq as f32 + (diff * diff) as f32) / TWO_SIGMA_SQ);
            *cell = exponent.exp();
        }
    }

    let src = img.as_raw();
    let mut output = GrayImage::new(width, height);
    let dst = output.as_mut();

    let radius = 2i32;

    for y in 0..h {
        let y_min = (y as i32 - radius).max(0) as usize;
        let y_max = (y as i32 + radius).min(h as i32 - 1) as usize;

        for x in 0..w {
            let center_idx = y * w + x;
            let center_val = src[center_idx];

            let x_min = (x as i32 - radius).max(0) as usize;
            let x_max = (x as i32 + radius).min(w as i32 - 1) as usize;

            let mut sum_val = 0.0f32;
            let mut sum_weight = 0.0f32;

            for ny in y_min..=y_max {
                let dy = (ny as i32 - y as i32).unsigned_abs() as usize;
                let row_offset = ny * w;

                for nx in x_min..=x_max {
                    let dx = (nx as i32 - x as i32).unsigned_abs() as usize;
                    let dist_sq = dx * dx + dy * dy;

                    let neighbor_val = src[row_offset + nx];
                    let diff = (neighbor_val as i32 - center_val as i32).unsigned_abs() as usize;

                    let weight = lut[dist_sq][diff];
                    sum_weight += weight;
                    sum_val += weight * neighbor_val as f32;
                }
            }

            let filtered = (sum_val / sum_weight + 0.5) as u8;
            // Clamping para erradicar polvo de grafito y motas de fotocopia (Regla D5-C)
            dst[center_idx] = if filtered >= 245 { 255 } else { filtered };
        }
    }

    output
}

/// Clamping a blanco puro para valores residuales de gris claro (>= threshold).
pub fn clamp_residual_white(img: &GrayImage, threshold: u8) -> GrayImage {
    let mut clamped = img.clone();
    for pixel in clamped.pixels_mut() {
        if pixel[0] >= threshold {
            pixel[0] = 255;
        }
    }
    clamped
}
