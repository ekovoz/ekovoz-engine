use rustybuzz::{Face, UnicodeBuffer, GlyphBuffer};

pub struct ShapedText {
    pub glyphs: GlyphBuffer,
    pub font_size: f32,
    pub is_rtl: bool,
    pub total_width_font_units: i32,
}

/// Escala dinámicamente y da forma al texto para que encaje.
pub fn shape_and_fit_text(font_data: &[u8], text: &str, max_width_mm: f32, initial_font_size: f32) -> Option<ShapedText> {
    let face = Face::from_slice(font_data, 0)?;
    
    // Iteración Shrink-to-Fit
    let mut current_font_size = initial_font_size;
    let min_font_size = 8.0;
    
    loop {
        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(text);
        buffer.guess_segment_properties();
        
        // Detect RTL (Arabic)
        let is_rtl = buffer.direction() == rustybuzz::Direction::RightToLeft;
        
        let glyph_buffer = rustybuzz::shape(&face, &[], buffer);
        
        // Calcular ancho en unidades de fuente
        let mut width_units = 0;
        for pos in glyph_buffer.glyph_positions() {
            width_units += pos.x_advance;
        }
        
        // Convertir a mm (aproximación: 1 pt = 0.3527 mm)
        let upem = face.units_per_em() as f32;
        let scale = current_font_size / upem;
        let width_pt = (width_units as f32) * scale;
        let width_mm = width_pt * 0.3527;
        
        if width_mm <= max_width_mm || current_font_size <= min_font_size {
            return Some(ShapedText {
                glyphs: glyph_buffer,
                font_size: current_font_size,
                is_rtl,
                total_width_font_units: width_units,
            });
        }
        
        current_font_size -= 0.5;
    }
}
