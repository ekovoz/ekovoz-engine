//! Oráculo Visual Diferencial Nativo (`hayro 0.7.1`, `100% Rust puro`).
//!
//! Rasteriza páginas seleccionadas de un PDF ensamblado (portada, interior, medio/Salmos y
//! colofón) a PNG (`150 DPI`), mide la razón de tinta (`ink_ratio`) y detecta páginas en blanco.

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{RenderCache, RenderSettings, render};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const DPI_150_SCALE: f32 = 150.0 / 72.0;

#[derive(Debug, Clone)]
pub struct RenderedCanaryPage {
    pub page: usize,
    pub width: u32,
    pub height: u32,
    pub ink_ratio: f64,
    pub png_path: PathBuf,
}

pub fn render_selected_pages_to_png(
    pdf_bytes: &[u8],
    pages_1based: &[usize],
    out_dir: &Path,
    prefix: &str,
) -> Result<Vec<RenderedCanaryPage>, String> {
    fs::create_dir_all(out_dir)
        .map_err(|e| format!("Error creando {}: {e}", out_dir.display()))?;

    let pdf = Pdf::new(Arc::new(pdf_bytes.to_vec()))
        .map_err(|e| format!("[pdf-differential-oracle] hayro Pdf::new failed: {e:?}"))?;
    let pages = pdf.pages();
    if pages.is_empty() {
        return Err("[pdf-differential-oracle] PDF has 0 pages".to_string());
    }

    let cache = RenderCache::new();
    let interp = InterpreterSettings::default();
    let settings = RenderSettings {
        x_scale: DPI_150_SCALE,
        y_scale: DPI_150_SCALE,
        width: None,
        height: None,
        bg_color: WHITE,
    };

    let mut seen = std::collections::BTreeSet::new();
    let mut results = Vec::with_capacity(pages_1based.len());
    for &p_num in pages_1based {
        let clamped = p_num.clamp(1, pages.len());
        if !seen.insert(clamped) {
            continue;
        }
        let page = &pages[clamped - 1];
        let pixmap = render(page, &cache, &interp, &settings);
        let pw = pixmap.width() as u32;
        let ph = pixmap.height() as u32;
        let rgba = pixmap.data_as_u8_slice();

        let total_px = (pw as usize) * (ph as usize);
        let mut dark_px = 0usize;
        for px in rgba.chunks_exact(4) {
            let luma = (299u32 * u32::from(px[0]) + 587u32 * u32::from(px[1]) + 114u32 * u32::from(px[2])) / 1000;
            if luma < 210 {
                dark_px += 1;
            }
        }
        let ink_ratio = if total_px > 0 {
            dark_px as f64 / total_px as f64
        } else {
            0.0
        };

        let size = tiny_skia::IntSize::from_wh(pw, ph)
            .ok_or_else(|| format!("Dimensiones inválidas {}x{} en página {}", pw, ph, clamped))?;
        let ts_pixmap = tiny_skia::Pixmap::from_vec(rgba.to_vec(), size)
            .ok_or_else(|| format!("Pixmap buffer inválido en página {}", clamped))?;
        let png_path = out_dir.join(format!("{}_p{}.png", prefix, clamped));
        ts_pixmap
            .save_png(&png_path)
            .map_err(|e| format!("Error guardando {}: {e}", png_path.display()))?;

        results.push(RenderedCanaryPage {
            page: clamped,
            width: pw,
            height: ph,
            ink_ratio,
            png_path,
        });
    }

    Ok(results)
}
