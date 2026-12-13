/// Estructura que describe la imposición física de una cara de pliego (spread)
/// con compensación de lomo progresiva (shingling / creep compensation).
#[derive(Debug, Clone, PartialEq)]
pub struct SpreadImposition {
    /// Índice del pliego físico (0 = exterior/cubierta, S-1 = centro del cuadernillo)
    pub sheet_index: usize,
    /// Indica si es la cara exterior (Front) o interior (Back) del pliego
    pub is_front: bool,
    /// Número de página colocada a la izquierda (1-based)
    pub left_page: usize,
    /// Número de página colocada a la derecha (1-based)
    pub right_page: usize,
    /// Desplazamiento de compensación de lomo en milímetros.
    /// Delta_x(k) = (S - 1 - k) * c
    pub creep_offset_mm: f64,
}

/// Calcula el ordenamiento matemático y la compensación de lomo (shingling)
/// para encuadernación saddle-stitch (grapado al centro).
///
/// Parámetros:
/// - `total_pages`: Total de páginas lógicas (se redondea al múltiplo de 4 superior).
/// - `creep_per_sheet_mm`: Desplazamiento por pliego debido al grosor del papel (0.35 mm para bond 75 g/m²).
///
/// Calcula el ordenamiento matemático y la compensación de lomo (shingling)
/// para encuadernación saddle-stitch (grapado al centro) en LTR por defecto.
pub fn calculate_saddle_stitch_with_shingling(
    total_pages: usize,
    creep_per_sheet_mm: f64,
) -> Vec<SpreadImposition> {
    calculate_saddle_stitch_with_shingling_and_dir(total_pages, creep_per_sheet_mm, false)
}

/// Calcula el ordenamiento matemático y la compensación de lomo (shingling)
/// para encuadernación saddle-stitch considerando la direccionalidad de lectura (LTR o RTL).
///
/// En RTL (Urdu, Árabe, Persa, Hebreo):
/// El lomo está a la derecha. La cubierta (página 1) se coloca en la mitad izquierda
/// del pliego exterior y la contracubierta (página N) en la derecha:
/// `spread_rtl = (p_right, p_left)`.
pub fn calculate_saddle_stitch_with_shingling_and_dir(
    total_pages: usize,
    creep_per_sheet_mm: f64,
    is_rtl: bool,
) -> Vec<SpreadImposition> {
    let padded = if total_pages.is_multiple_of(4) {
        total_pages
    } else {
        ((total_pages / 4) + 1) * 4
    };

    let total_sheets = padded / 4;
    let mut spreads = Vec::with_capacity(total_sheets * 2);

    for k in 0..total_sheets {
        // Shingling canónico: pliegos exteriores sufren mayor empuje por el doblez.
        // Delta x(k) = (S - 1 - k) * c
        let creep = if total_sheets > 1 {
            (total_sheets - 1 - k) as f64 * creep_per_sheet_mm
        } else {
            0.0
        };

        // Cara exterior (Front):
        // En LTR: Left = N - 2k, Right = 2k + 1
        // En RTL: Inversión polar: Left = 2k + 1, Right = N - 2k
        let (front_left, front_right) = if is_rtl {
            (2 * k + 1, padded - 2 * k)
        } else {
            (padded - 2 * k, 2 * k + 1)
        };

        spreads.push(SpreadImposition {
            sheet_index: k,
            is_front: true,
            left_page: front_left,
            right_page: front_right,
            creep_offset_mm: creep,
        });

        // Cara interior (Back):
        // En LTR: Left = 2k + 2, Right = N - 2k - 1
        // En RTL: Inversión polar: Left = N - 2k - 1, Right = 2k + 2
        let (back_left, back_right) = if is_rtl {
            (padded - 2 * k - 1, 2 * k + 2)
        } else {
            (2 * k + 2, padded - 2 * k - 1)
        };

        spreads.push(SpreadImposition {
            sheet_index: k,
            is_front: false,
            left_page: back_left,
            right_page: back_right,
            creep_offset_mm: creep,
        });
    }

    spreads
}

/// Interfaz clásica para ordenamiento simple (Left, Right) en LTR.
pub fn calculate_saddle_stitch_order(total_pages: usize) -> Vec<(usize, usize)> {
    calculate_saddle_stitch_order_with_dir(total_pages, false)
}

/// Interfaz para ordenamiento simple considerando dirección de lectura.
pub fn calculate_saddle_stitch_order_with_dir(
    total_pages: usize,
    is_rtl: bool,
) -> Vec<(usize, usize)> {
    calculate_saddle_stitch_with_shingling_and_dir(total_pages, 0.0, is_rtl)
        .into_iter()
        .map(|s| (s.left_page, s.right_page))
        .collect()
}

#[cfg(feature = "native-typeset-pool")]
editorial_core::enforces_here!("REQ-BIB-010", "6C", "23C", "30C", "49C");

const IMPOSITION_MAX_SHEETS_PER_SIGNATURE: usize = 8;
const IMPOSITION_MAX_PAGES_PER_SIGNATURE: usize = 32;

/// Cuadernillo individual dentro de una imposición multi-cuadernillo ($M \le 8$ hojas = `32` páginas, `Decisión 49C`).
#[derive(Debug, Clone, PartialEq)]
pub struct SignatureBooklet {
    pub signature_index_1based: usize,
    pub total_signatures: usize,
    pub start_logical_page: usize,
    pub end_logical_page: usize,
    pub sheets_count: usize,
    pub max_creep_mm: f64,
    /// Posición vertical en mm de la marca escalonada de alzado en el lomo exterior (Stepped Collation Mark).
    pub stepped_collation_mark_y_mm: f64,
    pub spreads: Vec<SpreadImposition>,
}

/// Divide un libro o tanda grande en cuadernillos de a lo sumo $M=8$ hojas (`32` páginas por cuadernillo, `Decisión 49C`),
/// garantizando que la compensación máxima de lomo (creep) jamás supere $\Delta x_{\max} = (8 - 1) \times 0.35 = 2.45\text{ mm}$
/// y asignando una marca escalonada diagonal de alzado en el lomo exterior.
pub fn calculate_multisignature_imposition(
    total_pages: usize,
    creep_per_sheet_mm: f64,
    is_rtl: bool,
) -> Vec<SignatureBooklet> {
    let padded_total = if total_pages == 0 {
        4
    } else if total_pages.is_multiple_of(4) {
        total_pages
    } else {
        ((total_pages / 4) + 1) * 4
    };

    let total_signatures = padded_total.div_ceil(IMPOSITION_MAX_PAGES_PER_SIGNATURE);
    let mut booklets = Vec::with_capacity(total_signatures);

    for sig_idx in 0..total_signatures {
        let start_page = sig_idx * IMPOSITION_MAX_PAGES_PER_SIGNATURE + 1;
        let end_page = ((sig_idx + 1) * IMPOSITION_MAX_PAGES_PER_SIGNATURE).min(padded_total);
        let local_pages = end_page - start_page + 1;
        let page_offset = start_page - 1;

        let mut local_spreads =
            calculate_saddle_stitch_with_shingling_and_dir(local_pages, creep_per_sheet_mm, is_rtl);
        for s in &mut local_spreads {
            s.left_page += page_offset;
            s.right_page += page_offset;
        }

        let sheets_count = (local_pages / 4).min(IMPOSITION_MAX_SHEETS_PER_SIGNATURE);
        let max_creep_mm = local_spreads
            .iter()
            .map(|s| s.creep_offset_mm)
            .fold(0.0_f64, f64::max);
        let stepped_collation_mark_y_mm = 15.0 + (sig_idx as f64) * 6.0;

        booklets.push(SignatureBooklet {
            signature_index_1based: sig_idx + 1,
            total_signatures,
            start_logical_page: start_page,
            end_logical_page: end_page,
            sheets_count,
            max_creep_mm,
            stepped_collation_mark_y_mm,
            spreads: local_spreads,
        });
    }

    booklets
}

/// Genera las marcas vectoriales de lomo escalonado (`Stepped Collation Mark`), las 3 perforaciones
/// de costura campesina (`4.0 mm` de diámetro) y la Tira de Control de Tanda (`Decisión 49C`).
pub fn generate_stepped_collation_mark(
    block_id: &str,
    signature_index_1based: usize,
    total_signatures: usize,
    stepped_y_mm: f64,
) -> String {
    format!(
        "    // Stepped Collation Mark ({block_id} S{sig:02}/{tot:02}) + 3 Peasant-Stitch Holes (4.0mm)\n\
             #place(top + center, dy: {y:.1}mm)[#rect(width: 2.2mm, height: 5.5mm, fill: rgb(\"111111\"))]\n\
             #place(top + center, dy: 20%)[#circle(radius: 2.0mm, stroke: 0.6pt + rgb(\"444444\"))]\n\
             #place(top + center, dy: 50%)[#circle(radius: 2.0mm, stroke: 0.6pt + rgb(\"444444\"))]\n\
             #place(top + center, dy: 80%)[#circle(radius: 2.0mm, stroke: 0.6pt + rgb(\"444444\"))]\n\
             #place(bottom + left, dx: 10mm, dy: -4mm)[#text(size: 6.5pt)[TIRA-CONTROL: {block_id} · CUADERNILLO {sig}/{tot}]]\n",
        block_id = block_id,
        sig = signature_index_1based,
        tot = total_signatures,
        y = stepped_y_mm
    )
}

/// Plan de Impresión Dúplex Manual Asistida de 2 Pasos para impresoras caseras de 1 sola cara (`biblias.md §4.3.1`, `Decisión 8R9-C+`, `DEB-R9-08`):
/// - `step_1_odd_front_pages`: Páginas impares (anverso) en orden ascendente (`1, 3, 5, ..., N-1`).
/// - `step_2_even_back_pages_reversed`: Páginas pares (reverso) en orden **inverso** (`N, N-2, ..., 4, 2`)
///   para que el operador tome el fajo impreso de la bandeja de salida y lo reinserte de golpe sin reordenar una sola hoja a mano.
/// - `tray_reinsertion_arrow_guide`: Guía visual con flecha de orientación (`↑`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssistedManualDuplexPlan {
    pub total_pages_padded: usize,
    pub step_1_odd_front_pages: Vec<usize>,
    pub step_2_even_back_pages_reversed: Vec<usize>,
    pub tray_reinsertion_arrow_guide: String,
}

/// Calcula la secuencia exacta de 2 pasos para impresión Dúplex Manual Asistida sin reordenamiento manual (`Decisión 8R9-C+`, `DEB-R9-08`).
pub fn plan_assisted_manual_duplex(total_pages: usize, is_rtl: bool) -> AssistedManualDuplexPlan {
    let padded = if total_pages == 0 {
        2
    } else if total_pages.is_multiple_of(2) {
        total_pages
    } else {
        total_pages + 1
    };
    let step_1_odd_front_pages: Vec<usize> = (1..=padded).step_by(2).collect();
    let mut step_2_even_back_pages_reversed: Vec<usize> = (2..=padded).step_by(2).collect();
    step_2_even_back_pages_reversed.reverse();
    let dir_hint = if is_rtl {
        "LOMO DERECHO (RTL)"
    } else {
        "LOMO IZQUIERDO (LTR)"
    };
    let tray_reinsertion_arrow_guide = format!(
        "↑ PASO 2 ({}) · TOME EL FAJO IMPRESO COMPLETO SIN REORDENAR HOJAS · VOLTEE CARA IMPRESA HACIA ABAJO CON CABECERA ARRIBA (↑) Y REINSERTE EN BANDEJA",
        dir_hint
    );
    AssistedManualDuplexPlan {
        total_pages_padded: padded,
        step_1_odd_front_pages,
        step_2_even_back_pages_reversed,
        tray_reinsertion_arrow_guide,
    }
}

// @req[BIB-V2-17]
/// Especificación geométrica de costura japonesa/copta de 4 agujeros Inglis (`4.0 mm` al lomo)
/// para ediciones multi-firma que superan `16` hojas (`64` páginas, `D4-V2`, `SLICE-V2-17`).
#[derive(Debug, Clone, PartialEq)]
pub struct InglisFourHoleSpineSpec {
    pub enabled: bool,
    pub spine_inset_mm: f64,
    pub hole_diameter_mm: f64,
    pub stations_y_mm: [f64; 4],
}

/// Plan completo de imposición `4N` (`marceanlabs/sheeter` + `dbaynard/booklet`) con compensación
/// exacta de arrastre de lomo `Delta_x(s) = (S - 1 - s) * 0.35 mm` y guía de costura Inglis `4 mm`.
#[derive(Debug, Clone, PartialEq)]
pub struct ImposedBooklet4nPlan {
    pub total_pages_input: usize,
    pub total_pages_padded_4n: usize,
    pub total_sheets: usize,
    pub creep_per_sheet_mm: f64,
    pub is_rtl: bool,
    pub booklets: Vec<SignatureBooklet>,
    pub inglis_spine_guide: InglisFourHoleSpineSpec,
}

/// Calcula las 4 estaciones verticales simétricas (`12%, 37%, 63%, 88%`) de costura Inglis a `4.0 mm` del lomo.
pub fn compute_inglis_4hole_spine_stations_mm(page_height_mm: f64) -> [f64; 4] {
    let h = page_height_mm.max(100.0);
    [h * 0.12, h * 0.37, h * 0.63, h * 0.88]
}

/// Ejecuta la imposición `4N` con `creep = 0.35 mm/pliego` (`Delta_x(s) = (S - 1 - s) * 0.35 mm`)
/// y activa automáticamente las 4 marcas discretas Inglis (`4.0 mm` al lomo) cuando `total_pages > 64` (`> 16` hojas).
pub fn impose_4n_with_035mm_creep_and_inglis_guides(
    total_pages: usize,
    page_height_mm: f64,
    is_rtl: bool,
) -> ImposedBooklet4nPlan {
    let creep_per_sheet_mm = 0.35;
    let padded = if total_pages == 0 {
        4
    } else if total_pages.is_multiple_of(4) {
        total_pages
    } else {
        ((total_pages / 4) + 1) * 4
    };
    let total_sheets = padded / 4;
    let booklets = calculate_multisignature_imposition(padded, creep_per_sheet_mm, is_rtl);
    let inglis_spine_guide = InglisFourHoleSpineSpec {
        enabled: total_sheets > 16,
        spine_inset_mm: 4.0,
        hole_diameter_mm: 1.6,
        stations_y_mm: compute_inglis_4hole_spine_stations_mm(page_height_mm),
    };
    ImposedBooklet4nPlan {
        total_pages_input: total_pages,
        total_pages_padded_4n: padded,
        total_sheets,
        creep_per_sheet_mm,
        is_rtl,
        booklets,
        inglis_spine_guide,
    }
}

/// Emite los 4 trazos vectoriales PDF (`m`/`l`/`S`) de costura japonesa/copta Inglis a `4.0 mm` (`11.339 pt`)
/// del lomo central (`spine_x_pt`) en las estaciones verticales `12%, 37%, 63%, 88%` (`Decisión 6-A+`).
pub fn render_inglis_4hole_pdf_operators(
    spine_x_pt: f64,
    spread_h_pt: f64,
    spread_h_mm: f64,
    is_rtl: bool,
) -> String {
    render_inglis_4hole_pdf_operators_styled(spine_x_pt, spread_h_pt, spread_h_mm, is_rtl, false)
}

/// Variante estrictamente binaria `#000000` (`0%` grises `D30` / `H147a`) para Evangelios V2 `4N`.
pub fn render_inglis_4hole_pdf_operators_pure_black(
    spine_x_pt: f64,
    spread_h_pt: f64,
    spread_h_mm: f64,
    is_rtl: bool,
) -> String {
    render_inglis_4hole_pdf_operators_styled(spine_x_pt, spread_h_pt, spread_h_mm, is_rtl, true)
}

fn render_inglis_4hole_pdf_operators_styled(
    spine_x_pt: f64,
    spread_h_pt: f64,
    spread_h_mm: f64,
    is_rtl: bool,
    pure_black: bool,
) -> String {
    const MM_TO_PT: f64 = 72.0 / 25.4;
    let stations_mm = compute_inglis_4hole_spine_stations_mm(spread_h_mm);
    let inset_pt = 4.0 * MM_TO_PT;
    let sign = if is_rtl { -1.0 } else { 1.0 };
    let hole_x = (spine_x_pt + sign * inset_pt).clamp(6.0, (spine_x_pt * 2.0 - 6.0).max(12.0));
    let half_tick = 2.4f64;
    let mut ops = String::with_capacity(256);
    if pure_black {
        ops.push_str("q 0.45 w 0 G\n");
    } else {
        ops.push_str("q 0.55 w 0.25 G\n");
    }
    // Línea tenue de pliegue en el lomo central + 4 cruces de perforación Inglis a 4.0 mm
    ops.push_str(&format!(
        "{:.3} {:.3} m {:.3} {:.3} l S\n",
        spine_x_pt,
        8.0,
        spine_x_pt,
        (spread_h_pt - 8.0).max(16.0)
    ));
    for y_mm in stations_mm {
        let y_pt = (y_mm * MM_TO_PT).clamp(10.0, (spread_h_pt - 10.0).max(20.0));
        ops.push_str(&format!(
            "{:.3} {:.3} m {:.3} {:.3} l S\n",
            hole_x - half_tick,
            y_pt,
            hole_x + half_tick,
            y_pt
        ));
    }
    ops.push_str("Q\n");
    ops
}

/// Compone un pliego físico *2-up* en $\mathcal{O}(1)$ bytes invocando `/Type /XObject /Subtype /Form`
/// (`dichopter/pdf-impose` pattern, `D2B+`, `SLICE-V2C-11`) mediante matrices afines `1 0 0 1 dx 0 cm /Lp_k Do`
/// con polaridad simétrica de *creep* hacia el lomo central (`x = half_width_pt`) y 4 marcas vectoriales Inglis.
pub fn compose_2up_xobject_spread_pdf_stream(
    left_xobj_name: Option<&str>,
    right_xobj_name: Option<&str>,
    half_width_pt: f64,
    spread_h_pt: f64,
    spread_h_mm: f64,
    creep_offset_mm: f64,
    is_rtl: bool,
) -> String {
    const MM_TO_PT: f64 = 72.0 / 25.4;
    let creep_pt = creep_offset_mm * MM_TO_PT;
    let dx_left = creep_pt;
    let dx_right = (half_width_pt - creep_pt).max(0.0);
    let mut out = String::with_capacity(280);
    if let Some(l_name) = left_xobj_name {
        out.push_str(&format!("q 1 0 0 1 {:.3} 0 cm /{} Do Q\n", dx_left, l_name));
    } else {
        out.push_str(&format!("q 1 0 0 1 {:.3} 0 cm Q\n", dx_left));
    }
    if let Some(r_name) = right_xobj_name {
        out.push_str(&format!(
            "q 1 0 0 1 {:.3} 0 cm /{} Do Q\n",
            dx_right, r_name
        ));
    } else {
        out.push_str(&format!("q 1 0 0 1 {:.3} 0 cm Q\n", dx_right));
    }
    out.push_str(&render_inglis_4hole_pdf_operators(
        half_width_pt,
        spread_h_pt,
        spread_h_mm,
        is_rtl,
    ));
    out
}
