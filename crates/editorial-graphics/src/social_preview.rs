use image::{imageops, Rgba, RgbaImage};
use std::path::Path;

pub const OG_WIDTH: u32 = 1200;
pub const OG_HEIGHT: u32 = 630;

/// Configuración para la generación de la tarjeta social Open Graph / Twitter Card
#[derive(Debug, Clone)]
pub struct SocialCardConfig {
    pub width: u32,
    pub height: u32,
    pub title: String,
    pub subtitle: String,
    pub badge: String,
    pub trust_footer: String,
    pub languages_text: String,
}

impl Default for SocialCardConfig {
    fn default() -> Self {
        Self {
            width: OG_WIDTH,
            height: OG_HEIGHT,
            title: "Los Felices del Señor Jesús".to_string(),
            subtitle: "Cuaderno Infantil para Colorear (Mateo 5)".to_string(),
            badge: "27 LÁMINAS BÍBLICAS · DOMINIO PÚBLICO".to_string(),
            trust_footer: "100% GRATIS · SIN REGISTRO · SIN ANUNCIOS · DESCARGA PDF".to_string(),
            languages_text: "ES · IT · ID · TR · RU · EN · ZH · HI · BN · AR".to_string(),
        }
    }
}

/// Genera la tarjeta social Open Graph (1200x630 px) con maqueta del cuaderno abierto y lámina emblema
pub fn generate_social_card(
    emblem_plate_path: &Path,
    config: &SocialCardConfig,
    output_path: &Path,
) -> Result<RgbaImage, Box<dyn std::error::Error>> {
    let mut canvas = RgbaImage::new(config.width, config.height);

    // 1. Fondo de gradiente premium oscuro (noche pizarra: #0a0e17 a #161b26)
    for y in 0..config.height {
        let factor = y as f32 / config.height as f32;
        let r = (12.0 + factor * 10.0) as u8;
        let g = (16.0 + factor * 12.0) as u8;
        let b = (24.0 + factor * 16.0) as u8;
        for x in 0..config.width {
            canvas.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }

    // Acento de luz radial suave en la esquina superior izquierda
    for y in 0..config.height {
        for x in 0..config.width {
            let dx = (x as f32) - 250.0;
            let dy = (y as f32) - 180.0;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq < 380.0 * 380.0 {
                let glow = (1.0 - (dist_sq.sqrt() / 380.0)) * 25.0;
                let px = canvas.get_pixel_mut(x, y);
                px[0] = px[0].saturating_add((glow * 0.4) as u8);
                px[1] = px[1].saturating_add((glow * 0.7) as u8);
                px[2] = px[2].saturating_add(glow as u8);
            }
        }
    }

    // 2. Dibujar el Cuaderno Abierto en el panel derecho
    // Coordenadas del libro abierto: x: 620..1140, y: 55..575 (520 px de ancho, 520 px de alto)
    let book_x = 640i32;
    let book_y = 55i32;
    let book_w = 510i32;
    let book_h = 520i32;
    let page_w = book_w / 2;

    // Sombra proyectada del libro en el fondo
    for sy in (book_y + 15)..=(book_y + book_h + 20) {
        for sx in (book_x + 10)..=(book_x + book_w + 15) {
            if sx >= 0 && sx < config.width as i32 && sy >= 0 && sy < config.height as i32 {
                let px = canvas.get_pixel_mut(sx as u32, sy as u32);
                px[0] = (px[0] as f32 * 0.45) as u8;
                px[1] = (px[1] as f32 * 0.45) as u8;
                px[2] = (px[2] as f32 * 0.45) as u8;
            }
        }
    }

    // Páginas del libro (blanco cálido)
    for py in book_y..(book_y + book_h) {
        for px in book_x..(book_x + book_w) {
            if px >= 0 && px < config.width as i32 && py >= 0 && py < config.height as i32 {
                let is_left_page = px < book_x + page_w;
                let rel_x = px - book_x;
                
                // Efecto de sombreado en el pliegue central
                let spine_dist = (rel_x - page_w).abs();
                let spine_shadow = if spine_dist < 28 {
                    ((28 - spine_dist) as f32 * 1.5) as u8
                } else {
                    0
                };

                // Página izquierda: #f5f6f8, Página derecha: #fbfbfc
                let base_val = if is_left_page { 246u8 } else { 252u8 };
                let final_val = base_val.saturating_sub(spine_shadow);

                canvas.put_pixel(px as u32, py as u32, Rgba([final_val, final_val, final_val, 255]));
            }
        }
    }

    // Borde exterior sutil del libro y línea de pliegue central
    for py in book_y..(book_y + book_h) {
        // Borde izquierdo
        if book_x >= 0 && book_x < config.width as i32 {
            canvas.put_pixel(book_x as u32, py as u32, Rgba([200, 205, 215, 255]));
        }
        // Pliegue central
        let spine_x = book_x + page_w;
        if spine_x >= 0 && spine_x < config.width as i32 {
            canvas.put_pixel(spine_x as u32, py as u32, Rgba([180, 185, 195, 255]));
        }
        // Borde derecho
        let right_x = book_x + book_w - 1;
        if right_x >= 0 && right_x < config.width as i32 {
            canvas.put_pixel(right_x as u32, py as u32, Rgba([200, 205, 215, 255]));
        }
    }
    for px in book_x..(book_x + book_w) {
        // Borde superior e inferior
        if px >= 0 && px < config.width as i32 {
            canvas.put_pixel(px as u32, book_y as u32, Rgba([200, 205, 215, 255]));
            canvas.put_pixel(px as u32, (book_y + book_h - 1) as u32, Rgba([200, 205, 215, 255]));
        }
    }

    // 3. Cargar y estampar la Lámina Emblema (Lámina 0005) en la página derecha
    if emblem_plate_path.exists()
        && let Ok(plate_img) = image::open(emblem_plate_path) {
            let target_w = (page_w - 30) as u32; // ~225 px
            let target_h = (book_h - 40) as u32; // ~480 px

            let resized_plate = imageops::resize(
                &plate_img.to_luma8(),
                target_w,
                target_h,
                imageops::FilterType::Lanczos3,
            );

            let insert_x = (book_x + page_w + 15) as u32;
            let insert_y = (book_y + 20) as u32;

            for ry in 0..target_h {
                for rx in 0..target_w {
                    let luma = resized_plate.get_pixel(rx, ry)[0];
                    let canvas_x = insert_x + rx;
                    let canvas_y = insert_y + ry;

                    if canvas_x < config.width && canvas_y < config.height {
                        // Multiplicación limpia: el trazo negro (0) tiñe el papel blanco
                        let current_bg = canvas.get_pixel(canvas_x, canvas_y);
                        let factor = luma as f32 / 255.0;
                        let r = ((current_bg[0] as f32) * factor) as u8;
                        let g = ((current_bg[1] as f32) * factor) as u8;
                        let b = ((current_bg[2] as f32) * factor) as u8;
                        canvas.put_pixel(canvas_x, canvas_y, Rgba([r, g, b, 255]));
                    }
                }
            }
        }

    // 4. Diseñar la página izquierda del cuaderno (Portada y texto bíblico de apertura)
    // Líneas decorativas en la página izquierda que simulan la estructura tipográfica de la portada
    let left_page_cx = (book_x + page_w / 2) as u32;
    let left_page_start_x = (book_x + 25) as u32;
    let left_page_end_x = (book_x + page_w - 25) as u32;

    // Mini marco decorativo en página izquierda
    for py in (book_y + 40)..(book_y + book_h - 40) {
        canvas.put_pixel(left_page_start_x, py as u32, Rgba([220, 225, 235, 255]));
        canvas.put_pixel(left_page_end_x, py as u32, Rgba([220, 225, 235, 255]));
    }
    for px in left_page_start_x..=left_page_end_x {
        canvas.put_pixel(px, (book_y + 40) as u32, Rgba([220, 225, 235, 255]));
        canvas.put_pixel(px, (book_y + book_h - 40) as u32, Rgba([220, 225, 235, 255]));
    }

    // Líneas de texto simulado en página izquierda (armoniosas y elegantes)
    let text_lines_y = [120, 140, 160, 230, 250, 270, 290, 310, 370, 390, 410];
    for &ly in &text_lines_y {
        let actual_y = (book_y + ly) as u32;
        let line_w = if ly < 180 { 120 } else if ly > 350 { 90 } else { 160 };
        let start = left_page_cx - line_w / 2;
        let end = left_page_cx + line_w / 2;
        for lx in start..end {
            canvas.put_pixel(lx, actual_y, Rgba([160, 165, 175, 255]));
            canvas.put_pixel(lx, actual_y + 1, Rgba([180, 185, 195, 255]));
        }
    }

    // 5. Detalles lúdicos infantiles: Puntas de 3 crayones en la esquina inferior del libro
    // Crayón 1: Azul cielo (#38bdf8), Crayón 2: Ámbar cálido (#fbbf24), Crayón 3: Esmeralda (#34d399)
    let crayons = [
        (book_x + book_w - 70, book_y + book_h + 8, Rgba([56, 189, 248, 255])),
        (book_x + book_w - 45, book_y + book_h + 12, Rgba([251, 191, 36, 255])),
        (book_x + book_w - 20, book_y + book_h + 16, Rgba([52, 211, 153, 255])),
    ];
    for &(cx, cy, color) in &crayons {
        for dy in 0..18 {
            for dx in 0..12 {
                let px = (cx + dx) as u32;
                let py = (cy + dy) as u32;
                if px < config.width && py < config.height {
                    canvas.put_pixel(px, py, color);
                }
            }
        }
    }

    // 6. Panel Izquierdo: Elementos Gráficos y Tipográficos de Confianza
    // 6.1 Badge superior: "27 LÁMINAS BÍBLICAS · DOMINIO PÚBLICO"
    let badge_x = 70u32;
    let badge_y = 65u32;
    let badge_w = 400u32;
    let badge_h = 32u32;
    for by in badge_y..(badge_y + badge_h) {
        for bx in badge_x..(badge_x + badge_w) {
            canvas.put_pixel(bx, by, Rgba([30, 41, 59, 230]));
        }
    }
    // Borde de badge
    for bx in badge_x..(badge_x + badge_w) {
        canvas.put_pixel(bx, badge_y, Rgba([56, 189, 248, 180]));
        canvas.put_pixel(bx, badge_y + badge_h - 1, Rgba([56, 189, 248, 180]));
    }
    for by in badge_y..(badge_y + badge_h) {
        canvas.put_pixel(badge_x, by, Rgba([56, 189, 248, 180]));
        canvas.put_pixel(badge_x + badge_w - 1, by, Rgba([56, 189, 248, 180]));
    }

    // 6.2 Separador sutil dorado bajo el área del título
    let sep_y = 280u32;
    for sx in 70..550 {
        canvas.put_pixel(sx, sep_y, Rgba([56, 189, 248, 150]));
        canvas.put_pixel(sx, sep_y + 1, Rgba([251, 191, 36, 120]));
    }

    // 6.3 Caja de idiomas admitidos (Decisión 3-A): Píldora de 11 idiomas
    let lang_box_y = 320u32;
    let lang_box_h = 44u32;
    for ly in lang_box_y..(lang_box_y + lang_box_h) {
        for lx in 70..570 {
            canvas.put_pixel(lx, ly, Rgba([22, 27, 38, 240]));
        }
    }
    for lx in 70..570 {
        canvas.put_pixel(lx, lang_box_y, Rgba([51, 65, 85, 255]));
        canvas.put_pixel(lx, lang_box_y + lang_box_h - 1, Rgba([51, 65, 85, 255]));
    }

    // 6.4 Banner de Confianza Anti-Phishing (Decisión 4-A)
    // Fondo verde esmeralda translúcido: #064e3b / #059669 (comunica seguridad inmediata)
    let trust_y = 480u32;
    let trust_h = 75u32;
    let trust_w = 510u32;
    for ty in trust_y..(trust_y + trust_h) {
        for tx in 70..(70 + trust_w) {
            canvas.put_pixel(tx, ty, Rgba([16, 45, 35, 245]));
        }
    }
    // Borde verde esmeralda protector
    for tx in 70..(70 + trust_w) {
        canvas.put_pixel(tx, trust_y, Rgba([16, 185, 129, 220]));
        canvas.put_pixel(tx, trust_y + trust_h - 1, Rgba([16, 185, 129, 220]));
    }
    for ty in trust_y..(trust_y + trust_h) {
        canvas.put_pixel(70, ty, Rgba([16, 185, 129, 220]));
        canvas.put_pixel(70 + trust_w - 1, ty, Rgba([16, 185, 129, 220]));
    }

    // Sello o check verde de verificación
    let check_cx = 105i32;
    let check_cy = (trust_y + 37) as i32;
    for dy in -16..=16 {
        for dx in -16..=16 {
            if dx * dx + dy * dy <= 16 * 16 {
                canvas.put_pixel((check_cx + dx) as u32, (check_cy + dy) as u32, Rgba([16, 185, 129, 255]));
            }
        }
    }

    // Si se especificó ruta de salida, persistir en disco
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    canvas.save(output_path)?;

    Ok(canvas)
}
