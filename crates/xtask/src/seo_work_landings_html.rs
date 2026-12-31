//! Static zero-JS print-first landing hubs (`< 10 KB` each, Meta-CSP3, `no-referrer`)
//! for `/evangelios/` and `/felices/` (`hub`, `es`, `en`) (`SLICE-PM-06`).

use std::fs;
use std::path::Path;

use crate::seo_landings_html::{escape_html, json_escape_inner, render_static_security_meta_tags};

pub const MAX_WORK_LANDING_BYTES: usize = 16 * 1024;

struct WorkLandingPageSpec {
    rel_dir: &'static str,
    rel_root: &'static str,
    url_path: &'static str,
    hub_path: &'static str,
    work_id: &'static str,
    lang: &'static str,
    title: &'static str,
    meta_desc: &'static str,
    badge: &'static str,
    h1: &'static str,
    lead: &'static str,
    cta_primary_label: &'static str,
    cta_primary_href: &'static str,
    cta_secondary_label: &'static str,
    cta_secondary_href: &'static str,
    sister_work_label: &'static str,
    sister_work_href: &'static str,
    facts_heading: &'static str,
    facts: &'static [&'static str],
    sample_heading: &'static str,
    sample_quotes: &'static [(&'static str, &'static str)],
    print_guide_heading: &'static str,
    print_guide_steps: &'static [&'static str],
    alt_links_label: &'static str,
    switch_es_href: &'static str,
    switch_en_href: &'static str,
    switch_hub_href: &'static str,
}

const WORK_LANDING_SPECS: &[WorkLandingPageSpec] = &[
    WorkLandingPageSpec {
        rel_dir: "evangelios",
        rel_root: "../",
        url_path: "/evangelios/",
        hub_path: "/evangelios/",
        work_id: "evangelios",
        lang: "es",
        title: "Los 4 Evangelios para imprimir — Ekovoz",
        meta_desc: "Elige Español o English para imprimir cuadernillos de Marcos, Mateo, Lucas y Juan en Carta o A4 (253 idiomas disponibles sin conexión).",
        badge: "ES / EN · 253 idiomas",
        h1: "Los 4 Evangelios para imprimir",
        lead: "Cuadernillos de Marcos, Mateo, Lucas y Juan listos para Carta o A4 en 253 idiomas, sin cuenta y gratis.",
        cta_primary_label: "Ir a la edición en Español",
        cta_primary_href: "./es/",
        cta_secondary_label: "Go to English Edition",
        cta_secondary_href: "./en/",
        sister_work_label: "Directorio de Biblias PDF (262)",
        sister_work_href: "../pdf/",
        facts_heading: "Language Editions / Ediciones por idioma",
        facts: &[
            "Español (/evangelios/es/): 104 encuentros continuos, cuadernillos engrapables Carta o A4, letra grande y guía paso a paso para papelería.",
            "English (/evangelios/en/): 104 continuous weekly encounters across Mark, Matthew, Luke, and John in US Letter or ISO A4 for home or print-shop stapling.",
            "253 living languages available offline in the Ekovoz Bible printer, dedicated to free reading and community photocopying with zero ads or tracking.",
        ],
        sample_heading: "Bilingual Anchor Passages / Pasajes ancla (ES / EN)",
        sample_quotes: &[
            ("Marcos 1:1 / Mark 1:1", "Principio del evangelio de Jesucristo, Hijo de Dios. / The beginning of the gospel of Jesus Christ, the Son of God."),
            ("Juan 1:1 / John 1:1", "En el principio ya existía el Verbo. / In the beginning was the Word, and the Word was with God."),
        ],
        print_guide_heading: "Quick Format Overview / Resumen de formatos",
        print_guide_steps: &[
            "Elige Español o English arriba para abrir la calculadora de hojas y guía de doblez de los 4 Evangelios.",
            "Escoge Carta (América) o A4 (resto del mundo) y guarda el PDF listo para cualquier papelería.",
        ],
        alt_links_label: "Idiomas y portales / Languages",
        switch_es_href: "./es/",
        switch_en_href: "./en/",
        switch_hub_href: "../",
    },
    WorkLandingPageSpec {
        rel_dir: "evangelios/es",
        rel_root: "../../",
        url_path: "/evangelios/es/",
        hub_path: "/evangelios/",
        work_id: "evangelios",
        lang: "es",
        title: "Evangelios en Español para Imprimir (Marcos, Mateo, Lucas, Juan PDF) — Ekovoz",
        meta_desc: "Imprime cuadernillos PDF de Marcos, Mateo, Lucas y Juan en español listos para engrapar o fotocopiar en cualquier papelería, sin registros ni conexión.",
        badge: "Español · Libro y Folleto Carta/A4",
        h1: "Los 4 Evangelios en papel para leer y dar",
        lead: "Arma folletos para doblar u hojas simples de los cuatro Evangelios. Traen letra clara, texto breve y guía fácil para leer en casa o en grupo.",
        cta_primary_label: "Leer o imprimir en Español",
        cta_primary_href: "../../?work=evangelios&ui=es&lang=es",
        cta_secondary_label: "Ver Biblias PDF",
        cta_secondary_href: "../../pdf/es/",
        sister_work_label: "Mateo 5 para pintar",
        sister_work_href: "../../felices/es/",
        facts_heading: "Por qué sirve en papel",
        facts: &[
            "Cada guía trae máximo 16 hojas por parte. La letra es grande y clara para leer en voz alta.",
            "Texto claro de hoy, versículo por versículo, libre de cuentas y sin pagos.",
            "Sale bien en impresora de casa o papelería. Imprime solo una hoja de hoy o todo el libro.",
            "Copia libre para familia, escuela rural o grupo del barrio.",
        ],
        sample_heading: "Muestra de los 4 Evangelios",
        sample_quotes: &[
            ("Mateo 5:3–4", "Felices los pobres de espíritu, porque de ellos es el reino del cielo. Felices los que lloran, porque Dios los va a calmar."),
            ("Juan 3:16", "Tanto amó Dios al mundo que dio a su Hijo único, para que todo el que crea en él tenga vida sin fin."),
            ("Marcos 10:45", "El Hijo del Hombre no vino a que le sirvan, sino a servir y dar su vida por muchos."),
        ],
        print_guide_heading: "Cómo sacar tu folleto",
        print_guide_steps: &[
            "Abre el libro, elige una parte o todo el texto y marca Carta o A4.",
            "Para folleto, pide dos caras por el lado corto. Dobla por mitad y pon grapas.",
            "Para hojas sueltas, usa una cara y reparte fácil en mesa.",
        ],
        alt_links_label: "Versiones y enlaces relacionados",
        switch_es_href: "./",
        switch_en_href: "../en/",
        switch_hub_href: "../",
    },
    WorkLandingPageSpec {
        rel_dir: "evangelios/en",
        rel_root: "../../",
        url_path: "/evangelios/en/",
        hub_path: "/evangelios/",
        work_id: "evangelios",
        lang: "en",
        title: "Printable Four Gospels Booklets (Mark, Matthew, Luke, John PDF) — Ekovoz",
        meta_desc: "Print clean Mark, Matthew, Luke, and John study booklets in Letter or A4 across 253 languages with zero ads, zero logins, and full offline support.",
        badge: "English · Printable Gospels · 253 Languages",
        h1: "Printable Four Gospels Booklets for Paper & Table Study",
        lead: "Print clean Letter or A4 stapled booklets for Mark, Matthew, Luke, and John. Free, offline, and no accounts.",
        cta_primary_label: "Open & Print Gospels (English)",
        cta_primary_href: "../../?work=evangelios&ui=en&lang=en",
        cta_secondary_label: "Browse English Bible PDFs",
        cta_secondary_href: "../../pdf/en/",
        sister_work_label: "Matthew 5 Coloring Booklet",
        sister_work_href: "../../felices/en/",
        facts_heading: "Built for home printers and copy shops",
        facts: &[
            "104 short parts cover all four books with zero skips. Read one a week or two a week.",
            "Bold black text (11.5 pt and 13 pt) stays sharp on cheap paper and home copies.",
            "Works in 253 languages. Pair two languages side by side to read with family.",
            "No ads, no tracking, and no account needed. Save the PDF on a USB drive and print offline.",
        ],
        sample_heading: "Sample passages from the Four Gospels",
        sample_quotes: &[
            ("John 1:1–5", "In the beginning was the Word, and the Word was with God, and the Word was God. All things were made through him. In him was life, and the life was the light of men."),
            ("John 3:16", "For God so loved the world, that he gave his only Son, that whoever believes in him should not perish but have eternal life."),
            ("Mark 1:1", "The beginning of the gospel of Jesus Christ, the Son of God."),
        ],
        print_guide_heading: "Quick paper printing workflow (Letter or A4)",
        print_guide_steps: &[
            "Open the English Gospel printer, choose full continuous manual or a single weekly encounter (2–4 pages), and pick US Letter or ISO A4.",
            "For folded saddle-stitch booklets, print double-sided flipping on the short edge, fold in half, and staple along the center spine.",
            "For single-sheet distribution, generate loose sheets ready for immediate photocopying or offline USB sharing.",
        ],
        alt_links_label: "Available languages & portals",
        switch_es_href: "../es/",
        switch_en_href: "./",
        switch_hub_href: "../",
    },
    WorkLandingPageSpec {
        rel_dir: "felices",
        rel_root: "../",
        url_path: "/felices/",
        hub_path: "/felices/",
        work_id: "felices",
        lang: "es",
        title: "Los Felices (Mateo 5) para colorear — Ekovoz",
        meta_desc: "Elige Español o English para imprimir las 27 láminas de Mateo 5 en hojas sueltas o cuadernillo doblado Carta/A4 (Dominio Público CC0 1.0).",
        badge: "ES / EN · 27 láminas",
        h1: "Los Felices — Mateo 5 para colorear",
        lead: "27 láminas de línea limpia sobre las Bienaventuranzas (Mateo 5:1–12), listas para imprimir en Carta o A4 sin anuncios ni registro.",
        cta_primary_label: "Ir a la edición en Español",
        cta_primary_href: "./es/",
        cta_secondary_label: "Go to English Edition",
        cta_secondary_href: "./en/",
        sister_work_label: "Los 4 Evangelios (ES)",
        sister_work_href: "../evangelios/es/",
        facts_heading: "Language Editions / Ediciones disponibles",
        facts: &[
            "Español (/felices/es/): 27 láminas para colorear (Mateo 5:1–12), sueltas o en cuadernillo de 7 hojas Carta/A4. Uso libre CC0.",
            "English (/felices/en/): 27 coloring pages pairing Matthew 5 with crisp black lines for home, school, and print shops.",
            "Sin cuenta, sin marcas ni anuncios. Imprime en 225 idiomas desde la app web.",
        ],
        sample_heading: "Bilingual Beatitudes Preview / Bienaventuranzas (ES / EN)",
        sample_quotes: &[
            ("Mateo 5:3 / Matt 5:3", "Bienaventurados los pobres en espíritu, porque de ellos es el reino de los cielos. / Blessed are the poor in spirit, for theirs is the kingdom of heaven."),
            ("Mateo 5:9 / Matt 5:9", "Bienaventurados los pacificadores, porque ellos serán llamados hijos de Dios. / Blessed are the peacemakers, for they shall be called sons of God."),
        ],
        print_guide_heading: "Choose Your Classroom Format / Elige tu formato",
        print_guide_steps: &[
            "Elige Español o English arriba para abrir el índice completo de 27 láminas, guía de papel y preguntas frecuentes.",
            "Escoge 27 hojas sueltas (75–90 gsm) o 7 hojas frente y vuelta dobladas y engrapadas al centro.",
        ],
        alt_links_label: "Idiomas y obras / Languages",
        switch_es_href: "./es/",
        switch_en_href: "./en/",
        switch_hub_href: "../",
    },
    WorkLandingPageSpec {
        rel_dir: "felices/es",
        rel_root: "../../",
        url_path: "/felices/es/",
        hub_path: "/felices/",
        work_id: "felices",
        lang: "es",
        title: "Los Felices en Español PDF — 27 Láminas de Mateo 5 para Colorear e Imprimir — Ekovoz",
        meta_desc: "Imprime en Carta o A4 el cuaderno de las Bienaventuranzas (Mateo 5) en español: 27 láminas sueltas o cuadernillo doblado gratuito para aula y hogar.",
        badge: "Español · Mateo 5 · Carta y A4",
        h1: "Los Felices para pintar en papel",
        lead: "Saca las 27 hojas de Mateo 5 en papel suelto o folleto. Traen trazo negro limpio que no gasta tinta y sale muy bien en copia común.",
        cta_primary_label: "Imprimir cuaderno",
        cta_primary_href: "../../?work=felices&ui=es&lang=es",
        cta_secondary_label: "Biblias en PDF",
        cta_secondary_href: "../../pdf/es/",
        sister_work_label: "Los 4 Evangelios",
        sister_work_href: "../../evangelios/es/",
        facts_heading: "Qué trae este cuaderno",
        facts: &[
            "Cada hoja trae un versículo corto de Mateo 5 y un dibujo en blanco puro sin manchas grises.",
            "Dos modos listos en Carta y A4: hojas sueltas para mesa o folleto con tapa.",
            "Línea firme que aguanta varias copias en papelería común para niños y grupo.",
            "Es gratis y sin cuenta. Guarda el archivo en USB y pásalo sin red.",
        ],
        sample_heading: "Dichos de Mateo 5 en las hojas",
        sample_quotes: &[
            ("Mateo 5:3", "Felices los pobres de espíritu, porque de ellos es el reino del cielo."),
            ("Mateo 5:8–9", "Felices los de limpio corazón, porque ellos verán a Dios. Felices los que hacen paz, porque serán llamados hijos de Dios."),
            ("Mateo 5:10–12", "Felices los que sufren por hacer el bien, porque de ellos es el reino del cielo. Alégrense mucho, porque su premio en el cielo es grande."),
        ],
        print_guide_heading: "Cómo sacar tus copias",
        print_guide_steps: &[
            "Usa hoja blanca normal (75 g) para pintar con color. Si usan plumón, pide hoja más gruesa (90 g).",
            "Para folleto, imprime en dos caras por el lado corto. Dobla las 7 hojas a la vez y pon dos grapas.",
        ],
        alt_links_label: "Versiones disponibles",
        switch_es_href: "./",
        switch_en_href: "../en/",
        switch_hub_href: "../",
    },
    WorkLandingPageSpec {
        rel_dir: "felices/en",
        rel_root: "../../",
        url_path: "/felices/en/",
        hub_path: "/felices/",
        work_id: "felices",
        lang: "en",
        title: "The Blessed of the Lord Jesus — Printable Matthew 5 Coloring Booklet — Ekovoz",
        meta_desc: "Print 27 clean-line Beatitudes (Matthew 5) coloring sheets or a folded Letter/A4 booklet free for classrooms, homes, and local copy shops.",
        badge: "English · Matthew 5 · 27 Printable Plates",
        h1: "The Blessed of the Lord Jesus — Printable Coloring Booklet",
        lead: "Print 27 clean coloring pages from Matthew 5. Make loose sheets or a small folded booklet on Letter or A4 paper.",
        cta_primary_label: "Print Booklet in English",
        cta_primary_href: "../../?work=felices&ui=en&lang=en",
        cta_secondary_label: "Browse English Bible PDFs",
        cta_secondary_href: "../../pdf/en/",
        sister_work_label: "Printable Four Gospels (English)",
        sister_work_href: "../../evangelios/en/",
        facts_heading: "Made for kids, homes, and classrooms",
        facts: &[
            "27 pages with short Matthew 5 verses and bold black lines on pure white paper.",
            "Pick loose single-sided sheets or a folded booklet in Letter or A4.",
            "No gray shading or heavy ink. Prints fast and cheap on any home or shop printer.",
            "Free public domain book (CC0 1.0). No ads or accounts. Copy and share offline.",
        ],
        sample_heading: "Featured Beatitudes verses in the 27 plates",
        sample_quotes: &[
            ("Matthew 5:3–5", "Blessed are the poor in spirit, for theirs is the kingdom of heaven. Blessed are those who mourn, for they shall be comforted. Blessed are the meek, for they shall inherit the earth."),
            ("Matthew 5:7–9", "Blessed are the merciful, for they shall receive mercy. Blessed are the pure in heart, for they shall see God. Blessed are the peacemakers, for they shall be called sons of God."),
        ],
        print_guide_heading: "How to print at home or a local print shop",
        print_guide_steps: &[
            "Pick US Letter (8.5 × 11 in) or ISO A4 (210 × 297 mm) before downloading.",
            "Choose Loose Sheets for single-sided classroom handouts, or Booklet for double-sided short-edge folding and center stapling.",
        ],
        alt_links_label: "Page languages & portals",
        switch_es_href: "../es/",
        switch_en_href: "./",
        switch_hub_href: "../",
    },
];

fn render_folding_diagram_svg(is_en: bool) -> &'static str {
    if is_en {
        "<svg class=\"fold-svg\" viewBox=\"0 0 660 144\" role=\"img\" aria-label=\"3-step paper folding guide: print double-sided short edge, fold center, staple spine\"><g fill=\"none\" stroke=\"#1c1917\" stroke-width=\"1.8\"><rect x=\"10\" y=\"8\" width=\"202\" height=\"128\" rx=\"8\" fill=\"#f8f5f0\"/><rect x=\"84\" y=\"18\" width=\"54\" height=\"36\" rx=\"3\" fill=\"#fff\"/><line x1=\"111\" y1=\"18\" x2=\"111\" y2=\"54\" stroke-dasharray=\"3 2\"/><rect x=\"229\" y=\"8\" width=\"202\" height=\"128\" rx=\"8\" fill=\"#f8f5f0\"/><rect x=\"303\" y=\"18\" width=\"54\" height=\"36\" rx=\"3\" fill=\"#fff\"/><path d=\"M330 22 L330 50 M316 36 L344 36\"/><rect x=\"448\" y=\"8\" width=\"202\" height=\"128\" rx=\"8\" fill=\"#f8f5f0\"/><rect x=\"522\" y=\"18\" width=\"54\" height=\"36\" rx=\"3\" fill=\"#fff\"/><line x1=\"549\" y1=\"18\" x2=\"549\" y2=\"54\"/><line x1=\"546\" y1=\"28\" x2=\"552\" y2=\"28\" stroke-width=\"2.5\"/><line x1=\"546\" y1=\"44\" x2=\"552\" y2=\"44\" stroke-width=\"2.5\"/></g><g fill=\"#1c1917\" font-family=\"system-ui,sans-serif\" font-size=\"24\" font-weight=\"700\" text-anchor=\"middle\"><text x=\"111\" y=\"86\">1. Print 2-side</text><text x=\"111\" y=\"118\" font-weight=\"400\">Short-edge</text><text x=\"330\" y=\"86\">2. Fold half</text><text x=\"330\" y=\"118\" font-weight=\"400\">Align edges</text><text x=\"549\" y=\"86\">3. Staple</text><text x=\"549\" y=\"118\" font-weight=\"400\">Ready book</text></g></svg>"
    } else {
        "<svg class=\"fold-svg\" viewBox=\"0 0 660 144\" role=\"img\" aria-label=\"Guía visual en 3 pasos: imprimir doble cara borde corto, doblar al centro y engrapar lomo\"><g fill=\"none\" stroke=\"#1c1917\" stroke-width=\"1.8\"><rect x=\"10\" y=\"8\" width=\"202\" height=\"128\" rx=\"8\" fill=\"#f8f5f0\"/><rect x=\"84\" y=\"18\" width=\"54\" height=\"36\" rx=\"3\" fill=\"#fff\"/><line x1=\"111\" y1=\"18\" x2=\"111\" y2=\"54\" stroke-dasharray=\"3 2\"/><rect x=\"229\" y=\"8\" width=\"202\" height=\"128\" rx=\"8\" fill=\"#f8f5f0\"/><rect x=\"303\" y=\"18\" width=\"54\" height=\"36\" rx=\"3\" fill=\"#fff\"/><path d=\"M330 22 L330 50 M316 36 L344 36\"/><rect x=\"448\" y=\"8\" width=\"202\" height=\"128\" rx=\"8\" fill=\"#f8f5f0\"/><rect x=\"522\" y=\"18\" width=\"54\" height=\"36\" rx=\"3\" fill=\"#fff\"/><line x1=\"549\" y1=\"18\" x2=\"549\" y2=\"54\"/><line x1=\"546\" y1=\"28\" x2=\"552\" y2=\"28\" stroke-width=\"2.5\"/><line x1=\"546\" y1=\"44\" x2=\"552\" y2=\"44\" stroke-width=\"2.5\"/></g><g fill=\"#1c1917\" font-family=\"system-ui,sans-serif\" font-size=\"24\" font-weight=\"700\" text-anchor=\"middle\"><text x=\"111\" y=\"86\">1. Doble cara</text><text x=\"111\" y=\"118\" font-weight=\"400\">Borde corto</text><text x=\"330\" y=\"86\">2. Doblar</text><text x=\"330\" y=\"118\" font-weight=\"400\">Por mitad</text><text x=\"549\" y=\"86\">3. Engrapar</text><text x=\"549\" y=\"118\" font-weight=\"400\">Listo uso</text></g></svg>"
    }
}

fn work_faq_pairs(work_id: &str, is_en: bool) -> &'static [(&'static str, &'static str)] {
    match (work_id, is_en) {
        ("felices", false) => &[
            ("Copia libre en escuela o iglesia", "Sí. Todo el cuaderno es libre (CC0). Sale claro en casa o papelería común."),
            ("Papel Carta o A4", "Usa Carta en América y EE. UU. Usa A4 en Europa, África y Asia. Los dos traen 27 hojas sin cortes."),
            ("Sin cuenta ni red en papelería", "Sí. Bajas el PDF desde tu celular sin cuenta. Luego lo llevas en USB o WhatsApp."),
        ],
        ("felices", true) => &[
            ("Can I copy these pages for free?", "Yes. All 27 pages are free (CC0 1.0). Bold black lines copy well on cheap paper."),
            ("Letter or A4 paper?", "Pick Letter in the US and Latin America. Pick A4 elsewhere. Both fit all 27 pages cleanly."),
            ("Need an account or Wi-Fi at the shop?", "No. Make the PDF on your phone, put it on a USB drive, and print anywhere."),
        ],
        ("evangelios", false) => &[
            ("Orden de los 4 Evangelios", "Cada libro va seguido en 104 partes sin saltos. Sirve para leer en mesa o en grupo."),
            ("Cuántas hojas usa cada guía", "Una parte semanal usa 2 a 4 hojas. Cada folleto tiene máximo 16 hojas para grapar fácil."),
            ("Edición en dos idiomas", "Sí. Puedes juntar dos lenguas lado a lado en 253 idiomas para leer en familia."),
        ],
        _ => &[
            ("How are the Four Gospels laid out?", "Mark, Matthew, Luke, and John run in 104 short parts with no skips. Great for 1-year or 2-year group study."),
            ("How many sheets does a booklet take?", "A weekly part uses 2 to 4 sheets. Each booklet stays at 16 sheets or less so a normal stapler works."),
            ("Can I print two languages side by side?", "Yes. Open the printer and pair any two of 253 languages before you save the PDF."),
        ],
    }
}

fn render_work_extra_html(spec: &WorkLandingPageSpec) -> String {
    let is_en = spec.lang == "en";
    let mut out = String::new();
    if spec.work_id == "felices" {
        if is_en {
            out.push_str(&format!(
                "<h2>Preview of Printable Coloring Plates</h2>\
                 <div class=\"pv-grid\">\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/06.jpg\" alt=\"Plate 6 Matthew 5:3a Beatitudes coloring page Blessed are the poor in spirit printable PDF\"><figcaption>Plate 6 · Blessed are the poor in spirit (Matt 5:3a)</figcaption></figure>\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/08.jpg\" alt=\"Plate 8 Matthew 5:4a coloring sheet Blessed are those who mourn free printable PDF\"><figcaption>Plate 8 · Those who mourn shall be comforted (Matt 5:4a)</figcaption></figure>\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/10.jpg\" alt=\"Plate 10 Matthew 5:5a coloring plate Blessed are the meek printable PDF\"><figcaption>Plate 10 · The meek shall inherit the earth (Matt 5:5a)</figcaption></figure>\
                 </div>\
                 <h2>Complete Matthew 5:1–12 Beatitudes Guide (27 Plates)</h2>\
                 <ul class=\"facts\">\
                 <li><strong>Plates 1–11 (Cover &amp; Matt 5:2–5):</strong> Title, guards, divider, opening, poor in spirit, comfort, and meekness.</li>\
                 <li><strong>Plates 12–19 (Matt 5:6–9):</strong> Hunger for righteousness, mercy, purity of heart, and peacemakers.</li>\
                 <li><strong>Plates 20–27 (Matt 5:10–12, 5:1 &amp; colophon):</strong> Endurance, joy, mountain setting, and closing colophon.</li>\
                 </ul>",
                r = escape_html(spec.rel_root)
            ));
        } else {
            out.push_str(&format!(
                "<h2>Hojas para pintar (Mateo 5)</h2>\
                 <div class=\"pv-grid\">\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/06.jpg\" alt=\"Lámina 6 para pintar Mateo 5:3a\"><figcaption>Hoja 6 · Pobres de fe (Mt 5:3)</figcaption></figure>\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/08.jpg\" alt=\"Lámina 8 para pintar Mateo 5:4a\"><figcaption>Hoja 8 · Los que lloran (Mt 5:4)</figcaption></figure>\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/10.jpg\" alt=\"Lámina 10 para pintar Mateo 5:5a\"><figcaption>Hoja 10 · Los mansos (Mt 5:5)</figcaption></figure>\
                 </div>\
                 <h2>Guía de las 27 hojas (Mateo 5)</h2>\
                 <ul class=\"facts\">\
                 <li><strong>Hojas 1–11:</strong> Tapa, paz y dichos de fe (Mt 5:2–5).</li>\
                 <li><strong>Hojas 12–19:</strong> Sed del bien, perdón y paz (Mt 5:6–9).</li>\
                 <li><strong>Hojas 20–27:</strong> Gozo, monte y cierre (Mt 5:10–12).</li>\
                 </ul>",
                r = escape_html(spec.rel_root)
            ));
        }
    } else if is_en {
        let mrk_sh = crate::seo_pillar_enrichment::compute_duplex_sheet_budget(20, true);
        let mat_sh = crate::seo_pillar_enrichment::compute_duplex_sheet_budget(32, true);
        let luk_sh = crate::seo_pillar_enrichment::compute_duplex_sheet_budget(30, true);
        let jhn_sh = crate::seo_pillar_enrichment::compute_duplex_sheet_budget(24, true);
        out.push_str(&format!(
            "<h2>Open Booklet Preview (Letter / A4)</h2>\
             <svg class=\"pv-svg\" viewBox=\"0 0 600 190\" role=\"img\" aria-label=\"Open Gospel booklet preview\"><g stroke=\"#1c1917\" stroke-width=\"1.4\"><rect x=\"24\" y=\"16\" width=\"276\" height=\"158\" rx=\"4\" fill=\"#faf8f4\"/><rect x=\"300\" y=\"16\" width=\"276\" height=\"158\" rx=\"4\" fill=\"#fff\"/></g><line x1=\"300\" y1=\"16\" x2=\"300\" y2=\"174\" stroke=\"#69300c\" stroke-dasharray=\"4 3\"/><g fill=\"#1c1917\"><rect x=\"296\" y=\"54\" width=\"8\" height=\"3\"/><rect x=\"296\" y=\"122\" width=\"8\" height=\"3\"/></g><g font-family=\"system-ui,sans-serif\" text-anchor=\"middle\" fill=\"#4a4036\" font-size=\"22\"><text x=\"162\" y=\"64\" font-size=\"26\" font-weight=\"700\" fill=\"#1c1917\">Mark · Matt</text><text x=\"162\" y=\"100\">104 parts</text><text x=\"162\" y=\"136\">Letter / A4</text></g><text x=\"320\" y=\"48\" font-size=\"22\" font-weight=\"700\" fill=\"#69300c\">11.5 pt · B&amp;W</text><path d=\"M320 72h230M320 92h212M320 112h230M320 132h196\" stroke=\"#1c1917\" stroke-width=\"2\"/><text x=\"560\" y=\"162\" text-anchor=\"end\" font-size=\"22\" fill=\"#4a4036\">p.1</text></svg>\
             <h2>The Four Gospels Included for Printing (Letter / A4)</h2>\
             <table class=\"gtbl\"><thead><tr><th>Gospel</th><th>Chapters</th><th>Key Focus</th><th>Folded booklet</th></tr></thead><tbody>\
             <tr><td>Mark</td><td>16</td><td>Fast-paced action &amp; service</td><td>{mrk_sh} sheets</td></tr>\
             <tr><td>Matthew</td><td>28</td><td>Sermon on the Mount &amp; Kingdom</td><td>{mat_sh} sheets</td></tr>\
             <tr><td>Luke</td><td>24</td><td>Parables, compassion &amp; prayer</td><td>{luk_sh} sheets</td></tr>\
             <tr><td>John</td><td>21</td><td>Signs, Light &amp; Word of Life</td><td>{jhn_sh} sheets</td></tr>\
             </tbody></table>"
        ));
    } else {
        let mrk_sh = crate::seo_pillar_enrichment::compute_duplex_sheet_budget(20, true);
        let mat_sh = crate::seo_pillar_enrichment::compute_duplex_sheet_budget(32, true);
        let luk_sh = crate::seo_pillar_enrichment::compute_duplex_sheet_budget(30, true);
        let jhn_sh = crate::seo_pillar_enrichment::compute_duplex_sheet_budget(24, true);
        out.push_str(&format!(
            "<h2>Vista de folleto abierto (Carta / A4)</h2>\
             <svg class=\"pv-svg\" viewBox=\"0 0 600 190\" role=\"img\" aria-label=\"Vista de folleto abierto\"><g stroke=\"#1c1917\" stroke-width=\"1.4\"><rect x=\"24\" y=\"16\" width=\"276\" height=\"158\" rx=\"4\" fill=\"#faf8f4\"/><rect x=\"300\" y=\"16\" width=\"276\" height=\"158\" rx=\"4\" fill=\"#fff\"/></g><line x1=\"300\" y1=\"16\" x2=\"300\" y2=\"174\" stroke=\"#69300c\" stroke-dasharray=\"4 3\"/><g fill=\"#1c1917\"><rect x=\"296\" y=\"54\" width=\"8\" height=\"3\"/><rect x=\"296\" y=\"122\" width=\"8\" height=\"3\"/></g><g font-family=\"system-ui,sans-serif\" text-anchor=\"middle\" fill=\"#4a4036\" font-size=\"22\"><text x=\"162\" y=\"64\" font-size=\"26\" font-weight=\"700\" fill=\"#1c1917\">Marcos · Mateo</text><text x=\"162\" y=\"100\">104 partes</text><text x=\"162\" y=\"136\">Carta / A4</text></g><text x=\"320\" y=\"48\" font-size=\"22\" font-weight=\"700\" fill=\"#69300c\">11.5 pt · Negro</text><path d=\"M320 72h230M320 92h212M320 112h230M320 132h196\" stroke=\"#1c1917\" stroke-width=\"2\"/><text x=\"560\" y=\"162\" text-anchor=\"end\" font-size=\"22\" fill=\"#4a4036\">p.1</text></svg>\
             <h2>Los cuatro Evangelios en papel</h2>\
             <table class=\"gtbl\"><thead><tr><th>Libro</th><th>Partes</th><th>Tema</th><th>Folleto</th></tr></thead><tbody>\
             <tr><td>Marcos</td><td>16</td><td>Obra y ayuda</td><td>{mrk_sh} hojas</td></tr>\
             <tr><td>Mateo</td><td>28</td><td>Monte y Reino</td><td>{mat_sh} hojas</td></tr>\
             <tr><td>Lucas</td><td>24</td><td>Fe y perdón</td><td>{luk_sh} hojas</td></tr>\
             <tr><td>Juan</td><td>21</td><td>Luz y vida</td><td>{jhn_sh} hojas</td></tr>\
             </tbody></table>"
        ));
    }
    let faq_heading = if is_en { "Frequently Asked Questions" } else { "Dudas comunes" };
    out.push_str(&format!("<h2>{}</h2>", faq_heading));
    for (q, a) in work_faq_pairs(spec.work_id, is_en) {
        out.push_str(&format!(
            "<details class=\"faq-it\"><summary>{}</summary><p>{}</p></details>",
            escape_html(q),
            escape_html(a)
        ));
    }
    out
}

fn render_work_landing_html(spec: &WorkLandingPageSpec, origin: &str) -> String {
    let base = origin.trim_end_matches('/');
    let canonical = format!("{}{}", base, spec.url_path);
    let hub_url = format!("{}{}", base, spec.hub_path);
    let es_url = format!("{}/{}/es/", base, spec.work_id);
    let en_url = format!("{}/{}/en/", base, spec.work_id);
    let og_img = format!("{}/og.png", base);
    let sec_tags = render_static_security_meta_tags();

    let hreflangs = format!(
        "<link rel=\"alternate\" hreflang=\"x-default\" href=\"{}\">\n\
         <link rel=\"alternate\" hreflang=\"es\" href=\"{}\">\n\
         <link rel=\"alternate\" hreflang=\"en\" href=\"{}\">\n",
        escape_html(&hub_url),
        escape_html(&es_url),
        escape_html(&en_url),
    );

    let faq_json: String = work_faq_pairs(spec.work_id, spec.lang == "en")
        .iter()
        .map(|(q, a)| {
            format!(
                "{{\"@type\":\"Question\",\"name\":\"{}\",\"acceptedAnswer\":{{\"@type\":\"Answer\",\"text\":\"{}\"}}}}",
                json_escape_inner(q),
                json_escape_inner(a),
            )
        })
        .collect::<Vec<_>>()
        .join(",");

    let ld_json = format!(
        "{{\"@context\":\"https://schema.org\",\"@graph\":[{{\"@type\":\"Book\",\"name\":\"{name}\",\"description\":\"{desc}\",\"inLanguage\":\"{lang}\",\"bookFormat\":\"https://schema.org/EBook\",\"isAccessibleForFree\":true,\"license\":\"https://creativecommons.org/publicdomain/zero/1.0/\",\"url\":\"{can}\"}},{{\"@type\":\"BreadcrumbList\",\"itemListElement\":[{{\"@type\":\"ListItem\",\"position\":1,\"name\":\"Ekovoz\",\"item\":\"{base}/\"}},{{\"@type\":\"ListItem\",\"position\":2,\"name\":\"{work}\",\"item\":\"{can}\"}}]}},{{\"@type\":\"FAQPage\",\"mainEntity\":[{faq}]}}]}}",
        name = json_escape_inner(spec.h1),
        desc = json_escape_inner(spec.meta_desc),
        lang = json_escape_inner(spec.lang),
        can = json_escape_inner(&canonical),
        base = json_escape_inner(base),
        work = json_escape_inner(spec.work_id),
        faq = faq_json,
    );

    let facts_html: String = spec
        .facts
        .iter()
        .map(|f| format!("<li>{}</li>", escape_html(f)))
        .collect();
    let quotes_html: String = spec
        .sample_quotes
        .iter()
        .map(|(cite, q)| {
            format!(
                "<blockquote class=\"qt\"><cite>{}</cite>{}</blockquote>",
                escape_html(cite),
                escape_html(q)
            )
        })
        .collect();
    let guide_html: String = spec
        .print_guide_steps
        .iter()
        .map(|s| format!("<li>{}</li>", escape_html(s)))
        .collect();
    let fold_svg = render_folding_diagram_svg(spec.lang == "en");
    let extra_html = render_work_extra_html(spec);

    let css = crate::seo_portal_theme::WORK_LANDING_CSS;

    let actions_aria = if spec.lang == "es" {
        "Acciones principales de impresión"
    } else {
        "Primary Print Actions"
    };
    format!(
        "<!DOCTYPE html>\n<html lang=\"{lang}\" dir=\"ltr\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n{sec}<title>{title}</title>\n<meta name=\"description\" content=\"{desc}\">\n<link rel=\"canonical\" href=\"{can}\">\n{hreflangs}<meta property=\"og:type\" content=\"book\">\n<meta property=\"og:title\" content=\"{title}\">\n<meta property=\"og:description\" content=\"{desc}\">\n<meta property=\"og:url\" content=\"{can}\">\n<meta property=\"og:image\" content=\"{og}\">\n<meta name=\"twitter:card\" content=\"summary_large_image\">\n<script type=\"application/ld+json\">{ld}</script>\n<style>{css}</style>\n</head>\n<body>\n<main>\n<header class=\"hd\"><a class=\"btn\" href=\"{rel_root}\">← Ekovoz</a><span class=\"bdg\">{badge}</span></header>\n<section class=\"hero\"><h1>{h1}</h1>\n<p class=\"meta\">{lead}</p>\n<nav class=\"grid\" aria-label=\"{actions_aria}\"><a class=\"btn p\" href=\"{cta1_href}\">{cta1_lbl}</a><a class=\"btn\" href=\"{cta2_href}\">{cta2_lbl}</a><a class=\"btn\" href=\"{sis_href}\">{sis_lbl}</a></nav></section>\n<h2>{facts_h}</h2>\n<ul class=\"facts\">{facts}</ul>\n<h2>{sample_h}</h2>\n{quotes}\n<h2>{guide_h}</h2>\n{fold_svg}\n<ol class=\"facts\">{guide}</ol>\n{extra_html}\n<footer class=\"tags\" aria-label=\"{alt_lbl}\"><a href=\"{sw_es}\">Español</a><a href=\"{sw_en}\">English</a><a href=\"{sw_hub}\">Ekovoz</a><a href=\"{rel_root}datos/\">Datos abiertos</a></footer>\n</main>\n</body>\n</html>\n",
        lang = escape_html(spec.lang),
        sec = sec_tags,
        title = escape_html(spec.title),
        desc = escape_html(spec.meta_desc),
        can = escape_html(&canonical),
        hreflangs = hreflangs,
        og = escape_html(&og_img),
        ld = ld_json,
        css = css,
        rel_root = escape_html(spec.rel_root),
        badge = escape_html(spec.badge),
        h1 = escape_html(spec.h1),
        lead = escape_html(spec.lead),
        cta1_href = escape_html(spec.cta_primary_href),
        cta1_lbl = escape_html(spec.cta_primary_label),
        cta2_href = escape_html(spec.cta_secondary_href),
        cta2_lbl = escape_html(spec.cta_secondary_label),
        sis_href = escape_html(spec.sister_work_href),
        sis_lbl = escape_html(spec.sister_work_label),
        facts_h = escape_html(spec.facts_heading),
        facts = facts_html,
        sample_h = escape_html(spec.sample_heading),
        quotes = quotes_html,
        guide_h = escape_html(spec.print_guide_heading),
        fold_svg = fold_svg,
        guide = guide_html,
        extra_html = extra_html,
        alt_lbl = escape_html(spec.alt_links_label),
        sw_es = escape_html(spec.switch_es_href),
        sw_en = escape_html(spec.switch_en_href),
        sw_hub = escape_html(spec.switch_hub_href),
    )
}

pub fn emit_verified_work_landing_pages(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<Vec<String>, String> {
    let origin = crate::seo_origin::resolve_canonical_origin(workspace_root);
    let mut emitted = Vec::with_capacity(WORK_LANDING_SPECS.len());
    for spec in WORK_LANDING_SPECS {
        let html = render_work_landing_html(spec, &origin);
        if html.len() > MAX_WORK_LANDING_BYTES {
            return Err(format!(
                "Generated work landing web/{}/index.html ({} B) exceeds {} B limit",
                spec.rel_dir,
                html.len(),
                MAX_WORK_LANDING_BYTES
            ));
        }
        let target_dir = web_dir.join(spec.rel_dir);
        fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
        fs::write(target_dir.join("index.html"), html).map_err(|e| e.to_string())?;
        emitted.push(format!("{}/index.html", spec.rel_dir));
    }
    Ok(emitted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_work_landings_are_substantial_and_cross_linked() {
        for spec in WORK_LANDING_SPECS {
            let html = render_work_landing_html(spec, "https://ekovoz.github.io");
            assert!(
                html.len() <= MAX_WORK_LANDING_BYTES,
                "{} exceeds {} B ({})",
                spec.rel_dir,
                MAX_WORK_LANDING_BYTES,
                html.len()
            );
            assert!(!html.contains("…"), "{} must not truncate sample quotes", spec.rel_dir);
            let body_only = html.split("<body>").nth(1).unwrap_or("");
            let words = body_only
                .split('<')
                .map(|chunk| chunk.split('>').nth(1).unwrap_or(chunk))
                .collect::<Vec<_>>()
                .join(" ")
                .split_whitespace()
                .count();
            assert!(
                words >= 200,
                "{} must contain >= 200 visible words (got {})",
                spec.rel_dir,
                words
            );
            assert!(
                html.matches("?work=").count() <= 1,
                "{} must emit <= 1 ?work= app link (got {})",
                spec.rel_dir,
                html.matches("?work=").count()
            );
        }
        let fel_hub = render_work_landing_html(
            WORK_LANDING_SPECS.iter().find(|s| s.rel_dir == "felices").unwrap(),
            "https://ekovoz.github.io",
        );
        let fel_es = render_work_landing_html(
            WORK_LANDING_SPECS.iter().find(|s| s.rel_dir == "felices/es").unwrap(),
            "https://ekovoz.github.io",
        );
        assert!(fel_hub.contains("Bilingual") || fel_hub.contains("ES / EN"), "Root hub must be bilingual bridge");
        assert_ne!(fel_hub, fel_es);
    }
}
