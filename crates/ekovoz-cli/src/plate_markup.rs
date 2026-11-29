//! Motor de Maquetación Geométrica de Láminas Ilustradas y Diagramas de Encuadernación
//! (`SLICE-EKO-V2G-03`, `ARB-EKOVOZ-90`). Extraído por costura limpia `∂(C)=0` desde `ekovoz-cli/src/main.rs`.

use std::collections::HashMap;
use std::path::Path;

#[derive(serde::Deserialize)]
pub(crate) struct Corpus {
    pub(crate) plates: Vec<Plate>,
}

#[derive(serde::Deserialize, Clone)]
pub(crate) struct Plate {
    pub(crate) plate_id: String,
    #[serde(default)]
    pub(crate) plate_type: String,
    #[serde(default)]
    pub(crate) reference: String,
    pub(crate) texts: Option<HashMap<String, Translation>>,
}

#[derive(serde::Deserialize, Clone)]
pub(crate) struct Translation {
    pub(crate) text: String,
}

#[derive(serde::Deserialize, Clone)]
pub(crate) struct MaskData {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
    #[serde(default = "default_align")]
    pub(crate) align: String,
    #[serde(default = "default_font_size")]
    pub(crate) font_size: f64,
}

fn default_align() -> String {
    "center".to_string()
}

fn default_font_size() -> f64 {
    17.0
}

pub(crate) const NATIVE_WIDTH: f64 = 2480.0;
pub(crate) const NATIVE_HEIGHT: f64 = 3509.0;

pub(crate) const UNIVERSAL_FONT_CHAIN: &str = r#"("EB Garamond", "Noto Nastaliq Urdu", "Noto Naskh Arabic", "Noto Sans Devanagari", "Noto Sans Bengali", "Noto Sans JP", "Noto Sans KR", "Noto Sans SC", "Noto Sans")"#;

/// Genera el diagrama vectorial tipográfico de 3 pasos de encuadernación para la página 2 del cuadernillo.
pub(crate) fn generate_binding_diagram(lang: &str) -> String {
    let (title, sub, s1_title, s1_desc, s2_title, s2_desc, s3_title, s3_desc, footer) = match lang
    {
        "es" => (
            "Guía de Impresión y Encuadernación",
            "Cuadernillo Físico para Doblar y Engrapar (A caballo)",
            "Imprime a doble cara (dúplex):",
            "Configura tu impresora en 'Voltear por el borde corto'.",
            "Dobla al centro:",
            "Junta todos los pliegos y dóblalos por la mitad usando las marcas guía.",
            "Engrapa en el lomo:",
            "Coloca dos grapas en las marcas (+) del lomo exterior.",
            "Obra educativa de dominio público para colorear (Mateo 5) · Libre para compartir",
        ),
        "pt" => (
            "Guia de Impressão e Encadernação",
            "Livreto Dobrado e Grampeado (Canoa)",
            "Imprima frente e verso (dúplex):",
            "Configure a impressora para 'Virar pela borda curta'.",
            "Dobre ao meio:",
            "Junte as folhas e dobre ao meio usando as marcas guia.",
            "Grampeie na lombada:",
            "Coloque dois grampos nas marcas (+) da lombada.",
            "Obra educativa de domínio público para colorir (Mateus 5) · Livre para compartilhar",
        ),
        "fr" => (
            "Guide d'Impression et de Reliure",
            "Livret Plié et Agrafé (Pliure centrale)",
            "Imprimer en recto-verso (duplex):",
            "Régler l'imprimante sur 'Retourner sur les bords courts'.",
            "Plier au centre:",
            "Rassembler les feuilles et plier au milieu selon les repères.",
            "Agrafer sur le pli:",
            "Placer deux agrafes sur les repères (+) du dos.",
            "Livre de coloriage éducatif du domaine public (Matthieu 5) · Libre de partage",
        ),
        "de" => (
            "Druck- und Bindeanleitung",
            "Broschüre mit Rückenheftung (Klammerheftung)",
            "Beidseitig drucken (Duplex):",
            "Im Druckdialog 'An kurzer Kante spiegeln' wählen.",
            "In der Mitte falten:",
            "Alle Blätter zusammenlegen und an den Markierungen falten.",
            "Am Rücken heften:",
            "Zwei Heftklammern an den Markierungen (+) anbringen.",
            "Gemeinfreies pädagogisches Malbuch (Matthäus 5) · Frei teilbar",
        ),
        "it" => (
            "Guida di Stampa e Rilegatura",
            "Libretto con Cucitura a Sella (Punto Metallico)",
            "Stampa fronte-retro (duplex):",
            "Imposta la stampante su 'Capovolgi sul lato corto'.",
            "Piega al centro:",
            "Unisci i fogli e piegali a metà lungo i segni guida.",
            "Spilla sul dorso:",
            "Applica due punti metallici sui segni (+) del dorso esterno.",
            "Opera educativa di pubblico dominio da colorare (Matteo 5) · Libera da condividere",
        ),
        "id" => (
            "Panduan Mencetak dan Menjilid",
            "Buku Saku Lipat Jahit Kawat (Saddle-Stitch)",
            "Cetak bolak-balik (duplex):",
            "Atur opsi cetak ke 'Balik pada tepi pendek'.",
            "Lipat di tengah:",
            "Satukan semua lembar dan lipat di tengah mengikuti tanda.",
            "Staples pada punggung:",
            "Pasang dua staples pada tanda silang (+) punggung luar.",
            "Buku mewarnai pendidikan domain publik (Matius 5) · Bebas dibagikan",
        ),
        "sw" => (
            "Mwongozo wa Kuchapa na Kufunga",
            "Kitabu cha Kukunja na Kushona Katikati",
            "Chapa pande zote (duplex):",
            "Weka kichapishi kwenye 'Geuza upande mfupi'.",
            "Kunja katikati:",
            "Kusanya kurasa zote na ukunje katikati kwenye alama.",
            "Piga pini mgongoni:",
            "Weka pini mbili kwenye alama (+) za mgongo wa nje.",
            "Kitabu cha elimu cha kupaka rangi katika miliki ya umma (Mathayo 5) · Huru kushiriki",
        ),
        "zh" | "zh-Hans" => (
            "打印与装订指南",
            "对折骑马订手册",
            "双面打印（自动双面）：",
            "在打印机设置中选择“沿短边翻转”。",
            "沿中线对折：",
            "整理所有打印纸张，沿中线标记对折。",
            "骑马订装订：",
            "在外书脊十字标记（+）处订入两枚订书钉。",
            "公有领域教育涂色画册（马太福音 5）· 免费分享",
        ),
        "hi" => (
            "छपाई और बाइंडिंग गाइड",
            "सैडल-स्टिच मुड़ी हुई पुस्तिका",
            "दोनों तरफ प्रिंट करें (डुप्लेक्स):",
            "प्रिंटर को 'छोटे किनारे पर पलटें' पर सेट करें।",
            "बीच से मोड़ें:",
            "सभी पन्नों को एक साथ रखकर निशान के अनुसार बीच से मोड़ें।",
            "रीढ़ पर स्टेपल करें:",
            "बाहरी रीढ़ पर (+) के निशान पर दो स्टेपल लगाएं।",
            "सार्वजनिक डोमेन शैक्षिक रंग भरने वाली पुस्तक (मत्ती 5) · साझा करने के लिए स्वतंत्र",
        ),
        "ar" => (
            "دليل الطباعة والتجليد",
            "كتيب مطوي بتدبيس مركزي (سرج)",
            "الطباعة على الوجهين (دوبلكس):",
            "اضبط الطابعة على 'القلب على الحافة القصيرة'.",
            "الطي من المنتصف:",
            "اجمع كل الأوراق واطوها من المنتصف حسب علامات الإرشاد.",
            "التدبيس على الكعب:",
            "ضع دبوسين على علامتي (+) على الكعب الخارجي.",
            "كتاب تلوين تعليمي ملكية عامة (متى ٥) · متاح للمشاركة بحرية",
        ),
        _ => (
            "Printing & Binding Guide",
            "Saddle-Stitch Folded Booklet",
            "Print double-sided (duplex):",
            "Set printer options to 'Flip on short edge'.",
            "Fold along center:",
            "Collate all printed sheets and fold them along the center fold marks.",
            "Staple on spine:",
            "Place two staples at the (+) crosshairs on the outer spine.",
            "Public domain educational coloring book (Matthew 5) · Free to share",
        ),
    };

    format!(
        r#"    #box(width: 100%, height: 100%, inset: (x: 8mm, y: 12mm))[
      #align(center + horizon)[
        #block(width: 92%, stroke: 0.6pt + black, radius: 4pt, inset: (x: 14pt, y: 16pt), fill: none)[
          #set text(font: {}, fill: black)
          #align(center)[
            #text(size: 11pt, weight: "bold")[#smallcaps[{title}]]
            #v(2pt)
            #text(size: 7.5pt, style: "italic")[{sub}]
          ]
          #v(8pt)
          #line(length: 100%, stroke: 0.4pt + black)
          #v(8pt)
          #align(left)[
            #grid(
              columns: (20pt, 1fr),
              row-gutter: 11pt,
              [#circle(radius: 7pt, stroke: 0.6pt + black, fill: none)[#align(center + horizon)[#text(size: 7.5pt, weight: "bold")[1]]]],
              [#text(size: 8pt)[*{s1_title}* {s1_desc}]],
              [#circle(radius: 7pt, stroke: 0.6pt + black, fill: none)[#align(center + horizon)[#text(size: 7.5pt, weight: "bold")[2]]]],
              [#text(size: 8pt)[*{s2_title}* {s2_desc}]],
              [#circle(radius: 7pt, stroke: 0.6pt + black, fill: none)[#align(center + horizon)[#text(size: 7.5pt, weight: "bold")[3]]]],
              [#text(size: 8pt)[*{s3_title}* {s3_desc}]],
            )
          ]
          #v(10pt)
          #line(length: 100%, stroke: 0.3pt + black)
          #v(4pt)
          #align(center)[
            #text(size: 6.5pt)[{footer}]
          ]
        ]
      ]
    ]"#,
        UNIVERSAL_FONT_CHAIN
    )
}

/// Construye el fragmento Typst para una lámina con su contenedor `#box` geométrico proporcional y foliación.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_plate_box_markup(
    work_id: &str,
    plate: &Plate,
    lang: &str,
    masks: &HashMap<String, Option<MaskData>>,
    box_w_mm: f64,
    box_h_mm: f64,
    scale_factor: f64,
    page_num: usize,
    reference: Option<&str>,
    side: editorial_typeset::foliation::PageSide,
    pack_opt: Option<&editorial_core::language::LanguagePack>,
) -> String {
    let clean_plate_q85 = format!("assets/plates_clean_q85/{}.jpg", plate.plate_id);
    let clean_plate_png = format!("assets/plates_clean/{}.png", plate.plate_id);
    let mute_plate_png = format!("assets/plates_mute/{}.png", plate.plate_id);
    let local_plate_png = format!("obras/{}/plates/{}.png", work_id, plate.plate_id);
    let local_plate_jpg = format!("obras/{}/plates/{}.jpg", work_id, plate.plate_id);
    let raw_plate_jpg = format!("assets/plates_raw/{}.jpg", plate.plate_id);

    let image_path = if Path::new(&clean_plate_q85).exists() {
        clean_plate_q85
    } else if Path::new(&clean_plate_png).exists() {
        clean_plate_png
    } else if Path::new(&mute_plate_png).exists() {
        mute_plate_png
    } else if Path::new(&local_plate_png).exists() {
        local_plate_png
    } else if Path::new(&local_plate_jpg).exists() {
        local_plate_jpg
    } else {
        raw_plate_jpg
    };

    let foliation_markup = if let Some(label) =
        editorial_typeset::foliation::format_foliation_label(page_num, reference, side.clone())
    {
        let label_escaped = label.replace('\\', "\\\\").replace('\"', "\\\"");
        let (pos_align, dx_val) = match side {
            editorial_typeset::foliation::PageSide::LeftVerso => ("bottom + left", "6mm"),
            editorial_typeset::foliation::PageSide::RightRecto
            | editorial_typeset::foliation::PageSide::SingleSheet => ("bottom + right", "-6mm"),
        };
        format!(
            "\n      #place({}, dx: {}, dy: -3mm)[#text(size: {:.1}pt, fill: rgb(\"666666\"))[{}]]",
            pos_align,
            dx_val,
            (7.5 * scale_factor).max(6.0),
            label_escaped
        )
    } else {
        String::new()
    };

    if plate.plate_id == "0001" || plate.plate_type == "portada" {
        let maybe_text = plate.texts.as_ref().and_then(|t| t.get(lang));
        let text_escaped = maybe_text
            .map(|t| t.text.replace('\\', "\\\\").replace('\"', "\\\""))
            .unwrap_or_else(|| "Los felices del Señor Jesús".to_string());
        let cover_font_size = (34.0 * scale_factor).max(22.0);
        return format!(
            r#"    #box(width: {:.2}mm, height: {:.2}mm, fill: white)[
      #align(center + horizon)[
        #v(-8%)
        #block(width: 84%)[
          #set text(size: {:.1}pt, weight: "bold", tracking: 0.5pt, font: {})
          {}
        ]
        #v(22pt)
        #line(length: 36%, stroke: 0.6pt + black)
      ]
    ]"#,
            box_w_mm, box_h_mm, cover_font_size, UNIVERSAL_FONT_CHAIN, text_escaped
        );
    }

    let maybe_text = plate.texts.as_ref().and_then(|t| t.get(lang));

    if let Some(trans) = maybe_text {
        let mask_opt = masks.get(&plate.plate_id).and_then(|m| m.as_ref());

        if let Some(mask) = mask_opt {
            let pcts = editorial_typeset::geometry::calculate_mask_percentages(
                mask.x,
                mask.y,
                mask.width,
                mask.height,
                NATIVE_WIDTH,
                NATIVE_HEIGHT,
            );

            let text_escaped = trans.text.replace('\\', "\\\\").replace('\"', "\\\"");
            let (font_scale, lh_scale) = pack_opt
                .map(|p| (p.font_size_scale, p.line_height_scale))
                .unwrap_or((1.0, 1.0));
            let scaled_font_size = (mask.font_size * scale_factor * font_scale).max(7.0);

            let par_leading_markup = if lh_scale > 1.2 {
                format!("\n          #set par(leading: {:.2}em)", 0.65 * lh_scale)
            } else {
                String::new()
            };

            format!(
                r#"    #box(width: {:.2}mm, height: {:.2}mm)[
      #image("{}", width: 100%, height: 100%){}
      #place(top + left, dx: {:.2}%, dy: {:.2}%)[
        #block(width: {:.2}%, height: {:.2}%, fill: white, stroke: none, inset: (x: 4pt, y: 4pt))[
          #set align({} + horizon)
          #set text(size: {:.1}pt){}
          {}
        ]
      ]
    ]"#,
                box_w_mm,
                box_h_mm,
                image_path,
                foliation_markup,
                pcts.x_pct,
                pcts.y_pct,
                pcts.width_pct,
                pcts.height_pct,
                mask.align,
                scaled_font_size,
                par_leading_markup,
                text_escaped
            )
        } else {
            format!(
                r#"    #box(width: {:.2}mm, height: {:.2}mm)[
      #image("{}", width: 100%, height: 100%){}
    ]"#,
                box_w_mm, box_h_mm, image_path, foliation_markup
            )
        }
    } else {
        format!(
            r#"    #box(width: {:.2}mm, height: {:.2}mm)[
      #image("{}", width: 100%, height: 100%){}
    ]"#,
            box_w_mm, box_h_mm, image_path, foliation_markup
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_universal_nomenclature_format() {
        let work = "felices";
        let lang = "es";
        let version = 1;
        let expected_b = format!("{}-{}-v{}-booklet.pdf", work, lang, version);
        let expected_s = format!("{}-{}-v{}-sheets.pdf", work, lang, version);
        assert_eq!(expected_b, "felices-es-v1-booklet.pdf");
        assert_eq!(expected_s, "felices-es-v1-sheets.pdf");
    }

    #[test]
    fn test_work_discovery_fallback_felices() {
        let exists = Path::new("obras/felices").exists()
            || Path::new("../../obras/felices").exists()
            || Path::new("contexto_felices").exists()
            || Path::new("../../contexto_felices").exists();
        assert!(exists, "Debe existir obras/felices o contexto_felices");
    }

    #[test]
    fn test_pdf_generation_integrity() {
        let tmp_dir = std::env::temp_dir().join(format!("ekovoz_cli_pdf_{}", std::process::id()));
        fs::create_dir_all(&tmp_dir).unwrap();
        let path_s = tmp_dir.join("felices-test-v1-sheets.pdf");
        let path_b = tmp_dir.join("felices-test-v1-booklet.pdf");
        let test_content = "= Test Typst\nHola Mundo";
        editorial_typeset::pdf_builder::build_and_save_sequential_pdf(
            path_s.to_str().unwrap(),
            test_content,
        );
        editorial_typeset::pdf_builder::build_and_save_sequential_pdf(
            path_b.to_str().unwrap(),
            test_content,
        );
        let bytes_s = fs::read(&path_s).unwrap();
        assert!(bytes_s.starts_with(b"%PDF-"));
        let bytes_b = fs::read(&path_b).unwrap();
        assert!(bytes_b.starts_with(b"%PDF-"));
        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn test_masks_json_integrity_and_plate_11_coverage() {
        let content = fs::read_to_string("assets/masks.json")
            .or_else(|_| fs::read_to_string("../../assets/masks.json"))
            .expect("assets/masks.json debe existir");
        let masks: HashMap<String, Option<MaskData>> = serde_json::from_str(&content).unwrap();
        let m11 = masks
            .get("0011")
            .expect("Lámina 11 debe existir")
            .as_ref()
            .expect("Lámina 11 no nula");
        assert!(m11.y <= 3050.0);
        assert!(m11.height >= 350.0);
        assert!(m11.x <= 280.0);
        assert!(m11.x + m11.width <= 2480.0);
        assert!(m11.y + m11.height <= 3509.0);
    }

    #[test]
    fn test_page_2_strictly_monochrome_typst() {
        let diagram_es = generate_binding_diagram("es");
        assert!(diagram_es.contains("fill: none"));
        assert!(!diagram_es.contains("4338ca"));
        assert!(!diagram_es.contains("fafafa"));
        assert!(diagram_es.contains("stroke: 0.6pt + black"));
        assert!(generate_binding_diagram("en").contains("Printing & Binding Guide"));
        assert!(generate_binding_diagram("ar").contains("دليل الطباعة والتجليد"));
    }
}
