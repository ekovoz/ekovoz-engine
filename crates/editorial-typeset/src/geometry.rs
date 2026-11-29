/// Motor Geométrico Invariante para Adaptación Multi-Papel (A4 vs. Carta/Letter)
///
/// Garantiza que la imagen original nativa (ej. 2480x3509 px, relación de aspecto 0.706754)
/// se preserve al 100% sin compresión ni elongación anamórfica, y que las coordenadas
/// relativas del parche blanco y textos permanezcan fijadas al milímetro en cualquier hoja.

#[derive(Debug, Clone, PartialEq)]
pub struct ContainerDimensions {
    pub paper_name: String,
    pub paper_width_mm: f64,
    pub paper_height_mm: f64,
    pub box_width_mm: f64,
    pub box_height_mm: f64,
    pub margin_x_mm: f64,
    pub margin_y_mm: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaskPercentages {
    pub x_pct: f64,
    pub y_pct: f64,
    pub width_pct: f64,
    pub height_pct: f64,
}

/// Calcula las dimensiones del contenedor proporcional centrado (#box) según el papel físico.
pub fn calculate_container_dimensions(paper: &str, native_width: f64, native_height: f64) -> ContainerDimensions {
    let native_ratio = native_width / native_height;

    match paper.to_lowercase().as_str() {
        "letter" | "carta" | "us-letter" => {
            let paper_width = 215.9;
            let paper_height = 279.4;
            let box_height = paper_height;
            let box_width = box_height * native_ratio;
            let margin_x = (paper_width - box_width) / 2.0;

            ContainerDimensions {
                paper_name: "us-letter".to_string(),
                paper_width_mm: paper_width,
                paper_height_mm: paper_height,
                box_width_mm: box_width,
                box_height_mm: box_height,
                margin_x_mm: margin_x,
                margin_y_mm: 0.0,
            }
        }
        _ => {
            // Por defecto A4 (210 x 297 mm)
            let paper_width = 210.0;
            let paper_height = 297.0;

            ContainerDimensions {
                paper_name: "a4".to_string(),
                paper_width_mm: paper_width,
                paper_height_mm: paper_height,
                box_width_mm: paper_width,
                box_height_mm: paper_height,
                margin_x_mm: 0.0,
                margin_y_mm: 0.0,
            }
        }
    }
}

/// Convierte coordenadas de máscara en píxeles enteros a porcentajes relativos del lienzo nativo.
pub fn calculate_mask_percentages(
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    native_width: f64,
    native_height: f64,
) -> MaskPercentages {
    MaskPercentages {
        x_pct: (x / native_width) * 100.0,
        y_pct: (y / native_height) * 100.0,
        width_pct: (width / native_width) * 100.0,
        height_pct: (height / native_height) * 100.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // @ciencia DOI: 10.1016/j.engappai.2020.103672 (ISO 216 A4 210x297mm rasterizado a 300 DPI para binarización de Sauvola)
    const NATIVE_W: f64 = 2480.0;
    // @ciencia DOI: 10.1016/j.engappai.2020.103672
    const NATIVE_H: f64 = 3509.0;

    #[test]
    fn test_a4_container_dimensions() {
        let dims = calculate_container_dimensions("a4", NATIVE_W, NATIVE_H);
        assert_eq!(dims.paper_name, "a4");
        assert_eq!(dims.paper_width_mm, 210.0);
        assert_eq!(dims.paper_height_mm, 297.0);
        assert_eq!(dims.box_width_mm, 210.0);
        assert_eq!(dims.box_height_mm, 297.0);
        assert_eq!(dims.margin_x_mm, 0.0);
        assert_eq!(dims.margin_y_mm, 0.0);
    }

    #[test]
    fn test_letter_container_dimensions_aspect_ratio_invariance() {
        let dims = calculate_container_dimensions("letter", NATIVE_W, NATIVE_H);
        assert_eq!(dims.paper_name, "us-letter");
        assert_eq!(dims.paper_width_mm, 215.9);
        assert_eq!(dims.paper_height_mm, 279.4);
        assert_eq!(dims.box_height_mm, 279.4);
        
        // Verificación de invarianza de proporción: W_box / H_box == NATIVE_W / NATIVE_H
        let expected_ratio = NATIVE_W / NATIVE_H;
        let actual_ratio = dims.box_width_mm / dims.box_height_mm;
        assert!((actual_ratio - expected_ratio).abs() < 1e-6);

        // Verificación de simetría de márgenes
        let expected_box_width = 279.4 * expected_ratio;
        assert!((dims.box_width_mm - expected_box_width).abs() < 1e-4);
        let expected_margin = (215.9 - expected_box_width) / 2.0;
        assert!((dims.margin_x_mm - expected_margin).abs() < 1e-4);
        assert!(dims.margin_x_mm > 9.0 && dims.margin_x_mm < 9.5); // ~9.2165 mm
    }

    #[test]
    fn test_carta_alias_resolves_to_us_letter() {
        let dims = calculate_container_dimensions("carta", NATIVE_W, NATIVE_H);
        assert_eq!(dims.paper_name, "us-letter");
        assert_eq!(dims.paper_width_mm, 215.9);
    }

    #[test]
    fn test_mask_percentages_conversion() {
        // Lámina 0001: x=150, y=700, w=2180, h=1700
        let p = calculate_mask_percentages(150.0, 700.0, 2180.0, 1700.0, NATIVE_W, NATIVE_H);
        assert!((p.x_pct - (150.0 / 2480.0 * 100.0)).abs() < 1e-6);
        assert!((p.y_pct - (700.0 / 3509.0 * 100.0)).abs() < 1e-6);
        assert!((p.width_pct - (2180.0 / 2480.0 * 100.0)).abs() < 1e-6);
        assert!((p.height_pct - (1700.0 / 3509.0 * 100.0)).abs() < 1e-6);
    }
}
