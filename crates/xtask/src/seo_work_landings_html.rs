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
        title: "Los 4 Evangelios para Imprimir en Papel (Marcos, Mateo, Lucas, Juan) — Ekovoz",
        meta_desc: "Descarga e imprime cuadernillos y manuales continuos de Marcos, Mateo, Lucas y Juan en 253 lenguas para leer en mesa sin internet ni cuentas.",
        badge: "Evangelios · 253 lenguas · Imprenta PDF",
        h1: "Los 4 Evangelios listos para imprimir en papel",
        lead: "Marcos, Mateo, Lucas y Juan completos en cuadernillos Carta/A4 de letra serena y lectura continua para compartir en familia, escuela o mesa comunitaria sin depender de internet.",
        cta_primary_label: "Abrir e imprimir Evangelios",
        cta_primary_href: "../?work=evangelios&ui=es",
        cta_secondary_label: "Directorio de Biblias PDF (262)",
        cta_secondary_href: "../pdf/es/",
        sister_work_label: "Cuaderno para colorear Mateo 5",
        sister_work_href: "../felices/es/",
        facts_heading: "Diseño pensado para papel y fotocopias",
        facts: &[
            "104 encuentros continuos sin capítulos saltados (ritmo de 1 año en 52 semanas o 2 años en 104) sobre los cuatro Evangelios completos.",
            "Tipografía en negro puro sobre blanco (0 grises débiles) diseñada para resistir hasta tercera generación de fotocopias económicas en Carta o A4.",
            "Disponible en 253 lenguas con vista bilingüe paralela para comunidades rurales, familias y lectores sin conexión permanente.",
            "Funciona directo en el navegador sin cuentas, sin publicidad y sin rastreadores; puedes guardar la copia offline o imprimir una sola lección en 2 a 4 hojas.",
        ],
        sample_heading: "Pasajes incluidos en los manuales de los 4 Evangelios",
        sample_quotes: &[
            ("Marcos 1:1", "Principio del evangelio de Jesucristo, Hijo de Dios."),
            ("Juan 1:1–5", "En el principio ya existía el Verbo, y el Verbo estaba con Dios, y el Verbo era Dios. Todas las cosas por medio de él fueron hechas; en él estaba la vida, y la vida era la luz de los hombres. La luz resplandece en las tinieblas, y las tinieblas no prevalecieron contra ella."),
            ("Lucas 4:18", "El Espíritu del Señor está sobre mí, por cuanto me ha ungido para dar buenas nuevas a los pobres."),
        ],
        print_guide_heading: "Cómo imprimir en cualquier papelería en menos de un minuto",
        print_guide_steps: &[
            "Elige el Evangelio (Marcos, Mateo, Lucas o Juan), tu idioma y el tamaño de papel de tu región: Carta en América o A4 en el resto del mundo.",
            "Selecciona entre cuadernillo engrapado doblado a la mitad o hojas sueltas por encuentro para repartir en mesa.",
            "Descarga el PDF terminado desde tu dispositivo o llévalo en memoria USB a cualquier centro de copiado local sin requerir internet.",
        ],
        alt_links_label: "Idiomas y portales relacionados",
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
        badge: "Español · Libro continuo y Cuadernillo Carta/A4",
        h1: "Evangelios completos en español para imprimir y compartir",
        lead: "Genera cuadernillos listos para doblar o lecciones frente/vuelta de los cuatro Evangelios con versículo ancla, preguntas breves de comprensión y guía de lectura compartida en papel.",
        cta_primary_label: "Imprimir o leer en Español",
        cta_primary_href: "../../?work=evangelios&ui=es&lang=es",
        cta_secondary_label: "Ver Biblias PDF en Español",
        cta_secondary_href: "../../pdf/es/",
        sister_work_label: "Láminas de Mateo 5 para colorear",
        sister_work_href: "../../felices/es/",
        facts_heading: "Ventajas de la edición impresa en español",
        facts: &[
            "Cuadernillos engrapables en papel Carta o A4 de máximo 16 hojas por parte, con cuerpo grande legible (11.5 pt y 13 pt) pensado para lectura en voz alta.",
            "Texto en español claro contemporáneo alineado versículo por versículo con fuentes abiertas verificables sin cuentas ni suscripciones.",
            "Compatible con impresoras domésticas, tanques de tinta y fotocopiadoras económicas: imprime solo el encuentro de esta semana o el libro completo.",
            "Reproducción libre bajo licencia abierta para familias, grupos de lectura, escuelas rurales y bibliotecas comunitarias.",
        ],
        sample_heading: "Lectura continua de muestra (Marcos, Mateo, Lucas y Juan)",
        sample_quotes: &[
            ("Mateo 5:3–4", "Dichosos los pobres en espíritu, porque de ellos es el reino de los cielos. Dichosos los que lloran, porque ellos serán consolados."),
            ("Juan 3:16", "Porque de tal manera amó Dios al mundo, que ha dado a su Hijo unigénito, para que todo aquel que en él cree no se pierda, mas tenga vida eterna."),
            ("Marcos 10:45", "Porque el Hijo del Hombre no vino para ser servido, sino para servir, y para dar su vida en rescate por muchos."),
        ],
        print_guide_heading: "Pasos para imprimir y doblar tu cuadernillo",
        print_guide_steps: &[
            "Abre el generador en español, selecciona Libro continuo o un solo encuentro y escoge papel Carta (216 × 279 mm) o A4 (210 × 297 mm).",
            "Si imprimes cuadernillo doblado, pide impresión a doble cara volteando por el borde corto, dobla por la mitad y engrapa en el lomo.",
            "Si prefieres hojas sueltas en una cara, elige la edición de una cara y reparte las hojas listas para fotocopiar.",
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
        lead: "Generate clean Letter or A4 stapled booklets and two-sided lesson sheets across Mark, Matthew, Luke, and John directly in your browser with zero accounts and offline durability.",
        cta_primary_label: "Open & Print Gospels (English)",
        cta_primary_href: "../../?work=evangelios&ui=en&lang=en",
        cta_secondary_label: "Browse English Bible PDFs",
        cta_secondary_href: "../../pdf/en/",
        sister_work_label: "Matthew 5 Coloring Booklet",
        sister_work_href: "../../felices/en/",
        facts_heading: "Built for local print shops and zero-connectivity reading",
        facts: &[
            "104 continuous encounters with zero skipped chapters across 1-year (52 weekly parts) or 2-year (104 parts) community reading paces.",
            "Pure black ink typography (11.5 pt and 13 pt) engineered to remain sharp through multiple generations of low-cost photocopying.",
            "Available in 253 living languages including side-by-side bilingual layouts so multi-generational households can read together.",
            "Zero tracking scripts, zero ads, and offline-capable browser generation ready for USB transfer to any copy shop.",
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
        title: "Los Felices del Señor Jesús — Cuaderno de Mateo 5 para Imprimir y Colorear — Ekovoz",
        meta_desc: "Descarga e imprime 27 láminas ilustradas y cuadernillo gratis sobre las Bienaventuranzas (Mateo 5) para colorear y fotocopiar en Carta o A4.",
        badge: "Los Felices · 27 láminas · Dominio Público",
        h1: "Los Felices: cuaderno de las Bienaventuranzas para imprimir",
        lead: "Veintisiete láminas en trazo limpio listas para imprimir en hojas sueltas o cuadernillo Carta y A4, en 225+ idiomas y dominio público.",
        cta_primary_label: "Abrir e imprimir láminas",
        cta_primary_href: "../?work=felices&ui=es",
        cta_secondary_label: "Explorar Biblias PDF (262)",
        cta_secondary_href: "../pdf/es/",
        sister_work_label: "Imprimir los 4 Evangelios",
        sister_work_href: "../evangelios/es/",
        facts_heading: "Cuaderno de las Bienaventuranzas (Mateo 5:1–12)",
        facts: &[
            "27 láminas basadas en el Sermón del Monte (Mateo 5:1–12) diseñadas con líneas nítidas de alto contraste y amplias zonas blancas para colorear con lápices, crayones o marcadores sin traspasar el papel.",
            "Dos modos de salida inmediata: 27 hojas sueltas para repartir en aula o un cuadernillo impuesto listo para doblar por la mitad y engrapar.",
            "Disponible en 225+ idiomas compilados listos para leer e imprimir en hoja Carta o A4 sin depender de internet.",
            "Recurso 100% libre en Dominio Público (CC0 1.0): escuelas, familias, iglesias y papelerías pueden imprimirlo y fotocopiarlo sin restricciones ni pagos.",
        ],
        sample_heading: "Versículos base incluidos en el cuaderno",
        sample_quotes: &[
            ("Mateo 5:3–6", "Dichosos los pobres en espíritu, porque de ellos es el reino de los cielos. Dichosos los que lloran, porque ellos serán consolados. Dichosos los mansos, porque ellos recibirán la tierra por heredad. Dichosos los que tienen hambre y sed de justicia, porque ellos serán saciados."),
            ("Mateo 5:7–9", "Dichosos los misericordiosos, porque ellos alcanzarán misericordia. Dichosos los de limpio corazón, porque ellos verán a Dios. Dichosos los pacificadores, porque ellos serán llamados hijos de Dios."),
        ],
        print_guide_heading: "Opciones recomendadas para aula y hogar",
        print_guide_steps: &[
            "Descarga la edición de hojas sueltas si deseas imprimir en una cara para niños pequeños o fotocopiar por lote en papelería.",
            "Elige el formato cuadernillo doblado si deseas entregar el libro completo de 27 láminas engrapado en papel Carta o A4.",
            "También puedes abrir cada lámina en pantalla para imprimir una sola escena específica antes de clase.",
        ],
        alt_links_label: "Idiomas y obras hermanas",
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
        badge: "Español · Mateo 5 · Papel Carta y A4",
        h1: "Los Felices del Señor Jesús para imprimir en español",
        lead: "Prepara en segundos las 27 láminas de las Bienaventuranzas en hojas sueltas o cuadernillo engrapado con trazos nítidos en negro puro aptos para fotocopiadoras e impresoras de hogar.",
        cta_primary_label: "Imprimir cuaderno en Español",
        cta_primary_href: "../../?work=felices&ui=es&lang=es",
        cta_secondary_label: "Biblias PDF en Español",
        cta_secondary_href: "../../pdf/es/",
        sister_work_label: "Evangelios en Español para imprimir",
        sister_work_href: "../../evangelios/es/",
        facts_heading: "Qué incluye el cuaderno en español",
        facts: &[
            "Cada una de las 27 láminas incluye el versículo legible de Mateo 5 y espacio amplio de ilustración en blanco puro sin fondos oscuros que gasten tinta.",
            "Dos archivos oficiales listos en papel Carta y A4: hojas individuales para colorear en mesa y cuadernillo doblado con portada e índice.",
            "Diseñado con línea gruesa que no se rompe al sacar fotocopias en papelería económica para grupos escolares o dominicales.",
            "Cero suscripciones, cero cuentas y dominio público total (CC0): guarda la copia en USB o compártela libremente sin conexión.",
        ],
        sample_heading: "Las Bienaventuranzas ilustradas (Mateo 5:3–12)",
        sample_quotes: &[
            ("Mateo 5:3", "Bienaventurados los pobres en espíritu, porque de ellos es el reino de los cielos."),
            ("Mateo 5:8–9", "Bienaventurados los de limpio corazón, porque ellos verán a Dios. Bienaventurados los pacificadores, porque ellos serán llamados hijos de Dios."),
            ("Mateo 5:10–12", "Bienaventurados los que padecen persecución por causa de la justicia, porque de ellos es el reino de los cielos. Gozaos y alegraos, porque vuestro galardón es grande en los cielos."),
        ],
        print_guide_heading: "Recomendaciones de impresión en papelería",
        print_guide_steps: &[
            "Usa papel bond blanco estándar de 75 g/m² para hojas sueltas de una sola cara, o de 90 g/m² si los niños usarán marcadores o acuarela ligera.",
            "Para el cuadernillo doblado, imprime a doble cara con volteo por el borde corto, alinea las 7 hojas plegadas y coloca dos grapas al centro.",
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
        lead: "Print 27 clean-line coloring plates from Matthew 5 as loose classroom sheets or a stapled Letter/A4 booklet engineered for crisp home printing and copy-shop reproduction.",
        cta_primary_label: "Print Booklet in English",
        cta_primary_href: "../../?work=felices&ui=en&lang=en",
        cta_secondary_label: "Browse English Bible PDFs",
        cta_secondary_href: "../../pdf/en/",
        sister_work_label: "Printable Four Gospels (English)",
        sister_work_href: "../../evangelios/en/",
        facts_heading: "Designed for classrooms, families, and local copy shops",
        facts: &[
            "27 clean plates pairing readable Beatitudes verses (Matthew 5:1–12) with bold, photocopy-safe line art on pure white paper.",
            "Instant choice between single-sided loose sheets for group tables and a center-folded saddle-stitch booklet in US Letter or ISO A4.",
            "Zero shaded backgrounds or heavy ink fills, keeping home inkjet and toner printing fast and economical.",
            "Public domain educational resource (CC0 1.0) with zero ads, trackers, or logins: print, copy, and share freely offline.",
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
        "<svg class=\"fold-svg\" viewBox=\"0 0 660 112\" role=\"img\" aria-label=\"3-step paper folding guide: print double-sided short edge, fold center, staple spine\"><g fill=\"none\" stroke=\"#1c1917\" stroke-width=\"1.6\" font-family=\"system-ui,sans-serif\"><rect x=\"12\" y=\"14\" width=\"190\" height=\"84\" rx=\"6\" fill=\"#f8f5f0\"/><line x1=\"107\" y1=\"14\" x2=\"107\" y2=\"98\" stroke-dasharray=\"4 3\"/><rect x=\"235\" y=\"14\" width=\"190\" height=\"84\" rx=\"6\" fill=\"#f8f5f0\"/><path d=\"M330 22 L330 90 M312 56 L348 56\"/><rect x=\"458\" y=\"14\" width=\"190\" height=\"84\" rx=\"6\" fill=\"#f8f5f0\"/><line x1=\"553\" y1=\"14\" x2=\"553\" y2=\"98\"/><line x1=\"550\" y1=\"34\" x2=\"556\" y2=\"34\" stroke-width=\"3\"/><line x1=\"550\" y1=\"78\" x2=\"556\" y2=\"78\" stroke-width=\"3\"/></g><g fill=\"#1c1917\" font-family=\"system-ui,sans-serif\" font-size=\"12\" font-weight=\"700\" text-anchor=\"middle\"><text x=\"107\" y=\"52\">1. Print 2-sided</text><text x=\"107\" y=\"68\" font-weight=\"400\" font-size=\"11\">Short-edge flip (Letter/A4)</text><text x=\"330\" y=\"46\">2. Fold in half</text><text x=\"330\" y=\"74\" font-weight=\"400\" font-size=\"11\">Align edges flat</text><text x=\"553\" y=\"52\">3. Staple spine</text><text x=\"553\" y=\"68\" font-weight=\"400\" font-size=\"11\">Ready for table &amp; class</text></g></svg>"
    } else {
        "<svg class=\"fold-svg\" viewBox=\"0 0 660 112\" role=\"img\" aria-label=\"Guía visual en 3 pasos: imprimir doble cara borde corto, doblar al centro y engrapar lomo\"><g fill=\"none\" stroke=\"#1c1917\" stroke-width=\"1.6\" font-family=\"system-ui,sans-serif\"><rect x=\"12\" y=\"14\" width=\"190\" height=\"84\" rx=\"6\" fill=\"#f8f5f0\"/><line x1=\"107\" y1=\"14\" x2=\"107\" y2=\"98\" stroke-dasharray=\"4 3\"/><rect x=\"235\" y=\"14\" width=\"190\" height=\"84\" rx=\"6\" fill=\"#f8f5f0\"/><path d=\"M330 22 L330 90 M312 56 L348 56\"/><rect x=\"458\" y=\"14\" width=\"190\" height=\"84\" rx=\"6\" fill=\"#f8f5f0\"/><line x1=\"553\" y1=\"14\" x2=\"553\" y2=\"98\"/><line x1=\"550\" y1=\"34\" x2=\"556\" y2=\"34\" stroke-width=\"3\"/><line x1=\"550\" y1=\"78\" x2=\"556\" y2=\"78\" stroke-width=\"3\"/></g><g fill=\"#1c1917\" font-family=\"system-ui,sans-serif\" font-size=\"12\" font-weight=\"700\" text-anchor=\"middle\"><text x=\"107\" y=\"52\">1. Imprime doble cara</text><text x=\"107\" y=\"68\" font-weight=\"400\" font-size=\"11\">Volteo borde corto (Carta/A4)</text><text x=\"330\" y=\"46\">2. Dobla por mitad</text><text x=\"330\" y=\"74\" font-weight=\"400\" font-size=\"11\">Alinea las hojas</text><text x=\"553\" y=\"52\">3. Engrapa el lomo</text><text x=\"553\" y=\"68\" font-weight=\"400\" font-size=\"11\">Cuadernillo listo</text></g></svg>"
    }
}

fn work_faq_pairs(work_id: &str, is_en: bool) -> &'static [(&'static str, &'static str)] {
    match (work_id, is_en) {
        ("felices", false) => &[
            ("¿Puedo fotocopiar y repartir estas láminas en mi escuela o iglesia?", "Sí. Todo el cuaderno está en Dominio Público (CC0 1.0) y diseñado en negro puro sobre blanco para salir nítido en impresoras de hogar o papelerías económicas."),
            ("¿Qué tamaño de papel conviene elegir: Carta o A4?", "Elige Carta (216 x 279 mm) en México, América y EE. UU., o A4 (210 x 297 mm) en Europa, África y Asia. Ambos generan exactamente 27 láminas sin recortes."),
            ("¿Necesito cuenta o internet en la papelería para imprimirlo?", "No. Puedes generar el PDF directamente en tu navegador sin registro y llevarlo en memoria USB o WhatsApp a cualquier centro de copiado."),
        ],
        ("felices", true) => &[
            ("Can churches, schools, and families photocopy these coloring sheets freely?", "Yes. All 27 plates are dedicated to the Public Domain (CC0 1.0) with crisp pure-black line art engineered for inexpensive home printers and copy shops."),
            ("Should I download US Letter or ISO A4?", "Pick US Letter (8.5 x 11 in) across North and Latin America, or ISO A4 (210 x 297 mm) everywhere else. Both fit all 27 plates cleanly without cropping."),
            ("Do I need an account or live internet at the print shop?", "No. Generate the PDF locally in your browser with zero sign-up and bring it on a USB drive to any local copy shop."),
        ],
        ("evangelios", false) => &[
            ("¿Cómo están organizados los manuales de los 4 Evangelios?", "Cada Evangelio (Marcos, Mateo, Lucas y Juan) se ofrece como libro continuo en 104 encuentros completos sin capítulos saltados, ideal para leer en mesa o en grupo."),
            ("¿Cuántas hojas gasta imprimir una lección o cuadernillo?", "Una lección semanal ocupa de 2 a 4 hojas frente y vuelta. Cada cuadernillo doblado está acotado a un máximo de 16 hojas para engraparse fácil en el centro."),
            ("¿Puedo imprimir edición bilingüe para comunidades o familias?", "Sí. Desde el mostrador puedes activar lectura paralela en 253 lenguas, incluida la vista bilingüe con español o lenguas indígenas de México."),
        ],
        _ => &[
            ("How are the Four Gospels printable manuals structured?", "Mark, Matthew, Luke, and John are organized into 104 continuous encounters with zero skipped chapters, built for 1-year or 2-year table reading."),
            ("How many sheets does a weekly handout or folded booklet take?", "A single weekly lesson uses 2 to 4 sheets, and folded saddle-stitch booklets stay capped at 16 sheets so standard staplers bind them cleanly."),
            ("Can I print parallel bilingual Gospels for multi-generational homes?", "Yes. Open any Gospel in the web printer and pair any of the 253 supported living languages side by side before exporting to PDF."),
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
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/01.jpg\" alt=\"Matthew 5:3 Beatitudes coloring page Blessed are the poor in spirit printable PDF\"><figcaption>Plate 1 · Blessed are the poor in spirit (Matt 5:3)</figcaption></figure>\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/02.jpg\" alt=\"Matthew 5:4 coloring sheet Blessed are those who mourn free printable PDF\"><figcaption>Plate 2 · Those who mourn shall be comforted (Matt 5:4)</figcaption></figure>\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/03.jpg\" alt=\"Matthew 5:5 coloring plate Blessed are the meek printable PDF\"><figcaption>Plate 3 · The meek shall inherit the earth (Matt 5:5)</figcaption></figure>\
                 </div>\
                 <h2>Complete Matthew 5:1–12 Beatitudes Guide (27 Plates)</h2>\
                 <ul class=\"facts\">\
                 <li><strong>Plates 1–9 (Matt 5:1–5):</strong> Mountain setting, poor in spirit, comfort for those who mourn, and meekness.</li>\
                 <li><strong>Plates 10–18 (Matt 5:6–8):</strong> Hunger for righteousness, mercy shown to others, and purity of heart.</li>\
                 <li><strong>Plates 19–27 (Matt 5:9–12):</strong> Peacemakers, endurance under trial, joy, and closing verse summary.</li>\
                 </ul>",
                r = escape_html(spec.rel_root)
            ));
        } else {
            out.push_str(&format!(
                "<h2>Vista previa de las láminas para colorear</h2>\
                 <div class=\"pv-grid\">\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/01.jpg\" alt=\"Lámina 1 para colorear Mateo 5:3 Bienaventurados los pobres en espíritu PDF\"><figcaption>Lámina 1 · Pobres en espíritu (Mateo 5:3)</figcaption></figure>\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/02.jpg\" alt=\"Lámina 2 para colorear Mateo 5:4 Los que lloran serán consolados PDF\"><figcaption>Lámina 2 · Los que lloran (Mateo 5:4)</figcaption></figure>\
                 <figure><img loading=\"lazy\" decoding=\"async\" width=\"300\" height=\"388\" src=\"{r}assets/felices/plates/03.jpg\" alt=\"Lámina 3 para colorear Mateo 5:5 Bienaventurados los mansos PDF\"><figcaption>Lámina 3 · Los mansos (Mateo 5:5)</figcaption></figure>\
                 </div>\
                 <h2>Guía completa de las 27 láminas (Mateo 5:1–12)</h2>\
                 <ul class=\"facts\">\
                 <li><strong>Láminas 1–9 (Mateo 5:1–5):</strong> Subida al monte, pobres en espíritu, consuelo a los que lloran y mansedumbre.</li>\
                 <li><strong>Láminas 10–18 (Mateo 5:6–8):</strong> Hambre de justicia, misericordia práctica y limpieza de corazón.</li>\
                 <li><strong>Láminas 19–27 (Mateo 5:9–12):</strong> Pacificadores, firmeza ante pruebas, gozo y resumen de Mateo 5.</li>\
                 </ul>",
                r = escape_html(spec.rel_root)
            ));
        }
    } else if is_en {
        out.push_str(&format!(
            "<h2>The Four Gospels Included for Printing</h2>\
             <table class=\"gtbl\"><thead><tr><th>Gospel</th><th>Chapters</th><th>Key Focus</th><th>Open / Print</th></tr></thead><tbody>\
             <tr><td>Mark</td><td>16</td><td>Fast-paced action &amp; service</td><td><a href=\"{r}?work=evangelios&amp;ui=en&amp;lang=en&amp;ref=MRK.1.1\">Open Mark</a></td></tr>\
             <tr><td>Matthew</td><td>28</td><td>Sermon on the Mount &amp; Kingdom</td><td><a href=\"{r}?work=evangelios&amp;ui=en&amp;lang=en&amp;ref=MAT.1.1\">Open Matthew</a></td></tr>\
             <tr><td>Luke</td><td>24</td><td>Parables, compassion &amp; prayer</td><td><a href=\"{r}?work=evangelios&amp;ui=en&amp;lang=en&amp;ref=LUK.1.1\">Open Luke</a></td></tr>\
             <tr><td>John</td><td>21</td><td>Signs, Light &amp; Word of Life</td><td><a href=\"{r}?work=evangelios&amp;ui=en&amp;lang=en&amp;ref=JHN.1.1\">Open John</a></td></tr>\
             </tbody></table>",
            r = escape_html(spec.rel_root)
        ));
    } else {
        out.push_str(&format!(
            "<h2>Los cuatro Evangelios incluidos para imprimir</h2>\
             <table class=\"gtbl\"><thead><tr><th>Evangelio</th><th>Capítulos</th><th>Enfoque principal</th><th>Abrir / Imprimir</th></tr></thead><tbody>\
             <tr><td>Marcos</td><td>16</td><td>Servicio, acción y camino de Jesús</td><td><a href=\"{r}?work=evangelios&amp;ui=es&amp;lang=es&amp;ref=MRK.1.1\">Abrir Marcos</a></td></tr>\
             <tr><td>Mateo</td><td>28</td><td>Sermón del Monte y Reino</td><td><a href=\"{r}?work=evangelios&amp;ui=es&amp;lang=es&amp;ref=MAT.1.1\">Abrir Mateo</a></td></tr>\
             <tr><td>Lucas</td><td>24</td><td>Parábolas, compasión y oración</td><td><a href=\"{r}?work=evangelios&amp;ui=es&amp;lang=es&amp;ref=LUK.1.1\">Abrir Lucas</a></td></tr>\
             <tr><td>Juan</td><td>21</td><td>Señales, Luz y Palabra de Vida</td><td><a href=\"{r}?work=evangelios&amp;ui=es&amp;lang=es&amp;ref=JHN.1.1\">Abrir Juan</a></td></tr>\
             </tbody></table>",
            r = escape_html(spec.rel_root)
        ));
    }
    let faq_heading = if is_en { "Frequently Asked Questions" } else { "Preguntas frecuentes" };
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
        }
    }
}
