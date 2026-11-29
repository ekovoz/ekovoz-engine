/// Módulo de Foliación Editorial Alterna y Guías de Encuadernación
///
/// Implementa la Resolución 8-A (foliación en márgenes exteriores opuestos)
/// y marcas físicas de doblado/grapado (Resolución 7-A).

#[derive(Debug, Clone, PartialEq)]
pub enum PageSide {
    LeftVerso,  // Página par (izquierda en pliego abierto)
    RightRecto, // Página impar (derecha en pliego abierto)
    SingleSheet, // Lámina suelta individual
}

/// Genera la cadena de texto canónica de foliación con cita y número de página.
///
/// Reglas:
/// - Página 1 (Portada): no lleva foliación.
/// - Si no hay cita bíblica (páginas de guarda o colofón), solo muestra el número de página.
/// - LeftVerso (par): `Mt 5:X · Pág. N` (alineado al margen exterior izquierdo).
/// - RightRecto (impar) o SingleSheet: `Pág. N · Mt 5:X` (alineado al margen exterior derecho).
pub fn format_foliation_label(
    page_num: usize,
    reference: Option<&str>,
    side: PageSide,
) -> Option<String> {
    if page_num <= 1 {
        return None;
    }

    let ref_clean = reference
        .map(|r| r.trim())
        .filter(|r| !r.is_empty() && !r.eq_ignore_ascii_case("Título") && !r.contains("Guarda") && !r.contains("Cortesía"));

    match side {
        PageSide::LeftVerso => {
            if let Some(r) = ref_clean {
                Some(format!("{} · Pág. {}", r, page_num))
            } else {
                Some(format!("Pág. {}", page_num))
            }
        }
        PageSide::RightRecto | PageSide::SingleSheet => {
            if let Some(r) = ref_clean {
                Some(format!("Pág. {} · {}", page_num, r))
            } else {
                Some(format!("Pág. {}", page_num))
            }
        }
    }
}

/// Genera el fragmento Typst para las micro-marcas de doblado y grapado en el lomo central.
pub fn generate_center_spine_marks(is_outer_cover_spread: bool) -> String {
    let mut markup = String::new();

    // Micro-marcas discretas de doblado al centro (x = 50%): 4mm en bordes superior e inferior
    markup.push_str("    #place(top + center, dy: 0pt)[#line(start: (0pt, 0pt), end: (0pt, 4mm), stroke: (paint: rgb(\"888888\"), thickness: 0.5pt))]\n");
    markup.push_str("    #place(bottom + center, dy: 0pt)[#line(start: (0pt, -4mm), end: (0pt, 0pt), stroke: (paint: rgb(\"888888\"), thickness: 0.5pt))]\n");

    // Marcas de grapado (+) en el lomo exterior (solo en el pliego de cubierta Spread 0)
    if is_outer_cover_spread {
        markup.push_str("    #place(top + center, dy: 25%)[#line(start: (-2.5mm, 0pt), end: (2.5mm, 0pt), stroke: (paint: rgb(\"666666\"), thickness: 0.75pt))]\n");
        markup.push_str("    #place(top + center, dy: 75%)[#line(start: (-2.5mm, 0pt), end: (2.5mm, 0pt), stroke: (paint: rgb(\"666666\"), thickness: 0.75pt))]\n");
    }

    markup
}

/// Formatea un código alfanumérico de foliación/cuadernillo (`[BLK-01-S02-P14]`) blindado
/// con Aislamientos Direccionales Explícitos Unicode (`U+2066 LRI .. U+2069 PDI`, `Decisión 49C`)
/// para evitar que el algoritmo `UAX #9` invierta el orden de dígitos y guiones en escrituras `RTL`
/// (`Arab`, `Aran`, `Hebr`, `Syrc`, `Thaa`).
pub fn format_bidi_safe_alphanumeric_folio(
    block_code: &str,
    signature_idx_1based: usize,
    page_num: usize,
    reference: &str,
    is_rtl: bool,
) -> String {
    let lri = '\u{2066}';
    let rli = '\u{2067}';
    let pdi = '\u{2069}';

    // El identificador técnico de encuadernación siempre va aislado en LTR (U+2066..U+2069)
    let isolated_folio = format!(
        "{}[{}-S{:02}-P{:03}]{}",
        lri, block_code, signature_idx_1based, page_num, pdi
    );

    if is_rtl {
        format!("{}{}{} · {}", rli, reference.trim(), pdi, isolated_folio)
    } else {
        format!("{} · {}{}{}", isolated_folio, lri, reference.trim(), pdi)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_foliation_cover_omission() {
        assert_eq!(format_foliation_label(1, Some("Título"), PageSide::RightRecto), None);
        assert_eq!(format_foliation_label(1, None, PageSide::LeftVerso), None);
    }

    #[test]
    fn test_foliation_alternating_sides() {
        // Página 6 (par, verso / izquierda)
        let left_label = format_foliation_label(6, Some("Mt 5:3a"), PageSide::LeftVerso);
        assert_eq!(left_label, Some("Mt 5:3a · Pág. 6".to_string()));

        // Página 7 (impar, recto / derecha)
        let right_label = format_foliation_label(7, Some("Mt 5:3b"), PageSide::RightRecto);
        assert_eq!(right_label, Some("Pág. 7 · Mt 5:3b".to_string()));
    }

    #[test]
    fn test_foliation_without_reference() {
        let label = format_foliation_label(28, None, PageSide::LeftVerso);
        assert_eq!(label, Some("Pág. 28".to_string()));
    }

    #[test]
    fn test_spine_marks_generation() {
        let marks_inner = generate_center_spine_marks(false);
        assert!(marks_inner.contains("4mm"));
        assert!(!marks_inner.contains("25%")); // No lleva grapas en pliegos interiores

        let marks_outer = generate_center_spine_marks(true);
        assert!(marks_outer.contains("4mm"));
        assert!(marks_outer.contains("25%")); // Lleva marcas de grapa en cubierta
        assert!(marks_outer.contains("75%"));
    }
}
