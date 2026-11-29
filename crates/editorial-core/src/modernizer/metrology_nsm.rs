//! Metrología bíblica canónica de 24 unidades SI y léxico NSM-65 + Realia (`SLICE-V2C-05`, `D11B+`: costura LCOM4 `C3`).

use serde::{Deserialize, Serialize};
use std::path::Path;

/// Unidad metrológica bíblica con equivalencia dual: sistema internacional SI + objeto físico cotidiano (`Decisión 4R8-C+`, `Sabatini 2013` / `Eipen`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BiblicalMetrologyEntry {
    pub unit_id: String,
    pub term_es: String,
    pub original_root: String,
    pub strong_code: String,
    pub category: String,
    pub si_equivalence: String,
    pub everyday_isomorphism: String,
    pub nsm_65_explanation: String,
    pub sample_ref: String,
}

/// Entrada de glosa cultural/teológica para el Drawer Contextual Web (`#bibleEasyDrawer`, `450` glosas de `cultural_glosses.tsv`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CulturalGlossShardEntry {
    pub term_id: String,
    pub lemma_original: String,
    pub strong_code: String,
    pub surface_es: String,
    pub category: String,
    pub footnote_gloss_es: String,
    pub nsm_65_decomposition: String,
    pub anchor_ref: String,
}

/// Entrada de realia bíblico para el Drawer Contextual Web (`1,800` realia de `biblical_realia_nsm.tsv`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RealiaShardEntry {
    pub realia_id: String,
    pub domain_category: String,
    pub term_es: String,
    pub original_lemma: String,
    pub strong_code: String,
    pub nsm_65_explanation: String,
    pub first_occurrence_ref: String,
}

/// Artefacto consolidado `web/shards/nsm_realia_lexicon.json` (`Decisión 4R8-C+`, `DEB-R8-04`):
/// une las `450` glosas culturales NSM, los `1,800` realia bíblicos y las `24` unidades metrológicas cotidianas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NsmRealiaMetrologyLexicon {
    pub total_cultural_glosses: usize,
    pub total_biblical_realia: usize,
    pub total_metrology_units: usize,
    pub metrology_units: Vec<BiblicalMetrologyEntry>,
    pub cultural_glosses: Vec<CulturalGlossShardEntry>,
    pub biblical_realia: Vec<RealiaShardEntry>,
}

/// Devuelve el catálogo canónico de las `24` unidades de pesos, medidas, distancias y monedas bíblicas
/// con equivalencia dual (`SI + Objeto Físico Cotidiano`, `Decisión 4R8-C+`, `Sabatini 2013`).
pub fn canonical_24_biblical_metrology_units() -> Vec<BiblicalMetrologyEntry> {
    type MetrologyRow<'a> = (&'a str, &'a str, &'a str, &'a str, &'a str, &'a str, &'a str, &'a str, &'a str);
    let raw: &[MetrologyRow<'_>] = &[
        (
            "MET-01",
            "talento",
            "כִּכָּר / τάλαντον (kikkār / tálanton)",
            "H3603",
            "Peso_y_Moneda",
            "≈ 30 kg (34 kg en el santuario)",
            "1 costal lleno que un trabajador carga al hombro",
            "MUCHO METAL DE GRAN VALOR + TAN PESADO COMO LO MÁS QUE UNA PERSONA PUEDE CARGAR EN LA ESPALDA",
            "EXO.38.24",
        ),
        (
            "MET-02",
            "mina",
            "מָנֶה / μνᾶ (māneh / mnâ)",
            "H4488",
            "Peso_y_Moneda",
            "≈ 570 gramos (50 siclos)",
            "Medio kilo de plata (como una bolsa mediana de semillas)",
            "PARTE DE UN PESO GRANDE + CINCUENTA MONEDAS DE PLATA JUNTAS + VALOR DE TRES MESES DE TRABAJO",
            "LUK.19.13",
        ),
        (
            "MET-03",
            "siclo",
            "שֶׁקֶל (shéqel)",
            "H8255",
            "Peso_y_Moneda",
            "≈ 11.4 gramos de plata",
            "2 monedas grandes en la palma de la mano",
            "PIEZA PEQUEÑA DE METAL BLANCO + PESAR EN LA BALANZA PARA PAGAR ALGO",
            "EXO.30.13",
        ),
        (
            "MET-04",
            "beka",
            "בֶּקַע (béqaʿ)",
            "H1235",
            "Peso",
            "≈ 5.7 gramos (medio siclo)",
            "1 moneda mediana de plata",
            "LA MITAD DE UN SICLO + PIEZA PEQUEÑA DE PLATA PARA LA OFRENDA DE CADA PERSONA",
            "EXO.38.26",
        ),
        (
            "MET-05",
            "gera",
            "גֵּרָה (gērāh)",
            "H1626",
            "Peso",
            "≈ 0.57 gramos (1/20 de siclo)",
            "El peso de una semilla de algarrobo o frijol",
            "EL PESO MÁS PEQUEÑO + COMO UNA SEMILLA SECA EN LA MANO",
            "LEV.27.25",
        ),
        (
            "MET-06",
            "codo",
            "אַמָּה / πῆχυς (ʾammāh / pêchys)",
            "H0520",
            "Longitud",
            "≈ 45 cm (52 cm el codo real)",
            "Del codo hasta la punta de los dedos de un adulto",
            "MEDIR CON EL BRAZO + DESDE EL CODO HASTA EL FINAL DE LA MANO",
            "GEN.6.15",
        ),
        (
            "MET-07",
            "palmo",
            "זֶרֶת (zéret)",
            "H2239",
            "Longitud",
            "≈ 22.5 cm (medio codo)",
            "La mano abierta desde el pulgar hasta el meñique",
            "ABRIR TODA LA MANO + DISTANCIA ENTRE EL DEDO GORDO Y EL DEDO PEQUEÑO",
            "EXO.28.16",
        ),
        (
            "MET-08",
            "palmo menor",
            "טֹפַח (ṭófaḥ)",
            "H2947",
            "Longitud",
            "≈ 7.5 cm",
            "El ancho de los 4 dedos juntos de la mano",
            "JUNTAR CUATRO DEDOS DE LA MANO + MEDIR ESE ANCHO PEQUEÑO",
            "1KI.7.26",
        ),
        (
            "MET-09",
            "braza",
            "ὀργυιά (orguiá)",
            "G3712",
            "Longitud",
            "≈ 1.85 metros",
            "Los dos brazos extendidos de punta a punta",
            "ABRIR LOS DOS BRAZOS A LOS LADOS + ALTURA DE UN HOMBRE DE PIE",
            "ACT.27.28",
        ),
        (
            "MET-10",
            "caña de medir",
            "קָנֶה / κάλαμος (qāneh / kálamos)",
            "H7070",
            "Longitud",
            "≈ 3.10 metros (6 codos reales)",
            "La altura de un cuarto o vara larga de carrizo",
            "VARA LARGA DE PLANTA RECTA + SEIS VECES EL LARGO DEL ANTEBRAZO",
            "EZK.40.5",
        ),
        (
            "MET-11",
            "estadio",
            "στάδιον (stádion)",
            "G4712",
            "Distancia",
            "≈ 185 metros",
            "Unas 2 cuadras de calle o el largo de una cancha y media",
            "DISTANCIA QUE UNA PERSONA CORRE RÁPIDO SIN DETENERSE + DOSCIENTOS PASOS LARGOS",
            "LUK.24.13",
        ),
        (
            "MET-12",
            "milla romana",
            "μίλιον (mílion)",
            "G3400",
            "Distancia",
            "≈ 1.48 kilómetros (1,000 pasos dobles)",
            " unos 18 minutos caminando a paso normal",
            "MIL PASOS DOBLES DE UN SOLDADO EN EL CAMINO + CAMINAR UN RATO CORTO",
            "MAT.5.41",
        ),
        (
            "MET-13",
            "camino de un día de reposo",
            "σαββάτου ὁδός (sabbátou hodós)",
            "G4521",
            "Distancia",
            "≈ 1.1 kilómetros (2,000 codos)",
            "Caminata tranquila de 12 a 15 minutos desde la aldea",
            "LO QUE UNA FAMILIA PUEDE CAMINAR EN EL DÍA DE DESCANSO SIN CANSARSE",
            "ACT.1.12",
        ),
        (
            "MET-14",
            "efa",
            "אֵיפָה (ʾêfāh)",
            "H0374",
            "Capacidad_Áridos",
            "≈ 22 litros de grano o harina",
            "1 cubeta grande llena hasta el borde",
            "CANASTA GRANDE PARA MEDIR TRIGO O CEBADA + LO QUE ALIMENTA A UNA FAMILIA VARIOS DÍAS",
            "RUT.2.17",
        ),
        (
            "MET-15",
            "seah",
            "סְאָה / σάτον (səʾāh / sáton)",
            "H5429",
            "Capacidad_Áridos",
            "≈ 7.3 litros (1/3 de efa)",
            "1 cazuela u olla grande de masa para pan",
            "TERCERA PARTE DE UNA CUBETA GRANDE + HARINA PARA HORNEAR PAN PARA TODA LA CASA",
            "MAT.13.33",
        ),
        (
            "MET-16",
            "gomor",
            "עֹמֶר (ʿōmer)",
            "H6016",
            "Capacidad_Áridos",
            "≈ 2.2 litros (1/10 de efa)",
            "1 jarra o tazón grande (ración diaria de maná por persona)",
            "COMIDA DE UN DÍA PARA UNA PERSONA + DIEZ PARTES IGUALES HACEN UNA CUBETA GRANDE",
            "EXO.16.36",
        ),
        (
            "MET-17",
            "cab",
            "קַב (qab)",
            "H6894",
            "Capacidad_Áridos",
            "≈ 1.2 litros (1/18 de efa)",
            "1 jícara o botella mediana de grano",
            "RECIPIENTE PEQUEÑO DE GRANO + LO QUE CABE EN LAS DOS MANOS JUNTAS VARIAS VECES",
            "2KI.6.25",
        ),
        (
            "MET-18",
            "homer / coro",
            "חֹמֶר / כֹּר / κόρος (ḥōmer / kōr)",
            "H2563",
            "Capacidad_Mayor",
            "≈ 220 litros (10 efas)",
            "1 tambor grande o la carga completa de un burro",
            "DIEZ CUBETAS GRANDES JUNTAS + TODA LA CARGA QUE UN ASNO PUEDE LLEVAR EN EL LOMO",
            "ISA.5.10",
        ),
        (
            "MET-19",
            "bato",
            "בַּת / βάτος (bat / bátos)",
            "H1324",
            "Capacidad_Líquidos",
            "≈ 22 litros de aceite o vino",
            "1 cántaro o garrafón grande de agua",
            "VASIJA GRANDE DE BARRO PARA ACEITE O VINO + DEL MISMO TAMAÑO QUE UNA CUBETA DE GRANO",
            "LUK.16.6",
        ),
        (
            "MET-20",
            "hin",
            "הִין (hîn)",
            "H1969",
            "Capacidad_Líquidos",
            "≈ 3.6 litros (1/6 de bato)",
            "1 jarra familiar de casi un galón",
            "JARRA DE BARRO PARA ACEITE O VINO EN EL ALTAR + SEIS HACEN UN CÁNTARO GRANDE",
            "EXO.29.40",
        ),
        (
            "MET-21",
            "log",
            "לֹג (lōg)",
            "H3849",
            "Capacidad_Líquidos",
            "≈ 0.30 litros (300 ml)",
            "1 vaso o taza de barro",
            "MEDIDA PEQUEÑA DE ACEITE + COMO LO QUE CABE EN UN VASO PARA BEBER",
            "LEV.14.10",
        ),
        (
            "MET-22",
            "denario",
            "δηνάριον (dēnárion)",
            "G1220",
            "Moneda",
            "Moneda romana de plata (≈ 3.8 g)",
            "El salario completo de 1 día de trabajo en el campo",
            "MONEDA DE PLATA + LO QUE SE PAGA A UN TRABAJADOR POR TRABAJAR DESDE LA MAÑANA HASTA LA TARDE",
            "MAT.20.2",
        ),
        (
            "MET-23",
            "dracma / didracma",
            "δραχμή / δίδραχμον (drachmḗ / dídrachmon)",
            "G1406",
            "Moneda",
            "Moneda griega de plata (1 o 2 jornales)",
            "El sueldo de 1 día (dracma) o 2 días (didracma) de trabajo",
            "MONEDA DE PLATA MUY VALIOSA PARA LA CASA + BUSCARLA CON LÁMPARA SI SE PIERDE",
            "LUK.15.8",
        ),
        (
            "MET-24",
            "blanca / cuadrante",
            "λεπτόν / κοδράντης (leptón / kodrántēs)",
            "G3016",
            "Moneda",
            "Moneda mínima de bronce (1/64 o 1/128 de denario)",
            "Unos pocos centavos (lo que cuesta un puñado de harina)",
            "LA MONEDA MÁS PEQUEÑA DE COBRE + MUY POCO DINERO PERO DADO CON TODO EL CORAZÓN",
            "MRK.12.42",
        ),
    ];

    raw.iter()
        .map(|r| BiblicalMetrologyEntry {
            unit_id: r.0.to_string(),
            term_es: r.1.to_string(),
            original_root: r.2.to_string(),
            strong_code: r.3.to_string(),
            category: r.4.to_string(),
            si_equivalence: r.5.to_string(),
            everyday_isomorphism: r.6.to_string(),
            nsm_65_explanation: r.7.to_string(),
            sample_ref: r.8.to_string(),
        })
        .collect()
}

fn extract_strong_code_from_parentheses(s: &str) -> String {
    if let Some(open) = s.rfind('(')
        && let Some(close) = s[open + 1..].find(')') {
            let candidate = s[open + 1..open + 1 + close].trim();
            if candidate.starts_with('H') || candidate.starts_with('G') {
                return candidate.to_string();
            }
        }
    "H0430".to_string()
}

/// Construye el léxico consolidado `NsmRealiaMetrologyLexicon` (`450` glosas culturales NSM + `1,800` realia bíblicos
/// + `24` unidades metrológicas cotidianas) desde `obras/biblia/polyglot_matrix/` (`Decisión 4R8-C+`, `DEB-R8-04`).
pub fn build_nsm_realia_metrology_lexicon(
    workspace_root: &Path,
) -> Result<NsmRealiaMetrologyLexicon, String> {
    let glosses_rows = crate::polyglot::build_450_canonical_cultural_glosses();
    let cultural_glosses: Vec<CulturalGlossShardEntry> = glosses_rows
        .into_iter()
        .map(|g| {
            let strong_code = extract_strong_code_from_parentheses(&g.lemma_original);
            CulturalGlossShardEntry {
                term_id: g.term_id,
                lemma_original: g.lemma_original,
                strong_code,
                surface_es: g.surface_es,
                category: g.category,
                footnote_gloss_es: g.footnote_gloss_es,
                nsm_65_decomposition: g.nsm_65_decomposition,
                anchor_ref: g.anchor_ref,
            }
        })
        .collect();

    let realia_path = workspace_root.join("obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv");
    let realia_raw = std::fs::read_to_string(&realia_path)
        .map_err(|e| format!("Failed reading {}: {}", realia_path.display(), e))?;
    let mut biblical_realia = Vec::with_capacity(1800);
    for (idx, line) in realia_raw.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 6 {
            let strong_code = extract_strong_code_from_parentheses(cols[3]);
            biblical_realia.push(RealiaShardEntry {
                realia_id: cols[0].trim().to_string(),
                domain_category: cols[1].trim().to_string(),
                term_es: cols[2].trim().to_string(),
                original_lemma: cols[3].trim().to_string(),
                strong_code,
                nsm_65_explanation: cols[4].trim().to_string(),
                first_occurrence_ref: cols[5].trim().to_string(),
            });
        }
    }

    let metrology_units = canonical_24_biblical_metrology_units();

    Ok(NsmRealiaMetrologyLexicon {
        total_cultural_glosses: cultural_glosses.len(),
        total_biblical_realia: biblical_realia.len(),
        total_metrology_units: metrology_units.len(),
        metrology_units,
        cultural_glosses,
        biblical_realia,
    })
}

/// Exporta el artefacto determinista `obras/biblia/build/nsm_realia_lexicon.json` (`Decisión 4R8-C+`, `DEB-R8-04`, `S23`).
pub fn export_nsm_realia_metrology_json(
    workspace_root: &Path,
) -> Result<std::path::PathBuf, String> {
    let lexicon = build_nsm_realia_metrology_lexicon(workspace_root)?;
    let build_dir = workspace_root.join("obras/biblia/build");
    std::fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;
    let out_path = build_dir.join("nsm_realia_lexicon.json");
    let json = serde_json::to_string(&lexicon).map_err(|e| e.to_string())?;
    std::fs::write(&out_path, json).map_err(|e| e.to_string())?;
    Ok(out_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn test_round8_nsm_realia_metrology_lexicon_450_glosses_1800_realia_24_units() {
        let root = workspace_root();
        let lexicon = build_nsm_realia_metrology_lexicon(&root)
            .expect("Must build NSM + Realia + Metrology lexicon from canonical TSVs");
        assert_eq!(
            lexicon.total_cultural_glosses, 450,
            "Decisión 4R8-C+: must include all 450 cultural glosses"
        );
        assert_eq!(
            lexicon.total_biblical_realia, 1800,
            "Decisión 4R8-C+: must include all 1,800 biblical realia"
        );
        assert_eq!(
            lexicon.total_metrology_units, 24,
            "Decisión 4R8-C+: must include all 24 biblical metrology units"
        );
        assert!(
            lexicon
                .metrology_units
                .iter()
                .any(|u| u.term_es == "talento"
                    && u.si_equivalence.contains("30 kg")
                    && u.everyday_isomorphism.contains("costal"))
        );
        assert!(
            lexicon
                .metrology_units
                .iter()
                .any(|u| u.term_es == "codo" && u.si_equivalence.contains("45 cm"))
        );
        assert!(lexicon.metrology_units.iter().any(|u| u.term_es == "efa"
            && u.si_equivalence.contains("22 litros")
            && u.everyday_isomorphism.contains("cubeta")));

        let out_path = export_nsm_realia_metrology_json(&root)
            .expect("Must write obras/biblia/build/nsm_realia_lexicon.json");
        assert!(out_path.exists());
    }
}
