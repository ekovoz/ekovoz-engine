use image::{GrayImage, Luma};

/// Normalización adaptativa de fondo a escala de grises de 8 bits (Decisión 3-A).
/// Blanquea el fondo del papel al percentil 98 ($P_{98} \to 255$ blanco puro)
/// y aplica una curva gamma suave ($\gamma = 1.12$) preservando la escala continua de 8 bits
/// para retener sombreados finos, texturas y trazos de grafito/lápiz sin pixelación 1-bit.
pub fn normalize_grayscale_plate(img: &GrayImage) -> GrayImage {
    let (width, height) = img.dimensions();
    let total_pixels = (width * height) as usize;
    if total_pixels == 0 {
        return img.clone();
    }

    // 1. Histograma acumulado de luminancia (256 niveles)
    let mut hist = [0usize; 256];
    for p in img.pixels() {
        hist[p[0] as usize] += 1;
    }

    // 2. Determinar percentil 98 (fondo de papel blanco) y percentil 2 (trazo más oscuro)
    let p98_target = (total_pixels as f64 * 0.98) as usize;
    let p2_target = (total_pixels as f64 * 0.02) as usize;

    let mut accum = 0;
    let mut p2 = 0u8;
    let mut p98 = 255u8;
    let mut found_p2 = false;

    for (val, &count) in hist.iter().enumerate() {
        accum += count;
        if !found_p2 && accum >= p2_target {
            p2 = val as u8;
            found_p2 = true;
        }
        if accum >= p98_target {
            p98 = val as u8;
            break;
        }
    }

    // Salvaguarda: garantizar que el punto blanco sea al menos 220 y el negro a lo más 90
    let white_point = (p98 as f32).max(220.0);
    let black_point = (p2 as f32).min(90.0);
    let range = (white_point - black_point).max(1.0);

    // 3. Look-Up Table (LUT) con respuesta gamma suave
    let gamma = 1.12f32;
    let mut lut = [255u8; 256];
    for (i, slot) in lut.iter_mut().enumerate() {
        let val = i as f32;
        if val >= white_point {
            *slot = 255;
        } else if val <= black_point {
            *slot = 0;
        } else {
            let normalized = (val - black_point) / range;
            let curved = normalized.powf(gamma);
            *slot = (curved * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    // 4. Mapeo ultra-rápido O(N)
    let mut out = GrayImage::new(width, height);
    for (x, y, pixel) in img.enumerate_pixels() {
        let transformed = lut[pixel[0] as usize];
        out.put_pixel(x, y, Luma([transformed]));
    }

    out
}

/// Exporta una lámina `GrayImage` de 8 bits (256 niveles continuos de gris, fondo blanco `255` puro)
/// como JPEG monocanal `Luma8` (`ColorType::L8`) a calidad `85` (`PSNR >= 40 dB`), permitiendo que
/// Typst incruste directamente el flujo `/Filter /DCTDecode` con `/ColorSpace /DeviceGray`
/// sin recodificar en Deflate (`~2.8 MB` por PDF de 28 páginas en vez de `19.28 MB`) y sin binarización 1-bit.
pub fn export_luma8_jpeg_q85(img: &GrayImage, out_path: &std::path::Path) -> Result<usize, String> {
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Failed creating {}: {}", parent.display(), e))?;
    }
    let mut buf = Vec::with_capacity(256 * 1024);
    {
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 85);
        encoder
            .encode(
                img.as_raw(),
                img.width(),
                img.height(),
                image::ExtendedColorType::L8,
            )
            .map_err(|e| {
                format!(
                    "Luma8 JPEG encoding failed for {}: {}",
                    out_path.display(),
                    e
                )
            })?;
    }
    let len = buf.len();
    std::fs::write(out_path, &buf)
        .map_err(|e| format!("Failed writing {}: {}", out_path.display(), e))?;
    Ok(len)
}

/// Asegura que las 28 láminas limpias en `assets/plates_clean/{0001..0028}.png` estén exportadas
/// como JPEG `Luma8` Q85 en `assets/plates_clean_q85/{0001..0028}.jpg` y como láminas compartidas
/// de vista previa en `web/assets/felices/plates/{01..28}.jpg`.
pub fn ensure_all_plates_clean_q85(workspace_root: &std::path::Path) -> Result<usize, String> {
    let clean_dir = workspace_root.join("assets/plates_clean");
    let raw_dir = workspace_root.join("assets/plates_raw");
    let q85_dir = workspace_root.join("assets/plates_clean_q85");
    let shared_web_dir = workspace_root.join("web/assets/felices/plates");

    std::fs::create_dir_all(&q85_dir).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&shared_web_dir).map_err(|e| e.to_string())?;

    let mut exported = 0usize;
    for idx in 1..=28usize {
        let plate_id = format!("{:04}", idx);
        let short_id = format!("{:02}", idx);
        let q85_path = q85_dir.join(format!("{}.jpg", plate_id));
        let web_jpg = shared_web_dir.join(format!("{}.jpg", short_id));

        if !q85_path.exists() {
            let clean_png = clean_dir.join(format!("{}.png", plate_id));
            let raw_jpg = raw_dir.join(format!("{}.jpg", plate_id));
            let gray: GrayImage = if clean_png.exists() {
                image::open(&clean_png)
                    .map_err(|e| format!("Failed opening {}: {}", clean_png.display(), e))?
                    .to_luma8()
            } else if raw_jpg.exists() {
                let raw_gray = image::open(&raw_jpg)
                    .map_err(|e| format!("Failed opening {}: {}", raw_jpg.display(), e))?
                    .to_luma8();
                normalize_grayscale_plate(&raw_gray)
            } else {
                continue;
            };
            export_luma8_jpeg_q85(&gray, &q85_path)?;
        }

        if q85_path.exists() {
            if !web_jpg.exists() {
                std::fs::copy(&q85_path, &web_jpg).map_err(|e| e.to_string())?;
            }
            exported += 1;
        }
    }
    Ok(exported)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_grayscale_plate_preserves_gradients() {
        let mut img = GrayImage::new(100, 100);
        // Crear un gradiente de 50 a 240
        for y in 0..100 {
            for x in 0..100 {
                let val = 50 + (x * 190 / 100) as u8;
                img.put_pixel(x, y, Luma([val]));
            }
        }

        let normalized = normalize_grayscale_plate(&img);
        assert_eq!(normalized.dimensions(), (100, 100));

        // El borde derecho (luminancia más alta) debe ser 255 (papel blanco puro)
        let right_pixel = normalized.get_pixel(99, 50)[0];
        assert_eq!(right_pixel, 255);

        // El borde izquierdo debe ser trazo oscuro (menor a 50)
        let left_pixel = normalized.get_pixel(0, 50)[0];
        assert!(left_pixel <= 50);

        // Los medios tonos intermedios deben tener valores continuos, no binarios (0 o 255)
        let mid_pixel = normalized.get_pixel(50, 50)[0];
        assert!(
            mid_pixel > 0 && mid_pixel < 255,
            "Midtones must be preserved in 8-bit, got {}",
            mid_pixel
        );
    }

    #[test]
    fn luma8_jpeg_preserves_continuous_midtones_and_white_background() {
        let mut img = GrayImage::new(128, 128);
        for y in 0..128 {
            for x in 0..128 {
                let val = if x >= 96 {
                    255u8
                } else {
                    ((x * 240) / 96) as u8
                };
                img.put_pixel(x, y, Luma([val]));
            }
        }
        let tmp = std::env::temp_dir().join(format!("ekovoz_luma8_q85_{}.jpg", std::process::id()));
        let bytes_len = export_luma8_jpeg_q85(&img, &tmp).expect("export_luma8_jpeg_q85");
        assert!(bytes_len > 100, "JPEG output must not be empty");
        let jpeg_bytes = std::fs::read(&tmp).expect("read tmp jpg");
        // Verificar marcador SOF0 (0xFF 0xC0) con Nf = 1 componente (monocanal DeviceGray, no 3 canales YCbCr)
        let has_sof0_1ch = jpeg_bytes
            .windows(10)
            .any(|w| w[0] == 0xFF && w[1] == 0xC0 && w[9] == 1);
        assert!(has_sof0_1ch, "JPEG must be 1-channel Luma8 (SOF0 Nf == 1)");

        let decoded = image::open(&tmp).expect("decode jpeg").to_luma8();
        let _ = std::fs::remove_file(&tmp);

        // Fondo blanco puro preservado
        assert_eq!(decoded.get_pixel(120, 64)[0], 255);
        // Contar niveles distintos de gris para garantizar que NO es 1-bit B&W
        let mut distinct = std::collections::BTreeSet::new();
        for p in decoded.pixels() {
            distinct.insert(p[0]);
        }
        assert!(
            distinct.len() >= 40,
            "Continuous 8-bit shading must preserve >= 40 distinct grayscale levels, got {}",
            distinct.len()
        );
    }
}
