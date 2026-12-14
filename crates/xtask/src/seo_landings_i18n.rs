//! Localización pura de las cápsulas estáticas `/pdf/<slug>/` y resolución de `?ui=`
//! para los `22` idiomas UI cubriendo los `77` territorios prioritarios (`OLA-UI77`, `Parnas/LombokLocale`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LandingUiStrings {
    pub bible_noun_plural: &'static str,
    pub open_reader_prefix: &'static str,
    pub stage1_chapter: &'static str,
    pub stage2_booklet: &'static str,
    pub stage3_full: &'static str,
    pub offline_pack: &'static str,
    pub scripture_sample: &'static str,
    pub books_included: &'static str,
    pub regional_editions: &'static str,
    pub index_label: &'static str,
    pub more_word: &'static str,
    pub mirror_archive_label: &'static str,
    pub print_freedom_note: &'static str,
    pub more_pdf_formats: &'static str,
}

const EN_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Bibles",
    open_reader_prefix: "Open",
    stage1_chapter: "1. Chapter PDF",
    stage2_booklet: "2. Folded Booklet",
    stage3_full: "3. Full Bible PDF",
    offline_pack: "Offline Pack",
    scripture_sample: "Scripture Sample",
    books_included: "Books Included",
    regional_editions: "Region · Neighboring Editions",
    index_label: "All Editions",
    more_word: "more",
    mirror_archive_label: "Mirror · Archive.org",
    print_freedom_note: "Free to print 1-sided, photocopy, and share offline without registration",
    more_pdf_formats: "More PDF formats, Gospels & offline bundle",
};

const ES_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Biblias",
    open_reader_prefix: "Leer",
    stage1_chapter: "1. PDF Capítulo",
    stage2_booklet: "2. Cuadernillo Dúplex",
    stage3_full: "3. Biblia Completa PDF",
    offline_pack: "Pack Offline",
    scripture_sample: "Texto verificado",
    books_included: "Libros incluidos",
    regional_editions: "Región · Ediciones vecinas",
    index_label: "Índice",
    more_word: "más",
    mirror_archive_label: "Espejo · Archive.org",
    print_freedom_note: "Libre para imprimir 1 cara, fotocopiar y compartir sin conexión ni registro",
    more_pdf_formats: "Más formatos PDF, Evangelios y copia sin conexión",
};

const AR_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "ترجمات",
    open_reader_prefix: "اقرأ",
    stage1_chapter: "1. فصل PDF",
    stage2_booklet: "2. كتيّب للطباعة",
    stage3_full: "3. الكتاب المقدس PDF",
    offline_pack: "حزمة القراءة دون اتصال",
    scripture_sample: "نص موثّق من الكتاب المقدس",
    books_included: "الأسفار المتضمنة",
    regional_editions: "المنطقة · إصدارات مجاورة",
    index_label: "الفهرس",
    more_word: "المزيد",
    mirror_archive_label: "نسخة Archive.org",
    print_freedom_note: "متاح مجانًا للطباعة على وجه واحد والتصوير والمشاركة دون إنترنت",
    more_pdf_formats: "المزيد من صيغ PDF والأناجيل وحزمة القراءة دون اتصال",
};

const FA_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "ترجمه‌ها",
    open_reader_prefix: "خواندن",
    stage1_chapter: "۱. فصل PDF",
    stage2_booklet: "۲. کتابچه تاشو",
    stage3_full: "۳. کتاب مقدس کامل PDF",
    offline_pack: "بسته آفلاین",
    scripture_sample: "نمونه متن کتاب مقدس",
    books_included: "کتاب‌های موجود",
    regional_editions: "منطقه · زبان‌های هم‌جوار",
    index_label: "فہرست",
    more_word: "بیشتر",
    mirror_archive_label: "آینه Archive.org",
    print_freedom_note: "آزاد برای چاپ یک‌رو، کپی و اشتراک‌گذاری آفلاین بدون ثبت‌نام",
    more_pdf_formats: "قالب‌های بیشتر PDF، انجیل‌ها و بسته آفلاین",
};

const UR_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "بائبلز",
    open_reader_prefix: "پڑھیں",
    stage1_chapter: "1. باب PDF",
    stage2_booklet: "2. تہ کرنے والا کتابچہ",
    stage3_full: "3. مکمل بائبل PDF",
    offline_pack: "آف لائن پیک",
    scripture_sample: "تصدیق شدہ کلامِ مقدس",
    books_included: "شامل کتابیں",
    regional_editions: "علاقہ · قریبی زبانیں",
    index_label: "فہرست",
    more_word: "مزید",
    mirror_archive_label: "متبادل Archive.org",
    print_freedom_note: "بغیر اجازت یک طرفہ پرنٹ، فوٹو کاپی اور آف لائن شیئرنگ کے لیے مفت",
    more_pdf_formats: "مزید PDF فارمیٹس، اناجیل اور آف لائن پیک",
};

const HI_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "बाइबलें",
    open_reader_prefix: "पढ़ें",
    stage1_chapter: "1. अध्याय PDF",
    stage2_booklet: "2. मुड़ी हुई पुस्तिका",
    stage3_full: "3. संपूर्ण बाइबल PDF",
    offline_pack: "ऑफ़लाइन पैक",
    scripture_sample: "सत्यापित पवित्र वचन",
    books_included: "शामिल पुस्तकें",
    regional_editions: "क्षेत्र · पड़ोसी भाषाएँ",
    index_label: "सभी संस्करण",
    more_word: "और",
    mirror_archive_label: "मिरर · Archive.org",
    print_freedom_note: "1-साइड प्रिंट, फोटोकॉपी और ऑफ़लाइन साझा करने के लिए निःशुल्क",
    more_pdf_formats: "अधिक PDF प्रारूप, सुसमाचार और ऑफ़लाइन पैक",
};

const BN_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "বাইবেল",
    open_reader_prefix: "পড়ুন",
    stage1_chapter: "১. অধ্যায় PDF",
    stage2_booklet: "২. ভাঁজ করা পুস্তিকা",
    stage3_full: "৩. সম্পূর্ণ বাইবেল PDF",
    offline_pack: "অফলাইন প্যাক",
    scripture_sample: "যাচাইকৃত পবিত্র পাঠ",
    books_included: "অন্তর্ভুক্ত পুস্তক",
    regional_editions: "অঞ্চল · প্রতিবেশী ভাষা",
    index_label: "সকল সংস্করণ",
    more_word: "আরও",
    mirror_archive_label: "মিরর · Archive.org",
    print_freedom_note: "এক-পৃষ্ঠা প্রিন্ট, ফটোকপি এবং অফলাইন শেয়ারের জন্য বিনামূল্যে উন্মুক্ত",
    more_pdf_formats: "আরও PDF ফরম্যাট, সুসমাচার ও অফলাইন প্যাক",
};

const ID_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Alkitab",
    open_reader_prefix: "Baca",
    stage1_chapter: "1. PDF Pasal",
    stage2_booklet: "2. Buklet Lipat",
    stage3_full: "3. Alkitab Lengkap PDF",
    offline_pack: "Paket Offline",
    scripture_sample: "Cuplikan Teks Terverifikasi",
    books_included: "Kitab Tersedia",
    regional_editions: "Wilayah · Edisi Sekitar",
    index_label: "Semua Edisi",
    more_word: "lainnya",
    mirror_archive_label: "Cermin · Archive.org",
    print_freedom_note: "Bebas cetak 1 sisi, fotokopi, dan bagikan offline tanpa daftar",
    more_pdf_formats: "Format PDF lainnya, Injil & paket offline",
};

const TR_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Kutsal Kitap",
    open_reader_prefix: "Oku",
    stage1_chapter: "1. Bölüm PDF",
    stage2_booklet: "2. Katlanır Kitapçık",
    stage3_full: "3. Tam Kutsal Kitap PDF",
    offline_pack: "Çevrimdışı Paket",
    scripture_sample: "Doğrulanmış Metin Örneği",
    books_included: "Dahil Kitaplar",
    regional_editions: "Bölge · Komşu Sürümler",
    index_label: "Tüm Diller",
    more_word: "diğer",
    mirror_archive_label: "Yedek · Archive.org",
    print_freedom_note: "Tek yüz baskı, fotokopi ve çevrimdışı paylaşım için tamamen açık",
    more_pdf_formats: "Diğer PDF biçimleri, İnciller ve çevrimdışı paket",
};

const RU_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Библий",
    open_reader_prefix: "Читать",
    stage1_chapter: "1. Глава PDF",
    stage2_booklet: "2. Буклет для сгиба",
    stage3_full: "3. Полная Библия PDF",
    offline_pack: "Офлайн-пакет",
    scripture_sample: "Проверенный текст Писания",
    books_included: "Книги в издании",
    regional_editions: "Регион · Соседние языки",
    index_label: "Все издания",
    more_word: "ещё",
    mirror_archive_label: "Зеркало · Archive.org",
    print_freedom_note: "Свободно для 1-сторонней печати, ксерокопии и передачи офлайн",
    more_pdf_formats: "Другие форматы PDF, Евангелия и офлайн-пакет",
};

const ZH_HANS_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "圣经",
    open_reader_prefix: "阅读",
    stage1_chapter: "1. 本章 PDF",
    stage2_booklet: "2. 对折小册子 PDF",
    stage3_full: "3. 整本圣经 PDF",
    offline_pack: "离线安装包",
    scripture_sample: "已验证经文示例",
    books_included: "包含书卷",
    regional_editions: "地区 · 相邻语言版本",
    index_label: "全部版本",
    more_word: "更多",
    mirror_archive_label: "镜像 · Archive.org",
    print_freedom_note: "免费单面打印、复印与离线分享，无需注册",
    more_pdf_formats: "更多 PDF 格式、四福音与离线包",
};

const KO_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "성경",
    open_reader_prefix: "읽기",
    stage1_chapter: "1. 장별 PDF",
    stage2_booklet: "2. 접이식 소책자 PDF",
    stage3_full: "3. 성경 전체 PDF",
    offline_pack: "오프라인 팩",
    scripture_sample: "검증된 성경 본문",
    books_included: "포함된 성경",
    regional_editions: "지역 · 인접 언어",
    index_label: "전체 목록",
    more_word: "더",
    mirror_archive_label: "미러 · Archive.org",
    print_freedom_note: "단면 인쇄, 복사 및 오프라인 공유 무료 허용",
    more_pdf_formats: "추가 PDF 형식, 복음서 및 오프라인 팩",
};

const PT_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Bíblias",
    open_reader_prefix: "Ler",
    stage1_chapter: "1. PDF do Capítulo",
    stage2_booklet: "2. Livreto Dobrável",
    stage3_full: "3. Bíblia Completa PDF",
    offline_pack: "Pacote Offline",
    scripture_sample: "Texto Verificado",
    books_included: "Livros incluídos",
    regional_editions: "Região · Edições vizinhas",
    index_label: "Índice",
    more_word: "mais",
    mirror_archive_label: "Espelho · Archive.org",
    print_freedom_note: "Livre para imprimir 1 lado, fotocopiar e compartilhar offline",
    more_pdf_formats: "Mais formatos PDF, Evangelhos e pacote offline",
};

const FR_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Bibles",
    open_reader_prefix: "Lire",
    stage1_chapter: "1. PDF du Chapitre",
    stage2_booklet: "2. Livret Plié PDF",
    stage3_full: "3. Bible Complète PDF",
    offline_pack: "Pack Hors-ligne",
    scripture_sample: "Extrait vérifié des Écritures",
    books_included: "Livres inclus",
    regional_editions: "Région · Éditions voisines",
    index_label: "Toutes les éditions",
    more_word: "autres",
    mirror_archive_label: "Miroir · Archive.org",
    print_freedom_note: "Libre d’impression recto simple, photocopie et partage hors-ligne",
    more_pdf_formats: "Autres formats PDF, Évangiles et pack hors-ligne",
};

const IT_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Bibbie",
    open_reader_prefix: "Leggi",
    stage1_chapter: "1. PDF Capitolo",
    stage2_booklet: "2. Libretto Piegato",
    stage3_full: "3. Bibbia Completa PDF",
    offline_pack: "Pacchetto Offline",
    scripture_sample: "Testo Verificato",
    books_included: "Libri inclusi",
    regional_editions: "Regione · Edizioni vicine",
    index_label: "Tutte le edizioni",
    more_word: "altri",
    mirror_archive_label: "Mirror · Archive.org",
    print_freedom_note: "Libero per stampa solo fronte, fotocopie e condivisione offline",
    more_pdf_formats: "Altri formati PDF, Vangeli e pacchetto offline",
};

const JA_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "聖書",
    open_reader_prefix: "読む",
    stage1_chapter: "1. 章別 PDF",
    stage2_booklet: "2. 折りたたみ小冊子",
    stage3_full: "3. 聖書全巻 PDF",
    offline_pack: "オフラインパック",
    scripture_sample: "検証済み聖書本文",
    books_included: "収録書巻",
    regional_editions: "地域 · 近隣言語",
    index_label: "全一覧",
    more_word: "他",
    mirror_archive_label: "ミラー · Archive.org",
    print_freedom_note: "片面印刷・コピー・オフライン共有が登録不要で自由",
    more_pdf_formats: "その他のPDF形式・福音書・オフライン版",
};

const VIE_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Kinh Thánh",
    open_reader_prefix: "Đọc",
    stage1_chapter: "1. PDF Chương này",
    stage2_booklet: "2. Tập sách gấp đôi",
    stage3_full: "3. Trọn bộ Kinh Thánh PDF",
    offline_pack: "Gói Ngoại tuyến",
    scripture_sample: "Đoạn Kinh Thánh mẫu",
    books_included: "Số sách bao gồm",
    regional_editions: "Khu vực · Ngôn ngữ lân cận",
    index_label: "Tất cả bản dịch",
    more_word: "thêm",
    mirror_archive_label: "Bản sao · Archive.org",
    print_freedom_note: "Miễn phí in 1 mặt, photo và chia sẻ ngoại tuyến không cần đăng ký",
    more_pdf_formats: "Thêm định dạng PDF, Phúc Âm & gói ngoại tuyến",
};

const MYA_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "ကျမ်းစာများ",
    open_reader_prefix: "ဖတ်ရန်",
    stage1_chapter: "၁။ အခန်း PDF",
    stage2_booklet: "၂။ ခေါက်ချိုးစာအုပ်ငယ်",
    stage3_full: "၃။ ကျမ်းစာအပြည့် PDF",
    offline_pack: "အော့ဖ်လိုင်း ဖိုင်",
    scripture_sample: "စစ်ဆေးပြီး ကျမ်းပိုဒ်နမူနာ",
    books_included: "ပါဝင်သော ကျမ်းစောင်",
    regional_editions: "ဒေသ · အနီးအနား ဘာသာများ",
    index_label: "ဘာသာအားလုံး",
    more_word: "ထပ်မံ",
    mirror_archive_label: "Archive.org ဖိုင်",
    print_freedom_note: "တစ်ဖက်တည်း ပုံနှိပ်မိတ္တူကူးပြီး အော့ဖ်လိုင်း မျှဝေနိုင်သည်",
    more_pdf_formats: "အခြား PDF ဖော်မတ်များနှင့် အော့ဖ်လိုင်း ဖိုင်",
};

const NPI_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "बाइबलहरू",
    open_reader_prefix: "पढ्नुहोस्",
    stage1_chapter: "१. अध्याय PDF",
    stage2_booklet: "२. दोबारेर सिलाउने पुस्तिका",
    stage3_full: "३. पूर्ण बाइबल PDF",
    offline_pack: "अफलाइन प्याक",
    scripture_sample: "प्रमाणित पवित्र पाठ",
    books_included: "समावेश पुस्तकहरू",
    regional_editions: "क्षेत्र · छिमेकी संस्करण",
    index_label: "सबै संस्करण",
    more_word: "थप",
    mirror_archive_label: "Archive.org मिरर",
    print_freedom_note: "१-पाते प्रिन्ट, फोटोकपी र अफलाइन बाँड्न पूर्ण स्वतन्त्र",
    more_pdf_formats: "थप PDF ढाँचा, सुसमाचार र अफलाइन प्याक",
};

const LAO_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "ພຣະຄຳພີ",
    open_reader_prefix: "ອ່ານ",
    stage1_chapter: "1. PDF ບົດນີ້",
    stage2_booklet: "2. ປຶ້ມນ້ອຍພັບເຄິ່ງ",
    stage3_full: "3. ພຣະຄຳພີຄົບຊຸດ PDF",
    offline_pack: "ຊຸດອອບໄລນ໌",
    scripture_sample: "ຕົວຢ່າງພຣະຄຳພີ",
    books_included: "ພຣະທຳທີ່ລວມຢູ່",
    regional_editions: "ພາກພື້ນ · ພາສາໃກ້ຄຽງ",
    index_label: "ທຸກສະບັບ",
    more_word: "ອີກ",
    mirror_archive_label: "ສຳຮອງ Archive.org",
    print_freedom_note: "ພິມ 1 ໜ້າ, ຖ່າຍເອກະສານ ແລະ ແບ່ງປັນອອບໄລນ໌ໄດ້ຟຣີ",
    more_pdf_formats: "ຮູບແບບ PDF ເພີ່ມເຕີມ ແລະ ຊຸດອອບໄລນ໌",
};

const SW_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Biblia",
    open_reader_prefix: "Soma",
    stage1_chapter: "1. PDF ya Sura",
    stage2_booklet: "2. Kijitabu cha Kukunja",
    stage3_full: "3. Biblia Kamili PDF",
    offline_pack: "Kifurushi Nje ya Mtandao",
    scripture_sample: "Mfano wa Maandiko",
    books_included: "Vitabu vilivyomo",
    regional_editions: "Eneo · Toleo Jirani",
    index_label: "Toleo Zote",
    more_word: "zaidi",
    mirror_archive_label: "Nakala · Archive.org",
    print_freedom_note: "Huru kuchapisha upande 1, kunakili na kushiriki nje ya mtandao",
    more_pdf_formats: "Miundo zaidi ya PDF, Injili na kifurushi cha nje ya mtandao",
};

const HAU_STRINGS: LandingUiStrings = LandingUiStrings {
    bible_noun_plural: "Littattafai",
    open_reader_prefix: "Karanta",
    stage1_chapter: "1. PDF na Babi",
    stage2_booklet: "2. Ƙaramin Littafi",
    stage3_full: "3. Cikakken Littafi PDF",
    offline_pack: "Fakitin Wajen Intanet",
    scripture_sample: "Misalin Nassi",
    books_included: "Littattafai ciki",
    regional_editions: "Yanki · Harsuna Makwabta",
    index_label: "Dukan Harsuna",
    more_word: "ƙari",
    mirror_archive_label: "Ajiya · Archive.org",
    print_freedom_note: "Kyauta don bugawa shafi 1, kwafi da rabawa ba tare da intanet ba",
    more_pdf_formats: "Ƙarin tsarin PDF, Bishara da fakitin wajen intanet",
};

pub fn resolve_ui_hint(lang: &str, iso3: &str, macro_region_id: u8) -> &'static str {
    let l = lang.trim().to_ascii_lowercase();
    let i3 = iso3.trim().to_ascii_lowercase();
    let base = l.split(['-', '_']).next().unwrap_or(l.as_str());

    match (base, i3.as_str()) {
        ("es", _) | (_, "spa") => "es",
        ("en", _) | (_, "eng") => "en",
        ("ar", _)
        | (_, "arb" | "mey" | "arq" | "ary" | "arz" | "apd" | "apc" | "acm" | "ayl" | "aeb" | "pga" | "ckb") => "ar",
        ("fa", _) | (_, "pes" | "prs") => "fa",
        ("ur", _) | (_, "urd") => "ur",
        ("hi", _) | (_, "hin" | "mai" | "mag" | "bho" | "bgc" | "bhd" | "bhi" | "bht" | "bhu" | "ahr" | "dhn" | "gbl" | "hlb" | "hoy" | "lbm" | "mar" | "guj" | "pan" | "ory" | "asm" | "hne" | "thr" | "pwr") => "hi",
        ("bn", _) | (_, "ben") => "bn",
        ("id", _) | (_, "ind" | "zlm" | "zsm" | "msy" | "jav" | "sun" | "ace" | "wlo" | "mzq" | "pdo" | "row" | "adn") => "id",
        ("tr", _) | (_, "tur" | "azj" | "azb") => "tr",
        ("ru", _) | (_, "rus" | "kaz" | "kir" | "tgk" | "tuk" | "uzn" | "bel" | "ukr") => "ru",
        ("zh", _) | (_, "cmn" | "yue" | "wuu") => "zh-Hans",
        ("ko", _) | (_, "kor") => "ko",
        ("pt", _) | (_, "por" | "mgh" | "nkn") => "pt",
        ("fr", _)
        | (_, "fra" | "hat" | "lin" | "tdx" | "run" | "kin" | "ewe" | "wol" | "bam" | "mos" | "sag" | "zdj" | "mkw" | "shr" | "puu" | "sav" | "gux" | "bkw" | "iyx" | "yaf" | "yom" | "tyx" | "bre") => "fr",
        ("it", _) | (_, "ita") => "it",
        ("ja", _) | (_, "jpn") => "ja",
        ("vie", _) | ("vi", _) | (_, "vie" | "hre") => "vie",
        ("mya", _) | ("my", _) | (_, "mya" | "cfm" | "csy" | "cth" | "cek" | "dao" | "dnv" | "tcz" | "hlt") => "mya",
        ("npi", _) | ("ne", _) | (_, "npi") => "npi",
        ("lao", _) | ("lo", _) | (_, "lao") => "lao",
        ("lug", _) | (_, "lug") | ("nya", _) | (_, "nya") | ("ydd", _) | (_, "ydd") => "en",
        ("sw", _) | ("swh", _) | (_, "swh" | "nyn" | "ach" | "sbk" | "ndg" | "reg" | "dne" | "ikz" | "isn" | "kdc" | "kiz" | "lag" | "mwe" | "poy" | "vid" | "xnj" | "zaj" | "zak" | "zin" | "wbi") => "sw",
        ("hau", _) | ("ha", _) | (_, "hau") => "hau",
        _ => match macro_region_id {
            1 => "es",
            5 => "ru",
            6 => "ar",
            _ => "en",
        },
    }
}

pub fn localize_book_name(ui_hint: &str, code: &str) -> &'static str {
    let base = ui_hint.split(['-', '_']).next().unwrap_or("en");
    match (base, code.trim()) {
        ("es", "GEN") => "Génesis", ("es", "EXO") => "Éxodo", ("es", "LEV") => "Levítico",
        ("es", "NUM") => "Números", ("es", "DEU") => "Deuteronomio", ("es", "JOS") => "Josué",
        ("es", "JDG") => "Jueces", ("es", "RUT") => "Rut", ("es", "1SA") => "1 Samuel",
        ("es", "2SA") => "2 Samuel", ("es", "1KI") => "1 Reyes", ("es", "2KI") => "2 Reyes",
        ("es", "1CH") => "1 Crónicas", ("es", "2CH") => "2 Crónicas", ("es", "PSA") => "Salmos",
        ("es", "PRO") => "Proverbios", ("es", "ISA") => "Isaías", ("es", "MAT") => "Mateo",
        ("es", "MRK") => "Marcos", ("es", "LUK") => "Lucas", ("es", "JHN") => "Juan",
        ("es", "ACT") => "Hechos", ("es", "ROM") => "Romanos", ("es", "1CO") => "1 Corintios",
        ("es", "GAL") => "Gálatas", ("es", "EPH") => "Efesios", ("es", "PHP") => "Filipenses",
        ("es", "HEB") => "Hebreos", ("es", "JAS") => "Santiago", ("es", "REV") => "Apocalipsis",
        ("fr", "GEN") => "Genèse", ("fr", "EXO") => "Exode", ("fr", "LEV") => "Lévitique",
        ("fr", "NUM") => "Nombres", ("fr", "DEU") => "Deutéronome", ("fr", "JOS") => "Josué",
        ("fr", "JDG") => "Juges", ("fr", "RUT") => "Ruth", ("fr", "1SA") => "1 Samuel",
        ("fr", "2SA") => "2 Samuel", ("fr", "1KI") => "1 Rois", ("fr", "2KI") => "2 Rois",
        ("fr", "1CH") => "1 Chroniques", ("fr", "2CH") => "2 Chroniques", ("fr", "PSA") => "Psaumes",
        ("fr", "ISA") => "Ésaïe", ("fr", "MAT") => "Matthieu", ("fr", "MRK") => "Marc",
        ("fr", "LUK") => "Luc", ("fr", "JHN") => "Jean", ("fr", "ACT") => "Actes",
        ("fr", "ROM") => "Romains", ("fr", "REV") => "Apocalypse",
        ("pt", "GEN") => "Gênesis", ("pt", "EXO") => "Êxodo", ("pt", "LEV") => "Levítico",
        ("pt", "NUM") => "Números", ("pt", "DEU") => "Deuteronômio", ("pt", "PSA") => "Salmos",
        ("pt", "MAT") => "Mateus", ("pt", "MRK") => "Marcos", ("pt", "LUK") => "Lucas",
        ("pt", "JHN") => "João", ("pt", "ACT") => "Atos", ("pt", "ROM") => "Romanos", ("pt", "REV") => "Apocalipse",
        ("id", "GEN") => "Kejadian", ("id", "EXO") => "Keluaran", ("id", "PSA") => "Mazmur",
        ("id", "MAT") => "Matius", ("id", "MRK") => "Markus", ("id", "LUK") => "Lukas",
        ("id", "JHN") => "Yohanes", ("id", "ACT") => "Kisah Para Rasul", ("id", "ROM") => "Roma", ("id", "REV") => "Wahyu",
        ("ar", "GEN") => "التكوين", ("ar", "EXO") => "الخروج", ("ar", "PSA") => "المزامير",
        ("ar", "ISA") => "إشعياء", ("ar", "MAT") => "متى", ("ar", "MRK") => "مرقس",
        ("ar", "LUK") => "لوقا", ("ar", "JHN") => "يوحنا", ("ar", "ACT") => "أعمال الرسل",
        ("ar", "ROM") => "رومية", ("ar", "REV") => "الرؤيا",
        ("fa", "GEN") => "پیدایش", ("fa", "PSA") => "مزامیر", ("fa", "MAT") => "متی",
        ("fa", "MRK") => "مرقس", ("fa", "LUK") => "لوقا", ("fa", "JHN") => "یوحنا", ("fa", "ROM") => "رومیان", ("fa", "REV") => "مکاشفه",
        ("ur", "GEN") => "پیدائش", ("ur", "PSA") => "زبور", ("ur", "MAT") => "متی",
        ("ur", "MRK") => "مرقس", ("ur", "LUK") => "لوقا", ("ur", "JHN") => "یوحنا", ("ur", "ROM") => "رومیوں", ("ur", "REV") => "مکاشفہ",
        ("hi", "GEN") => "उत्पत्ति", ("hi", "PSA") => "भजन संहिता", ("hi", "MAT") => "मत्ती",
        ("hi", "MRK") => "मरकुस", ("hi", "LUK") => "लूका", ("hi", "JHN") => "यूहन्ना", ("hi", "ROM") => "रोमियों",
        ("bn", "GEN") => "আদিপুস্তক", ("bn", "PSA") => "গীতসংহিতা", ("bn", "MAT") => "মথি",
        ("bn", "MRK") => "মার্ক", ("bn", "LUK") => "লূক", ("bn", "JHN") => "যোহন", ("bn", "ROM") => "রোমীয়",
        ("ru", "GEN") => "Бытие", ("ru", "PSA") => "Псалтирь", ("ru", "MAT") => "Матфея",
        ("ru", "MRK") => "Марка", ("ru", "LUK") => "Луки", ("ru", "JHN") => "Иоанна", ("ru", "ROM") => "Римлянам",
        ("tr", "GEN") => "Yaratılış", ("tr", "PSA") => "Mezmurlar", ("tr", "MAT") => "Matta",
        ("tr", "MRK") => "Markos", ("tr", "LUK") => "Luka", ("tr", "JHN") => "Yuhanna", ("tr", "ROM") => "Romalılar",
        ("zh", "GEN") => "创世记", ("zh", "PSA") => "诗篇", ("zh", "MAT") => "马太福音",
        ("zh", "MRK") => "马可福音", ("zh", "LUK") => "路加福音", ("zh", "JHN") => "约翰福音", ("zh", "ROM") => "罗马书",
        ("ja", "GEN") => "創世記", ("ja", "PSA") => "詩篇", ("ja", "MAT") => "マタイ",
        ("ja", "MRK") => "マルコ", ("ja", "LUK") => "ルカ", ("ja", "JHN") => "ヨハネ", ("ja", "ROM") => "ローマ",
        ("ko", "GEN") => "창세기", ("ko", "PSA") => "시편", ("ko", "MAT") => "마태복음",
        ("ko", "MRK") => "마가복음", ("ko", "LUK") => "누가복음", ("ko", "JHN") => "요한복음", ("ko", "ROM") => "로마서",
        ("sw", "GEN") => "Mwanzo", ("sw", "PSA") => "Zaburi", ("sw", "MAT") => "Mathayo",
        ("sw", "MRK") => "Marko", ("sw", "LUK") => "Luka", ("sw", "JHN") => "Yohana", ("sw", "ROM") => "Warumi",
        ("hau", "GEN") => "Farawa", ("hau", "PSA") => "Zabura", ("hau", "MAT") => "Matta",
        ("hau", "MRK") => "Markus", ("hau", "LUK") => "Luka", ("hau", "JHN") => "Yohanna", ("hau", "ROM") => "Romawa",
        ("vie", "GEN") => "Sáng-thế Ký", ("vie", "PSA") => "Thi-thiên", ("vie", "MAT") => "Ma-thi-ơ",
        ("vie", "MRK") => "Mác", ("vie", "LUK") => "Lu-ca", ("vie", "JHN") => "Giăng", ("vie", "ROM") => "Rô-ma",
        (_, "GEN") => "Genesis", (_, "EXO") => "Exodus", (_, "LEV") => "Leviticus",
        (_, "NUM") => "Numbers", (_, "DEU") => "Deuteronomy", (_, "JOS") => "Joshua",
        (_, "JDG") => "Judges", (_, "RUT") => "Ruth", (_, "1SA") => "1 Samuel",
        (_, "2SA") => "2 Samuel", (_, "1KI") => "1 Kings", (_, "2KI") => "2 Kings",
        (_, "1CH") => "1 Chronicles", (_, "2CH") => "2 Chronicles", (_, "EZR") => "Ezra",
        (_, "NEH") => "Nehemiah", (_, "EST") => "Esther", (_, "JOB") => "Job",
        (_, "PSA") => "Psalms", (_, "PRO") => "Proverbs", (_, "ECC") => "Ecclesiastes",
        (_, "SNG") => "Song of Solomon", (_, "ISA") => "Isaiah", (_, "JER") => "Jeremiah",
        (_, "LAM") => "Lamentations", (_, "EZK") => "Ezekiel", (_, "DAN") => "Daniel",
        (_, "HOS") => "Hosea", (_, "JOL") => "Joel", (_, "AMO") => "Amos",
        (_, "OBA") => "Obadiah", (_, "JON") => "Jonah", (_, "MIC") => "Micah",
        (_, "NAM") => "Nahum", (_, "HAB") => "Habakkuk", (_, "ZEP") => "Zephaniah",
        (_, "HAG") => "Haggai", (_, "ZEC") => "Zechariah", (_, "MAL") => "Malachi",
        (_, "MAT") => "Matthew", (_, "MRK") => "Mark", (_, "LUK") => "Luke",
        (_, "JHN") => "John", (_, "ACT") => "Acts", (_, "ROM") => "Romans",
        (_, "1CO") => "1 Corinthians", (_, "2CO") => "2 Corinthians", (_, "GAL") => "Galatians",
        (_, "EPH") => "Ephesians", (_, "PHP") => "Philippians", (_, "COL") => "Colossians",
        (_, "1TH") => "1 Thessalonians", (_, "2TH") => "2 Thessalonians",
        (_, "1TI") => "1 Timothy", (_, "2TI") => "2 Timothy", (_, "TIT") => "Titus",
        (_, "PHM") => "Philemon", (_, "HEB") => "Hebrews", (_, "JAS") => "James",
        (_, "1PE") => "1 Peter", (_, "2PE") => "2 Peter", (_, "1JN") => "1 John",
        (_, "2JN") => "2 John", (_, "3JN") => "3 John", (_, "JUD") => "Jude",
        (_, "REV") => "Revelation",
        _ => "Scripture",
    }
}

/// Formatea referencias OSIS (`JHN.3.16`, `PSA.23.1`, etc.) a citas humanas localizadas
/// para los 6 libros ancla en las 24 lenguas núcleo (`GOLD-052`, `D07-CLIR`).
pub fn format_human_verse_ref(ui_hint: &str, osis: &str) -> String {
    let mut parts = osis.trim().split('.');
    let (Some(bk), Some(ch), Some(vs)) = (parts.next(), parts.next(), parts.next()) else {
        return osis.to_string();
    };
    let base = ui_hint.trim().to_ascii_lowercase();
    let short = base.split(['-', '_']).next().unwrap_or("en");
    let book = match (short, bk) {
        ("es", "JHN") => "Juan",
        ("es", "PSA") => "Salmo",
        ("es", "GEN") => "Génesis",
        ("es", "MAT") => "Mateo",
        ("es", "MRK") => "Marcos",
        ("es", "ROM") => "Romanos",
        ("fr", "JHN") => "Jean",
        ("fr", "PSA") => "Psaume",
        ("fr", "GEN") => "Genèse",
        ("fr", "MAT") => "Matthieu",
        ("fr", "MRK") => "Marc",
        ("fr", "ROM") => "Romains",
        ("pt", "JHN") => "João",
        ("pt", "PSA") => "Salmo",
        ("pt", "GEN") => "Gênesis",
        ("pt", "MAT") => "Mateus",
        ("pt", "MRK") => "Marcos",
        ("pt", "ROM") => "Romanos",
        ("de", "JHN") => "Johannes",
        ("de", "PSA") => "Psalm",
        ("de", "GEN") => "1. Mose",
        ("de", "MAT") => "Matthäus",
        ("de", "MRK") => "Markus",
        ("de", "ROM") => "Römer",
        ("it", "JHN") => "Giovanni",
        ("it", "PSA") => "Salmo",
        ("it", "GEN") => "Genesi",
        ("it", "MAT") => "Matteo",
        ("it", "MRK") => "Marco",
        ("it", "ROM") => "Romani",
        ("id", "JHN") => "Yohanes",
        ("id", "PSA") => "Mazmur",
        ("id", "GEN") => "Kejadian",
        ("id", "MAT") => "Matius",
        ("id", "MRK") => "Markus",
        ("id", "ROM") => "Roma",
        ("tr", "JHN") => "Yuhanna",
        ("tr", "PSA") => "Mezmur",
        ("tr", "GEN") => "Yaratılış",
        ("tr", "MAT") => "Matta",
        ("tr", "MRK") => "Markos",
        ("tr", "ROM") => "Romalılar",
        ("ru", "JHN") => "Иоанна",
        ("ru", "PSA") => "Псалом",
        ("ru", "GEN") => "Бытие",
        ("ru", "MAT") => "Матфея",
        ("ru", "MRK") => "Марка",
        ("ru", "ROM") => "Римлянам",
        ("zh", "JHN") => if base.contains("hant") { "約翰福音" } else { "约翰福音" },
        ("zh", "PSA") => if base.contains("hant") { "詩篇" } else { "诗篇" },
        ("zh", "GEN") => if base.contains("hant") { "創世記" } else { "创世记" },
        ("zh", "MAT") => if base.contains("hant") { "馬太福音" } else { "马太福音" },
        ("zh", "MRK") => if base.contains("hant") { "馬可福音" } else { "马可福音" },
        ("zh", "ROM") => if base.contains("hant") { "羅馬書" } else { "罗马书" },
        ("ja", "JHN") => "ヨハネ",
        ("ja", "PSA") => "詩篇",
        ("ja", "GEN") => "創世記",
        ("ja", "MAT") => "マタイ",
        ("ja", "MRK") => "マルコ",
        ("ja", "ROM") => "ローマ",
        ("ko", "JHN") => "요한복음",
        ("ko", "PSA") => "시편",
        ("ko", "GEN") => "창세기",
        ("ko", "MAT") => "마태복음",
        ("ko", "MRK") => "마가복음",
        ("ko", "ROM") => "로마서",
        ("hi", "JHN") => "यूहन्ना",
        ("hi", "PSA") => "भजन संहिता",
        ("hi", "GEN") => "उत्पत्ति",
        ("hi", "MAT") => "मत्ती",
        ("hi", "MRK") => "मरकुस",
        ("hi", "ROM") => "रोमियों",
        ("bn", "JHN") => "যোহন",
        ("bn", "PSA") => "গীতসংহিতা",
        ("bn", "GEN") => "আদিপুস্তক",
        ("bn", "MAT") => "মথি",
        ("bn", "MRK") => "মার্ক",
        ("bn", "ROM") => "রোমীয়",
        ("ar", "JHN") => "يوحنا",
        ("ar", "PSA") => "المزمور",
        ("ar", "GEN") => "التكوين",
        ("ar", "MAT") => "متى",
        ("ar", "MRK") => "مرقس",
        ("ar", "ROM") => "رومية",
        ("ur", "JHN") => "یوحنا",
        ("ur", "PSA") => "زبور",
        ("ur", "GEN") => "پیدائش",
        ("ur", "MAT") => "متی",
        ("ur", "MRK") => "مرقس",
        ("ur", "ROM") => "رومیوں",
        ("fa", "JHN") => "یوحنا",
        ("fa", "PSA") => "مزمور",
        ("fa", "GEN") => "پیدایش",
        ("fa", "MAT") => "متی",
        ("fa", "MRK") => "مرقس",
        ("fa", "ROM") => "رومیان",
        ("vie" | "vi", "JHN") => "Giăng",
        ("vie" | "vi", "PSA") => "Thi-thiên",
        ("vie" | "vi", "GEN") => "Sáng-thế Ký",
        ("vie" | "vi", "MAT") => "Ma-thi-ơ",
        ("vie" | "vi", "MRK") => "Mác",
        ("vie" | "vi", "ROM") => "Rô-ma",
        ("mya" | "my", "JHN") => "ရှင်ယောဟန်",
        ("mya" | "my", "PSA") => "ဆာလံ",
        ("mya" | "my", "GEN") => "ကမ္ဘာဦး",
        ("mya" | "my", "MAT") => "ရှင်မဿဲ",
        ("mya" | "my", "MRK") => "ရှင်မာကု",
        ("mya" | "my", "ROM") => "ရောမ",
        ("npi" | "ne", "JHN") => "यूहन्ना",
        ("npi" | "ne", "PSA") => "भजनसंग्रह",
        ("npi" | "ne", "GEN") => "उत्पत्ति",
        ("npi" | "ne", "MAT") => "मत्ती",
        ("npi" | "ne", "MRK") => "मर्कूस",
        ("npi" | "ne", "ROM") => "रोमी",
        ("lao" | "lo", "JHN") => "ໂຢຮັນ",
        ("lao" | "lo", "PSA") => "ເພງສັນລະເສີນ",
        ("lao" | "lo", "GEN") => "ປະຖົມມະການ",
        ("lao" | "lo", "MAT") => "ມັດທາຍ",
        ("lao" | "lo", "MRK") => "ມາລະໂກ",
        ("lao" | "lo", "ROM") => "ໂຣມ",
        ("sw" | "swh", "JHN") => "Yohana",
        ("sw" | "swh", "PSA") => "Zaburi",
        ("sw" | "swh", "GEN") => "Mwanzo",
        ("sw" | "swh", "MAT") => "Mathayo",
        ("sw" | "swh", "MRK") => "Marko",
        ("sw" | "swh", "ROM") => "Warumi",
        ("hau" | "ha", "JHN") => "Yohanna",
        ("hau" | "ha", "PSA") => "Zabura",
        ("hau" | "ha", "GEN") => "Farawa",
        ("hau" | "ha", "MAT") => "Matta",
        ("hau" | "ha", "MRK") => "Markus",
        ("hau" | "ha", "ROM") => "Romawa",
        (_, "JHN") => "John",
        (_, "PSA") => "Psalm",
        (_, "GEN") => "Genesis",
        (_, "MAT") => "Matthew",
        (_, "MRK") => "Mark",
        (_, "ROM") => "Romans",
        _ => localize_book_name(ui_hint, bk),
    };
    format!("{} {}:{}", book, ch, vs)
}

pub fn landing_strings(ui_locale: &str) -> &'static LandingUiStrings {
    let norm = ui_locale.trim().to_ascii_lowercase();
    let base = norm.split(['-', '_']).next().unwrap_or(norm.as_str());
    match base {
        "es" => &ES_STRINGS,
        "ar" => &AR_STRINGS,
        "fa" => &FA_STRINGS,
        "ur" => &UR_STRINGS,
        "hi" => &HI_STRINGS,
        "bn" => &BN_STRINGS,
        "id" => &ID_STRINGS,
        "tr" => &TR_STRINGS,
        "ru" => &RU_STRINGS,
        "zh" => &ZH_HANS_STRINGS,
        "ko" => &KO_STRINGS,
        "pt" => &PT_STRINGS,
        "fr" => &FR_STRINGS,
        "it" => &IT_STRINGS,
        "ja" => &JA_STRINGS,
        "vie" | "vi" => &VIE_STRINGS,
        "mya" | "my" => &MYA_STRINGS,
        "npi" | "ne" => &NPI_STRINGS,
        "lao" | "lo" => &LAO_STRINGS,
        "sw" | "swh" => &SW_STRINGS,
        "hau" | "ha" => &HAU_STRINGS,
        _ => &EN_STRINGS,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_22_ui_locales_avoid_spanish_leak_and_bidi_regression() {
        let non_es = [
            "en", "ar", "fa", "ur", "hi", "bn", "id", "tr", "ru", "zh-Hans", "ko", "pt", "fr",
            "it", "ja", "vie", "mya", "npi", "lao", "sw", "hau",
        ];
        for loc in non_es {
            let s = landing_strings(loc);
            assert!(!s.stage2_booklet.contains("Cuadernillo"), "{loc} leaked Spanish");
            assert!(!s.stage3_full.contains("Escalonada"), "{loc} leaked Spanish");
            assert!(!s.offline_pack.contains("للعمل"), "{loc} BiDi regression");
            assert!(!s.stage2_booklet.contains("4N"), "{loc} leaked (4N) jargon");
            assert!(!s.stage3_full.contains(".ekpack") && !s.offline_pack.contains(".ekpack"));
            assert!(!s.stage1_chapter.is_empty());
            assert!(!s.mirror_archive_label.is_empty());
            assert!(!s.print_freedom_note.is_empty());
            assert!(s.mirror_archive_label.contains("Archive.org"));
        }
        assert_eq!(resolve_ui_hint("mya", "mya", 11), "mya");
        assert_eq!(resolve_ui_hint("vie", "vie", 11), "vie");
        assert_eq!(resolve_ui_hint("npi", "npi", 9), "npi");
        assert_eq!(resolve_ui_hint("lao", "lao", 11), "lao");
        assert_eq!(resolve_ui_hint("sw", "swh", 8), "sw");
        assert_eq!(resolve_ui_hint("hau", "hau", 7), "hau");
        assert_eq!(resolve_ui_hint("lin", "lin", 8), "fr");
        assert_eq!(resolve_ui_hint("hat", "hat", 1), "fr");
        assert_eq!(resolve_ui_hint("ydd", "ydd", 1), "en");
        assert_eq!(resolve_ui_hint("mey", "mey", 6), "ar");
        assert_eq!(resolve_ui_hint("nya", "nya", 8), "en");
        assert_eq!(resolve_ui_hint("lug", "lug", 8), "en");
        assert_eq!(localize_book_name("es", "JHN"), "Juan");
        assert_eq!(localize_book_name("fr", "JHN"), "Jean");
        assert_eq!(localize_book_name("en", "PSA"), "Psalms");
        assert_eq!(format_human_verse_ref("es", "JHN.3.16"), "Juan 3:16");
        assert_eq!(format_human_verse_ref("fr", "JHN.3.16"), "Jean 3:16");
        assert_eq!(format_human_verse_ref("es", "PSA.23.1"), "Salmo 23:1");
        assert_eq!(format_human_verse_ref("id", "JHN.3.16"), "Yohanes 3:16");
        assert_eq!(format_human_verse_ref("ar", "JHN.3.16"), "يوحنا 3:16");
        assert!(!format_human_verse_ref("en", "JHN.3.16").contains("JHN."));
    }
}
