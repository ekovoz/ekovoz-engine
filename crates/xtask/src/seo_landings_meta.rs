//! Metadatos SEO `CLIR`, OpenGraph de 3 segundos, enlaces de papelería y pares diglósicos
//! para las `263` cápsulas `/pdf/<slug>/` (`OLA-C77`, `Parnas` $\partial_{\text{mut}}(C) = 0$).

use crate::seo_landings_i18n::LandingUiStrings;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalizedSeoMeta {
    pub title: String,
    pub description: String,
    pub og_title: String,
    pub og_description: String,
    pub print_shop_label: &'static str,
    pub bilingual_btn_prefix: &'static str,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
struct MetaTemplate {
    bible_label: &'static str,
    free_print_tail: &'static str,
    tier_word: &'static str,
    books_word: &'static str,
    verses_word: &'static str,
    print_shop_label: &'static str,
    bilingual_btn_prefix: &'static str,
}

const EN_META: MetaTemplate = MetaTemplate {
    bible_label: "Holy Bible PDF (Free · Printable)",
    free_print_tail: "0 ads · Ready to print or read offline at zero cost.",
    tier_word: "Tier",
    books_word: "books",
    verses_word: "verses",
    print_shop_label: "Print-shop Ready (1-sided · No setup)",
    bilingual_btn_prefix: "Parallel Bilingual",
};

const ES_META: MetaTemplate = MetaTemplate {
    bible_label: "Biblia PDF Gratis para Imprimir",
    free_print_tail: "0 anuncios · Lista para imprimir en papelería o leer sin internet.",
    tier_word: "Nivel",
    books_word: "libros",
    verses_word: "versículos",
    print_shop_label: "Listo para papelería (1 cara · Sin ajustes)",
    bilingual_btn_prefix: "Lectura Bilingüe",
};

const AR_META: MetaTemplate = MetaTemplate {
    bible_label: "الكتاب المقدس PDF مجاني للطباعة · Holy Bible PDF",
    free_print_tail: "دون إعلانات · جاهز للطباعة في المكتبة أو القراءة دون اتصال مجاناً.",
    tier_word: "المستوى",
    books_word: "أسفار",
    verses_word: "آية",
    print_shop_label: "جاهز للمكتبة والطباعة (وجه واحد)",
    bilingual_btn_prefix: "قراءة ثنائية اللغة",
};

const FA_META: MetaTemplate = MetaTemplate {
    bible_label: "کتاب مقدس PDF رایگان برای چاپ · Holy Bible PDF",
    free_print_tail: "بدون تبلیغات · آماده چاپ و مطالعه آفلاین رایگان.",
    tier_word: "سطح",
    books_word: "کتاب",
    verses_word: "آیه",
    print_shop_label: "آماده چاپ فوری (یک‌رو · بدون تنظیم)",
    bilingual_btn_prefix: "متن دوزبانه موازی",
};

const UR_META: MetaTemplate = MetaTemplate {
    bible_label: "مقدس بائبل PDF مفت پرنٹ · Holy Bible PDF",
    free_print_tail: "بغیر اشتہار · پرنٹ شاپ پر سیدھے پرنٹ اور آف لائن مطالعے کے لیے مفت۔",
    tier_word: "درجہ",
    books_word: "کتابیں",
    verses_word: "آیات",
    print_shop_label: "پرنٹ شاپ کے لیے تیار (ایک طرفہ)",
    bilingual_btn_prefix: "دو لسانی متوازی مطالعہ",
};

const HI_META: MetaTemplate = MetaTemplate {
    bible_label: "पवित्र बाइबिल PDF निःशुल्क प्रिंट · Holy Bible PDF",
    free_print_tail: "कोई विज्ञापन नहीं · दुकान से सीधे प्रिंट करने या ऑफ़लाइन पढ़ने के लिए तैयार।",
    tier_word: "स्तर",
    books_word: "पुस्तकें",
    verses_word: "पद",
    print_shop_label: "प्रिंट शॉप तैयार (एक-तरफ़ा · बिना सेटिंग)",
    bilingual_btn_prefix: "द्विभाषी समानांतर पाठ",
};

const BN_META: MetaTemplate = MetaTemplate {
    bible_label: "পবিত্র বাইবেল PDF বিনামূল্যে প্রিন্ট · Holy Bible PDF",
    free_print_tail: "বিজ্ঞাপনমুক্ত · প্রিন্ট শপে সরাসরি প্রিন্ট বা অফলাইন পড়ার জন্য প্রস্তুত।",
    tier_word: "স্তর",
    books_word: "বই",
    verses_word: "পদ",
    print_shop_label: "প্রিন্ট শপ প্রস্তুত (একপিঠ · সরাসরি)",
    bilingual_btn_prefix: "দ্বিভাষিক পাঠ",
};

const ID_META: MetaTemplate = MetaTemplate {
    bible_label: "Alkitab PDF Gratis Siap Cetak · Holy Bible PDF",
    free_print_tail: "Tanpa iklan · Siap dicetak di fotokopian atau dibaca offline gratis.",
    tier_word: "Tingkat",
    books_word: "kitab",
    verses_word: "ayat",
    print_shop_label: "Siap Fotokopian (1 Sisi · Langsung Cetak)",
    bilingual_btn_prefix: "Bacaan Dwibahasa",
};

const TR_META: MetaTemplate = MetaTemplate {
    bible_label: "Ücretsiz Yazdırılabilir Kutsal Kitap PDF · Holy Bible PDF",
    free_print_tail: "Reklamsız · Baskı merkezinde hemen yazdırmak veya çevrimdışı okumak için ücretsiz.",
    tier_word: "Seviye",
    books_word: "kitap",
    verses_word: "ayet",
    print_shop_label: "Baskıya Hazır (Tek Yüz · Ayarsız)",
    bilingual_btn_prefix: "İki Dilli Paralel Okuma",
};

const RU_META: MetaTemplate = MetaTemplate {
    bible_label: "Библия PDF бесплатно для печати · Holy Bible PDF",
    free_print_tail: "Без рекламы · Готово к прямой печати в копицентре или чтению офлайн.",
    tier_word: "Уровень",
    books_word: "книг",
    verses_word: "стихов",
    print_shop_label: "Для копицентра (1-стор. · Без настроек)",
    bilingual_btn_prefix: "Двуязычное чтение",
};

const ZH_META: MetaTemplate = MetaTemplate {
    bible_label: "免费可打印圣经 PDF · Holy Bible PDF",
    free_print_tail: "无广告 · 支持打印店直接打印与离线阅读，完全免费。",
    tier_word: "等级",
    books_word: "卷书",
    verses_word: "节经文",
    print_shop_label: "打印店直接打印（单面·免设置）",
    bilingual_btn_prefix: "双语对照阅读",
};

const KO_META: MetaTemplate = MetaTemplate {
    bible_label: "무료 인쇄용 성경 PDF · Holy Bible PDF",
    free_print_tail: "광고 없음 · 인쇄소 바로 출력 및 오프라인 읽기 무료 지원.",
    tier_word: "단계",
    books_word: "권",
    verses_word: "절",
    print_shop_label: "인쇄소 바로 출력 (단면 · 설정 불필요)",
    bilingual_btn_prefix: "이중언어 병행 읽기",
};

const PT_META: MetaTemplate = MetaTemplate {
    bible_label: "Bíblia Sagrada PDF Grátis para Imprimir",
    free_print_tail: "0 anúncios · Pronta para imprimir na gráfica ou ler offline gratuitamente.",
    tier_word: "Nível",
    books_word: "livros",
    verses_word: "versículos",
    print_shop_label: "Pronto para gráfica (1 face · Sem ajustes)",
    bilingual_btn_prefix: "Leitura Bilíngue",
};

const FR_META: MetaTemplate = MetaTemplate {
    bible_label: "Sainte Bible PDF Gratuite à Imprimer · Holy Bible PDF",
    free_print_tail: "0 publicité · Prête à imprimer sans réglage en imprimerie ou lire hors ligne.",
    tier_word: "Niveau",
    books_word: "livres",
    verses_word: "versets",
    print_shop_label: "Prêt imprimerie (Recto simple · Direct)",
    bilingual_btn_prefix: "Lecture Bilingue",
};

const IT_META: MetaTemplate = MetaTemplate {
    bible_label: "Sacra Bibbia PDF Gratis da Stampare",
    free_print_tail: "0 pubblicità · Pronta per la stampa immediata in copisteria o lettura offline.",
    tier_word: "Livello",
    books_word: "libri",
    verses_word: "versetti",
    print_shop_label: "Pronto copisteria (Solo fronte · Diretto)",
    bilingual_btn_prefix: "Lettura Bilingue",
};

const JA_META: MetaTemplate = MetaTemplate {
    bible_label: "無料印刷用 聖書 PDF · Holy Bible PDF",
    free_print_tail: "広告なし · 印刷所でそのまま印刷・オフライン閲覧が無料。",
    tier_word: "階層",
    books_word: "巻",
    verses_word: "節",
    print_shop_label: "印刷用そのまま出力（片面・設定不要）",
    bilingual_btn_prefix: "二言語対訳で読む",
};

const VIE_META: MetaTemplate = MetaTemplate {
    bible_label: "Kinh Thánh PDF Miễn Phí Để In · Holy Bible PDF",
    free_print_tail: "Không quảng cáo · Tải về in ngay tại tiệm photocopy hoặc đọc offline miễn phí.",
    tier_word: "Mức",
    books_word: "sách",
    verses_word: "câu",
    print_shop_label: "Sẵn sàng in tiệm (1 mặt · Không cần chỉnh)",
    bilingual_btn_prefix: "Đọc Song Ngữ",
};

const MYA_META: MetaTemplate = MetaTemplate {
    bible_label: "အခမဲ့ ပုံနှိပ်နိုင်သော သမ္မာကျမ်းစာ PDF · Holy Bible PDF",
    free_print_tail: "ကြော်ငြာမပါ · မိတ္တူဆိုင်တွင် တိုက်ရိုက်ပုံနှိပ်ရန်နှင့် အော့ဖ်လိုင်းဖတ်ရန် အသင့်ဖြစ်သည်။",
    tier_word: "အဆင့်",
    books_word: "ကျမ်း",
    verses_word: "ပိုဒ်",
    print_shop_label: "ဆိုင်တွင် တိုက်ရိုက်ပုံနှိပ်ရန် (တစ်ဖက်)",
    bilingual_btn_prefix: "ဘာသာစကားနှစ်မျိုး ယှဉ်ဖတ်ရန်",
};

const NPI_META: MetaTemplate = MetaTemplate {
    bible_label: "निःशुल्क प्रिन्ट गर्ने पवित्र बाइबल PDF · Holy Bible PDF",
    free_print_tail: "कुनै विज्ञापन छैन · फोटोकपी पसलमा सिधै प्रिन्ट गर्न र अफलाइन पढ्न तयार।",
    tier_word: "तह",
    books_word: "पुस्तक",
    verses_word: "पद",
    print_shop_label: "प्रिन्ट पसल तयार (एकतर्फ · सिधै प्रिन्ट)",
    bilingual_btn_prefix: "द्विभाषी समानान्तर पाठ",
};

const LAO_META: MetaTemplate = MetaTemplate {
    bible_label: "ພະຄຳພີ PDF ຟຣີສຳລັບພິມ · Holy Bible PDF",
    free_print_tail: "ບໍ່ມີໂຄສະນາ · ພ້ອມພິມທີ່ຮ້ານ ແລະ ອ່ານແບບອອບໄລນ໌ໂດຍບໍ່ເສຍຄ່າ.",
    tier_word: "ລະດັບ",
    books_word: "ພະທຳ",
    verses_word: "ຂໍ້",
    print_shop_label: "ພ້ອມພິມທີ່ຮ້ານ (ໜ້າດຽວ · ບໍ່ຕ້ອງຕັ້ງຄ່າ)",
    bilingual_btn_prefix: "ອ່ານສອງພາສາຄຽງຄູ່ກັນ",
};

const SW_META: MetaTemplate = MetaTemplate {
    bible_label: "Biblia Takatifu PDF ya Bure ya Kuchapisha · Holy Bible PDF",
    free_print_tail: "Bila matangazo · Tayari kuchapisha dukani mara moja au kusoma bila mtandao.",
    tier_word: "Ngazi",
    books_word: "vitabu",
    verses_word: "aya",
    print_shop_label: "Tayari kwa duka la chapa (Upande 1)",
    bilingual_btn_prefix: "Kusoma kwa Lugha Mbili",
};

const HAU_META: MetaTemplate = MetaTemplate {
    bible_label: "Littafi Mai Tsarki PDF Kyauta don Bugawa · Holy Bible PDF",
    free_print_tail: "Ba talla · A shirye don bugawa kai tsaye a shagon bugu ko karatu ba intanet.",
    tier_word: "Mataki",
    books_word: "littattafai",
    verses_word: "ayoyi",
    print_shop_label: "Shirye don Shagon Bugu (Gefen 1)",
    bilingual_btn_prefix: "Karatu da Harsuna Biyu",
};

fn meta_template(ui_locale: &str) -> &'static MetaTemplate {
    let norm = ui_locale.trim().to_ascii_lowercase();
    let base = norm.split(['-', '_']).next().unwrap_or(norm.as_str());
    match base {
        "es" => &ES_META,
        "ar" => &AR_META,
        "fa" => &FA_META,
        "ur" => &UR_META,
        "hi" => &HI_META,
        "bn" => &BN_META,
        "id" => &ID_META,
        "tr" => &TR_META,
        "ru" => &RU_META,
        "zh" => &ZH_META,
        "ko" => &KO_META,
        "pt" => &PT_META,
        "fr" => &FR_META,
        "it" => &IT_META,
        "ja" => &JA_META,
        "vie" | "vi" => &VIE_META,
        "mya" | "my" => &MYA_META,
        "npi" | "ne" => &NPI_META,
        "lao" | "lo" => &LAO_META,
        "sw" | "swh" => &SW_META,
        "hau" | "ha" => &HAU_META,
        _ => &EN_META,
    }
}

/// Elimina etiquetas técnicas internas (como `(Dual-Anchor)`) antes de emitir texto público.
pub fn sanitize_public_translation_name(raw: &str) -> String {
    let mut cleaned = raw.trim().to_string();
    for pat in ["(Dual-Anchor)", "(dual-anchor)", "(DUAL-ANCHOR)"] {
        if cleaned.contains(pat) {
            cleaned = cleaned.replace(pat, "");
        }
    }
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Construye `<title>`, `<meta description>`, OpenGraph y botones de papelería/bilingüe
/// en la lengua activa combinando identidad `CLIR` (`L1 + puente/ISO`) y nombre real de traducción.
pub fn build_localized_seo_meta(
    clir_name: &str,
    translation_name: &str,
    spdx_license: &str,
    _tier: u8,
    books_count: usize,
    verses_count: usize,
    pack_kb: usize,
    ui_locale: &str,
    _ui_strings: &LandingUiStrings,
) -> LocalizedSeoMeta {
    let tmpl = meta_template(ui_locale);
    let clean_trans_buf = sanitize_public_translation_name(translation_name);
    let clean_trans = clean_trans_buf.as_str();
    let title = if clean_trans.is_empty() {
        format!("{} | {} — Ekovoz", clir_name, tmpl.bible_label)
    } else {
        format!("{} | {} — {} — Ekovoz", clir_name, tmpl.bible_label, clean_trans)
    };
    let og_title = if clean_trans.is_empty() {
        format!("{} — {}", clir_name, tmpl.bible_label)
    } else {
        format!("{} — {} ({})", clir_name, clean_trans, tmpl.bible_label)
    };
    let trans_part = if clean_trans.is_empty() {
        String::new()
    } else {
        format!("{} · ", clean_trans)
    };
    let description = format!(
        "{} — {}{} {} · {} {} · PDF ({}, {} KB). {}",
        clir_name,
        trans_part,
        books_count,
        tmpl.books_word,
        verses_count,
        tmpl.verses_word,
        spdx_license,
        pack_kb.max(1),
        tmpl.free_print_tail,
    );
    LocalizedSeoMeta {
        title,
        og_title,
        og_description: description.clone(),
        description,
        print_shop_label: tmpl.print_shop_label,
        bilingual_btn_prefix: tmpl.bilingual_btn_prefix,
    }
}

fn localized_scope_phrase(ui_locale: &str, books_count: usize) -> String {
    let base = ui_locale.trim().to_ascii_lowercase();
    let short = base.split(['-', '_']).next().unwrap_or("en");
    match short {
        "es" => {
            if books_count >= 66 {
                "Biblia completa".to_string()
            } else if books_count == 27 {
                "Nuevo Testamento".to_string()
            } else if books_count == 1 {
                "Escrituras (1 libro)".to_string()
            } else {
                format!("Escrituras ({} libros)", books_count)
            }
        }
        "fr" => {
            if books_count >= 66 {
                "Bible complète".to_string()
            } else if books_count == 27 {
                "Nouveau Testament".to_string()
            } else {
                format!("Écritures ({} livres)", books_count)
            }
        }
        "pt" => {
            if books_count >= 66 {
                "Bíblia completa".to_string()
            } else if books_count == 27 {
                "Novo Testamento".to_string()
            } else {
                format!("Escrituras ({} livros)", books_count)
            }
        }
        "id" => {
            if books_count >= 66 {
                "Alkitab lengkap".to_string()
            } else if books_count == 27 {
                "Perjanjian Baru".to_string()
            } else {
                format!("Kitab Suci ({} buku)", books_count)
            }
        }
        "ar" => {
            if books_count >= 66 {
                "الكتاب المقدس كاملًا".to_string()
            } else if books_count == 27 {
                "العهد الجديد".to_string()
            } else {
                format!("أسفار كتابية ({})", books_count)
            }
        }
        "fa" => {
            if books_count >= 66 {
                "کتاب مقدس کامل".to_string()
            } else if books_count == 27 {
                "عهد جدید".to_string()
            } else {
                format!("بخش‌هایی از کتاب مقدس ({})", books_count)
            }
        }
        "ur" => {
            if books_count >= 66 {
                "مکمل بائبل".to_string()
            } else if books_count == 27 {
                "نیا عہد نامہ".to_string()
            } else {
                format!("مقدس صحیفے ({})", books_count)
            }
        }
        _ => {
            if books_count >= 66 {
                "Complete Bible".to_string()
            } else if books_count == 27 {
                "New Testament".to_string()
            } else {
                format!("Scriptures ({} books)", books_count)
            }
        }
    }
}

fn localized_natural_summary(
    display_lang: &str,
    alias: Option<&str>,
    country: &str,
    scope: &str,
    clean_trans: &str,
    books_count: usize,
    verses_count: usize,
    spdx_license: &str,
    ui_locale: &str,
) -> String {
    let short = ui_locale.trim().to_ascii_lowercase();
    let short = short.split(['-', '_']).next().unwrap_or("en");
    let alias_note = alias
        .filter(|a| !a.is_empty() && !display_lang.to_lowercase().contains(&a.to_lowercase()))
        .map(|a| format!(" / {}", a))
        .unwrap_or_default();
    let country_note = if country.trim().is_empty() {
        String::new()
    } else {
        format!(" ({})", country.trim())
    };
    let trans_note = if clean_trans.is_empty() || clean_trans.eq_ignore_ascii_case(display_lang) {
        String::new()
    } else {
        format!(" ({})", clean_trans)
    };
    match short {
        "es" => {
            let es_books_lbl = if books_count == 1 {
                "1 libro".to_string()
            } else {
                format!("{} libros", books_count)
            };
            format!(
                "Descarga o imprime gratis {}{} en {}{}{}, {} y {} versículos ({}), sin anuncios ni registro.",
                scope, trans_note, display_lang, alias_note, country_note, es_books_lbl, verses_count, spdx_license
            )
        }
        "fr" => format!(
            "Téléchargez ou imprimez gratuitement {} en {}{}{} : {} livres, {} versets ({}), sans publicité.",
            scope, display_lang, alias_note, country_note, books_count, verses_count, spdx_license
        ),
        "pt" => format!(
            "Baixe ou imprima grátis {}{} em {}{}{}, {} livros e {} versículos ({}), sem anúncios.",
            scope, trans_note, display_lang, alias_note, country_note, books_count, verses_count, spdx_license
        ),
        "ar" => format!(
            "اقرأ أو اطبع {}{} باللغة {}{}{} مجانًا دون اتصال: {} سفرًا و{} آية ({})، بلا إعلانات.",
            scope, trans_note, display_lang, alias_note, country_note, books_count, verses_count, spdx_license
        ),
        "fa" => format!(
            "{}{} به زبان {}{}{} را رایگان و آفلاین بخوانید یا چاپ کنید: {} کتاب، {} آیه ({})، بدون تبلیغات.",
            scope, trans_note, display_lang, alias_note, country_note, books_count, verses_count, spdx_license
        ),
        "ur" => format!(
            "{}{} زبان {}{}{} میں مفت اور آف لائن پڑھیں یا پرنٹ کریں: {} کتابیں، {} آیات ({})، بغیر اشتہارات۔",
            scope, trans_note, display_lang, alias_note, country_note, books_count, verses_count, spdx_license
        ),
        _ => {
            let en_books_lbl = if books_count == 1 {
                "1 book".to_string()
            } else {
                format!("{} books", books_count)
            };
            format!(
                "Read or print the {}{} in {}{}{} free offline: {}, {} verses ({}), no ads.",
                scope, trans_note, display_lang, alias_note, country_note, en_books_lbl, verses_count, spdx_license
            )
        }
    }
}

/// Formatea la lista deduplicada de anclas lingüísticas `(Autónimo · Exónimo vehicular · Exónimo EN (código))`.
pub fn format_clir_anchor_label(
    display_autonym: &str,
    clean_english_name: &str,
    lang_slug: &str,
    profile: &crate::seo_clir_graph::ClirLangProfile,
) -> String {
    let mut parts: Vec<&str> = Vec::with_capacity(3);
    for cand in [
        display_autonym.trim(),
        profile.vehicular_exonym.trim(),
        clean_english_name.trim(),
    ] {
        if !cand.is_empty() && !parts.iter().any(|p| p.eq_ignore_ascii_case(cand)) {
            parts.push(cand);
        }
    }
    let code_label = if profile.class == crate::seo_clir_graph::PortalLangClass::CongruentIso1B
        && !profile.native_bcp47.eq_ignore_ascii_case(lang_slug)
    {
        format!("{}/{}", profile.native_bcp47, lang_slug)
    } else {
        lang_slug.to_string()
    };
    if parts.is_empty() {
        format!("({})", code_label)
    } else {
        format!("{} ({})", parts.join(" · "), code_label)
    }
}

/// Construye metadatos CLIR de triple ancla (`Autónimo · Exónimo · Alias + País`)
/// con descripción factual libre de jerga técnica y podando boilerplate repetido (`D06`, `D08`, `ARB-EKOVOZ-160`).
pub fn build_localized_seo_meta_with_clir(
    autonym: &str,
    clean_english_name: &str,
    lang_slug: &str,
    profile: &crate::seo_clir_graph::ClirLangProfile,
    translation_name: &str,
    spdx_license: &str,
    books_count: usize,
    verses_count: usize,
    _pack_kb: usize,
    ui_locale: &str,
    _ui_strings: &LandingUiStrings,
) -> LocalizedSeoMeta {
    let tmpl = meta_template(ui_locale);
    let clean_trans_buf = sanitize_public_translation_name(translation_name);
    let clean_trans = clean_trans_buf.as_str();
    let short_ui = ui_locale.trim().to_ascii_lowercase();
    let is_es = short_ui.starts_with("es");
    let country = if is_es {
        profile.primary_country_es.as_str()
    } else {
        profile.primary_country_en.as_str()
    };

    let anchor_pair = format_clir_anchor_label(autonym, clean_english_name, lang_slug, profile);
    let short_bible = if is_es {
        "Biblia PDF Gratis"
    } else if short_ui.starts_with("fr") {
        "Bible PDF Gratuite"
    } else {
        "Free Bible PDF"
    };
    let scope = localized_scope_phrase(ui_locale, books_count);
    let first_alias = profile.colloquial_aliases.first().map(String::as_str);
    let description = localized_natural_summary(
        autonym,
        first_alias,
        country,
        &scope,
        clean_trans,
        books_count,
        verses_count,
        spdx_license,
        ui_locale,
    );
    let title = if lang_slug == "es" && is_es {
        format!(
            "Biblia en Español PDF Gratis para Imprimir ({} Libros) — Ekovoz",
            books_count
        )
    } else if lang_slug == "en" && short_ui.starts_with("en") {
        format!(
            "Free Printable Bible PDF in English ({} Books) — Ekovoz",
            books_count
        )
    } else if country.trim().is_empty() {
        format!("{} — {} · Ekovoz", anchor_pair, short_bible)
    } else {
        format!("{} — {} · {} · Ekovoz", anchor_pair, short_bible, country)
    };
    let og_title = if clean_trans.is_empty() {
        if country.trim().is_empty() {
            format!("{} — {}", anchor_pair, tmpl.bible_label)
        } else {
            format!("{} — {} ({})", anchor_pair, tmpl.bible_label, country)
        }
    } else {
        format!("{} — {} ({})", anchor_pair, clean_trans, tmpl.bible_label)
    };

    LocalizedSeoMeta {
        title,
        og_title,
        og_description: description.clone(),
        description,
        print_shop_label: tmpl.print_shop_label,
        bilingual_btn_prefix: tmpl.bilingual_btn_prefix,
    }
}

/// Normaliza el exónimo en inglés evitando filtración de nombres en español (`Árabe`, etc.) en portales no-`es`.
pub fn canonical_english_language_name(lang: &str, iso3: &str, raw_name: &str) -> String {
    let l = lang.trim().to_ascii_lowercase();
    let i = iso3.trim().to_ascii_lowercase();
    let mapped = match (l.as_str(), i.as_str()) {
        ("ar", _) | (_, "arb") => Some("Arabic"),
        ("es", _) | (_, "spa") => Some("Spanish"),
        ("en", _) | (_, "eng") => Some("English"),
        ("fr", _) | (_, "fra") => Some("French"),
        ("pt", _) | (_, "por") => Some("Portuguese"),
        ("it", _) | (_, "ita") => Some("Italian"),
        ("de", _) | (_, "deu") => Some("German"),
        ("ru", _) | (_, "rus") => Some("Russian"),
        ("uk", _) | ("ukr", _) | (_, "ukr") => Some("Ukrainian"),
        ("fa", _) | (_, "pes" | "prs") => Some("Persian"),
        ("ur", _) | (_, "urd") => Some("Urdu"),
        ("hi", _) | (_, "hin") => Some("Hindi"),
        ("bn", _) | (_, "ben") => Some("Bengali"),
        ("id", _) | (_, "ind") => Some("Indonesian"),
        ("tr", _) | (_, "tur") => Some("Turkish"),
        ("zh-hans", _) => Some("Simplified Chinese"),
        ("zh-hant", _) => Some("Traditional Chinese"),
        ("ja", _) | (_, "jpn") => Some("Japanese"),
        ("ko", _) | (_, "kor") => Some("Korean"),
        ("he", _) | ("heb", _) | (_, "hbo" | "heb") => Some("Hebrew"),
        ("grc", _) | (_, "grc") => Some("Ancient Greek"),
        ("sw", _) | ("swh", _) | (_, "swh") => Some("Swahili"),
        ("hau", _) | ("ha", _) | (_, "hau") => Some("Hausa"),
        ("vie", _) | ("vi", _) | (_, "vie") => Some("Vietnamese"),
        ("mya", _) | ("my", _) | (_, "mya") => Some("Burmese"),
        ("npi", _) | ("ne", _) | (_, "npi") => Some("Nepali"),
        ("lao", _) | ("lo", _) | (_, "lao") => Some("Lao"),
        ("stp", _) | (_, "stp") => Some("Southeastern Tepehuan"),
        ("nya", _) | (_, "nya") => Some("Chichewa"),
        ("lug", _) | (_, "lug") => Some("Luganda"),
        ("lin", _) | (_, "lin") => Some("Lingala"),
        ("kin", _) | (_, "kin") => Some("Kinyarwanda"),
        ("run", _) | (_, "run") => Some("Kirundi"),
        ("som", _) | (_, "som") => Some("Somali"),
        ("amh", _) | (_, "amh") => Some("Amharic"),
        ("gaz", _) | (_, "gaz" | "gax") => Some("Oromo"),
        ("tir", _) | (_, "tir") => Some("Tigrinya"),
        ("uzn", _) | (_, "uzn") => Some("Uzbek"),
        ("kaz", _) | (_, "kaz") => Some("Kazakh"),
        ("kir", _) | (_, "kir") => Some("Kyrgyz"),
        ("tgk", _) | (_, "tgk") => Some("Tajik"),
        ("tuk", _) | (_, "tuk") => Some("Turkmen"),
        ("azj", _) | ("azb", _) | (_, "azj" | "azb") => Some("Azerbaijani"),
        ("khm", _) | (_, "khm") => Some("Khmer"),
        ("tha", _) | (_, "tha") => Some("Thai"),
        ("tgl", _) | (_, "tgl") => Some("Tagalog"),
        ("ceb", _) | (_, "ceb") => Some("Cebuano"),
        ("hil", _) | (_, "hil") => Some("Hiligaynon"),
        ("ilo", _) | (_, "ilo") => Some("Ilocano"),
        ("yor", _) | (_, "yor") => Some("Yoruba"),
        ("ibo", _) | (_, "ibo") => Some("Igbo"),
        ("mal", _) | (_, "mal") => Some("Malayalam"),
        ("tam", _) | (_, "tam") => Some("Tamil"),
        ("tel", _) | (_, "tel") => Some("Telugu"),
        ("kan", _) | (_, "kan") => Some("Kannada"),
        ("mar", _) | (_, "mar") => Some("Marathi"),
        ("guj", _) | (_, "guj") => Some("Gujarati"),
        ("pan", _) | (_, "pan") => Some("Punjabi"),
        ("ory", _) | (_, "ory") => Some("Odia"),
        ("asm", _) | (_, "asm") => Some("Assamese"),
        ("uig", _) | (_, "uig") => Some("Uyghur"),
        ("ckb", _) | (_, "ckb") => Some("Central Kurdish"),
        ("ron", _) | (_, "ron") => Some("Romanian"),
        ("pol", _) | (_, "pol") => Some("Polish"),
        ("hrv", _) | (_, "hrv") => Some("Croatian"),
        ("lit", _) | (_, "lit") => Some("Lithuanian"),
        ("tdx", _) | (_, "tdx") => Some("Tandroy Malagasy"),
        ("mey", _) | (_, "mey") => Some("Hassaniyya Arabic"),
        ("nld", _) | ("nl", _) | (_, "nld") => Some("Dutch"),
        ("hat", _) | (_, "hat") => Some("Haitian Creole"),
        ("ydd", _) | (_, "ydd") => Some("Eastern Yiddish"),
        ("quc", _) | (_, "quc") => Some("K'iche'"),
        ("ztp", _) | (_, "ztp") => Some("Loxicha Zapotec"),
        _ => None,
    };
    if let Some(en) = mapped {
        return en.to_string();
    }
    let trimmed = raw_name.trim();
    let looks_spanish = trimmed.chars().any(|c| "áéíóúÁÉÍÓÚñÑ".contains(c))
        || [
            "Árabe", "Español", "Francés", "Inglés", "Portugués", "Alemán", "Chino",
            "Japonés", "Coreano", "Hebreo", "Griego", "Turco", "Ruso", "Indonesio",
            "Persa", "Bengalí", "Tepehuán", "Vietnamita", "Birmano", "Tailandés",
        ]
        .iter()
        .any(|w| trimmed.contains(w));
    if looks_spanish {
        String::new()
    } else {
        trimmed.to_string()
    }
}

/// Resuelve puente vehicular diglósico (`L1 + L2`) para territorios `vehicular_only` y `t1_co_national` (`41/41`).
pub fn resolve_diglossic_bridge_pair(lang: &str, iso3: &str, ui_hint: &str) -> Option<&'static str> {
    let l = lang.trim().to_ascii_lowercase();
    let i = iso3.trim().to_ascii_lowercase();
    if matches!(
        l.as_str(),
        "es" | "pt" | "it" | "de" | "uk" | "ja" | "ko" | "tr" | "bn" | "hi" | "he" | "grc"
    ) {
        return None;
    }
    match (l.as_str(), i.as_str()) {
        ("stp", _) | (_, "stp") | ("quc", _) | ("ztp", _) => Some("es"),
        ("en", _) | (_, "eng") => Some("fr"),
        ("fr", _) | (_, "fra") | ("ar", _) | (_, "arb") | ("fa", _) | (_, "pes" | "prs")
        | ("ur", _) | (_, "urd") | ("ru", _) | (_, "rus") | ("id", _) | (_, "ind")
        | ("zh-hans", _) | ("zh-hant", _) | (_, "cmn") | ("sw", _) | ("swh", _) | (_, "swh")
        | ("hau", _) | ("ha", _) | (_, "hau") | ("vie", _) | ("vi", _) | (_, "vie")
        | ("mya", _) | ("my", _) | (_, "mya") | ("npi", _) | ("ne", _) | (_, "npi")
        | ("lao", _) | ("lo", _) | (_, "lao") | ("nya", _) | (_, "nya") | ("lug", _)
        | (_, "lug") | ("nyn", _) | ("ach", _) | ("tgl", _) | ("ceb", _) | ("hil", _)
        | ("ilo", _) | ("ibo", _) | ("ibb", _) | ("yor", _) | ("gaz", _) | ("gax", _)
        | ("tam", _) | ("tel", _) | ("mal", _) | ("kan", _) | ("mar", _) | ("guj", _)
        | ("ory", _) | ("pan", _) | ("asm", _) => Some("en"),
        ("lin", _) | ("kin", _) | ("run", _) | ("ewe", _) | ("tdx", _) => Some("fr"),
        ("ckb", _) | ("mey", _) | ("pga", _) => Some("ar"),
        ("bhd", _) | ("mai", _) | ("hlb", _) | ("thr", _) => Some("hi"),
        _ => match ui_hint {
            "es" => Some("es"),
            "fr" => Some("fr"),
            "ar" => Some("ar"),
            "ru" => Some("ru"),
            "hi" => Some("hi"),
            "pt" => Some("pt"),
            _ => Some("en"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seo_landings_i18n::landing_strings;

    #[test]
    fn all_22_locales_emit_clir_seo_without_english_boilerplate() {
        let non_en = [
            "es", "ar", "fa", "ur", "hi", "bn", "id", "tr", "ru", "zh-Hans", "ko", "pt", "fr",
            "it", "ja", "vie", "mya", "npi", "lao", "sw", "hau",
        ];
        for loc in non_en {
            let ui_s = landing_strings(loc);
            let meta = build_localized_seo_meta(
                "Sample (smp)",
                "Open Bible",
                "CC-BY-SA-4.0",
                1,
                66,
                31102,
                950,
                loc,
                ui_s,
            );
            assert!(
                !meta.description.contains("Read and print PDF stages offline at zero cost"),
                "{loc} leaked English boilerplate in description"
            );
            assert!(!meta.description.contains(".ekpack"), "{loc} leaked .ekpack jargon");
            assert!(!meta.title.contains(".ekpack"), "{loc} leaked .ekpack in title");
            assert!(!meta.description.contains("Tier 1") && !meta.description.contains("Nivel 1"), "{loc} leaked Tier jargon");
            assert!(!meta.description.contains("Dual-Anchor") && !meta.title.contains("Dual-Anchor"), "{loc} leaked Dual-Anchor jargon");
            assert!(meta.og_title.contains("Open Bible"), "{loc} missing translation trust anchor");
            assert!(!meta.print_shop_label.is_empty());
            assert!(!meta.bilingual_btn_prefix.is_empty());
        }
        assert_eq!(canonical_english_language_name("ar", "arb", "Árabe"), "Arabic");
        assert_eq!(canonical_english_language_name("mya", "mya", "Birmano"), "Burmese");
        assert_eq!(resolve_diglossic_bridge_pair("stp", "stp", "es"), Some("es"));
        assert_eq!(resolve_diglossic_bridge_pair("nya", "nya", "en"), Some("en"));
        assert_eq!(resolve_diglossic_bridge_pair("lin", "lin", "fr"), Some("fr"));
        assert_eq!(resolve_diglossic_bridge_pair("fr", "fra", "fr"), Some("en"));
        assert_eq!(resolve_diglossic_bridge_pair("ar", "arb", "ar"), Some("en"));
        assert_eq!(resolve_diglossic_bridge_pair("en", "eng", "en"), Some("fr"));
        assert_eq!(resolve_diglossic_bridge_pair("es", "spa", "es"), None);

        let hat_profile = crate::seo_clir_graph::ClirLangProfile {
            class: crate::seo_clir_graph::PortalLangClass::CongruentIso1B,
            display_autonym: "Kreyòl ayisyen".to_string(),
            root_html_lang: "ht".to_string(),
            root_dir: "ltr",
            native_bcp47: "ht".to_string(),
            native_dir: "ltr",
            vehicular_bcp47: "fr".to_string(),
            vehicular_slug: "fr".to_string(),
            primary_country_iso2: "HT".to_string(),
            primary_country_es: "Haití".to_string(),
            primary_country_en: "Haiti".to_string(),
            family: "Indo-European".to_string(),
            vehicular_exonym: "Créole haïtien".to_string(),
            colloquial_aliases: vec!["Bib la".to_string(), "Kreyol ayisyen".to_string(), "Haitian Creole".to_string()],
            is_class_b_hreflang_eligible: true,
        };
        let m_hat = build_localized_seo_meta_with_clir(
            "Kreyòl ayisyen",
            "Haitian Creole",
            "hat",
            &hat_profile,
            "Open Creole Bible",
            "CC0-1.0",
            66,
            31102,
            820,
            "fr",
            landing_strings("fr"),
        );
        assert!(
            m_hat.title.contains("Kreyòl ayisyen · Créole haïtien · Haitian Creole (ht/hat)")
                && m_hat.title.contains("Haiti")
        );
        assert!(!m_hat.description.contains("Tier") && !m_hat.description.contains(".ekpack"));
        assert!(m_hat.description.contains("Haiti") && m_hat.description.contains("66"));

        assert_eq!(sanitize_public_translation_name("Español Siglo XXI (Dual-Anchor)"), "Español Siglo XXI");
        let es_profile = crate::seo_clir_graph::ClirLangProfile {
            class: crate::seo_clir_graph::PortalLangClass::CoreA,
            display_autonym: "Español Siglo XXI".to_string(),
            root_html_lang: "es".to_string(),
            root_dir: "ltr",
            native_bcp47: "es".to_string(),
            native_dir: "ltr",
            vehicular_bcp47: "es".to_string(),
            vehicular_slug: "es".to_string(),
            primary_country_iso2: String::new(),
            primary_country_es: String::new(),
            primary_country_en: String::new(),
            family: "Indo-European".to_string(),
            vehicular_exonym: "Spanish".to_string(),
            colloquial_aliases: vec![],
            is_class_b_hreflang_eligible: false,
        };
        let m_es = build_localized_seo_meta_with_clir(
            "Español Siglo XXI",
            "Spanish",
            "es",
            &es_profile,
            "Español Siglo XXI (Dual-Anchor)",
            "CC-BY-SA-4.0",
            66,
            31102,
            950,
            "es",
            landing_strings("es"),
        );
        assert!(!m_es.title.contains("·  ·"));
        assert!(!m_es.description.contains("Dual-Anchor"));
        assert!(!m_es.description.contains("(Español Siglo XXI) en Español Siglo XXI"));
    }
}
