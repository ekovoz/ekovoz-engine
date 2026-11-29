use image::{GrayImage, Luma};

/// Implementación O(1) de Sauvola usando integral images (tablas de área sumada)
/// para la suma y suma de cuadrados.
///
/// Parámetros canónicos D5-C:
/// - Ventana: 31x31 px (radio r = 15)
/// - k = 0.2
/// - R = 128.0
pub fn apply_sauvola(img: &GrayImage) -> GrayImage {
    apply_sauvola_params(img, 15, 0.2, 128.0)
}

/// Implementación general parametrizada de Sauvola O(1).
pub fn apply_sauvola_params(img: &GrayImage, radius: u32, k: f64, r_val: f64) -> GrayImage {
    let (width, height) = img.dimensions();
    if width == 0 || height == 0 {
        return img.clone();
    }

    let w = width as usize;
    let h = height as usize;
    let stride = w + 1;

    // Tablas integrales en u64 para cálculo exacto sin pérdida de precisión
    let mut sum_table = vec![0u64; (w + 1) * (h + 1)];
    let mut sqsum_table = vec![0u64; (w + 1) * (h + 1)];

    // 1. Construcción de imágenes integrales en una sola pasada O(W x H)
    for y in 0..h {
        let mut row_sum = 0u64;
        let mut row_sqsum = 0u64;
        let prev_row_offset = y * stride;
        let curr_row_offset = (y + 1) * stride;

        for x in 0..w {
            let val = img.get_pixel(x as u32, y as u32)[0] as u64;
            row_sum += val;
            row_sqsum += val * val;

            sum_table[curr_row_offset + (x + 1)] = sum_table[prev_row_offset + (x + 1)] + row_sum;
            sqsum_table[curr_row_offset + (x + 1)] = sqsum_table[prev_row_offset + (x + 1)] + row_sqsum;
        }
    }

    // 2. Umbralización por píxel en tiempo constante O(1)
    let mut output = GrayImage::new(width, height);
    let r = radius as i32;

    for y in 0..h {
        let y0 = (y as i32 - r).max(0) as usize;
        let y1 = (y as i32 + r).min(h as i32 - 1) as usize;

        for x in 0..w {
            let x0 = (x as i32 - r).max(0) as usize;
            let x1 = (x as i32 + r).min(w as i32 - 1) as usize;

            let count = ((x1 - x0 + 1) * (y1 - y0 + 1)) as f64;

            // Coordenadas en tabla integral (+1 por el borde cero)
            let a_x = x0;
            let a_y = y0;
            let b_x = x1 + 1;
            let b_y = y1 + 1;

            let sum = (sum_table[b_y * stride + b_x] as i64
                - sum_table[a_y * stride + b_x] as i64
                - sum_table[b_y * stride + a_x] as i64
                + sum_table[a_y * stride + a_x] as i64) as f64;

            let sqsum = sqsum_table[b_y * stride + b_x] as f64
                - sqsum_table[a_y * stride + b_x] as f64
                - sqsum_table[b_y * stride + a_x] as f64
                + sqsum_table[a_y * stride + a_x] as f64;

            let mean = sum / count;
            let variance = (sqsum / count - mean * mean).max(0.0);
            let std_dev = variance.sqrt();

            let threshold = mean * (1.0 + k * ((std_dev / r_val) - 1.0));

            let pixel_val = img.get_pixel(x as u32, y as u32)[0] as f64;
            // Fondo blanco (255), Trazo negro (0)
            let binarized = if pixel_val >= threshold { 255u8 } else { 0u8 };
            output.put_pixel(x as u32, y as u32, Luma([binarized]));
        }
    }

    output
}
