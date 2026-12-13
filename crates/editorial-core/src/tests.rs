use crate::manifest::{WorkManifest, TranslationGate};
use crate::sanitizer::get_canonical_timestamp;
use crate::work::WorkKind;
use chrono::{Datelike, Timelike};

#[test]
fn test_gate_d9() {
    let manifest = WorkManifest {
        work_id: "felices".to_string(),
        version: 1,
        class: "A".to_string(),
        profiles: vec!["foto".to_string()],
        papers: Some(vec!["a4".to_string(), "letter".to_string()]),
        dict_id: Some("zstd_eco".to_string()),
        granularity: Some("coarse".to_string()),
        pubkey: None,
        creator_commitment_hash: None,
        license: Some("CC-BY-SA-4.0".to_string()),
        translations: vec![
            TranslationGate { lang: "es".to_string(), approved: true },
            TranslationGate { lang: "en".to_string(), approved: false },
            TranslationGate { lang: "it".to_string(), approved: false },
            TranslationGate { lang: "id".to_string(), approved: false },
            TranslationGate { lang: "tr".to_string(), approved: false },
            TranslationGate { lang: "ru".to_string(), approved: false },
        ],
    };

    // Aprobado por Gate D9
    assert!(manifest.can_publish_to_campo("es", false).is_ok());
    // Nuevos idiomas no aprobados por Gate D9 (Fase de revisión pastoral nativa)
    assert!(manifest.can_publish_to_campo("en", false).is_err());
    assert!(manifest.can_publish_to_campo("it", false).is_err());
    assert!(manifest.can_publish_to_campo("id", false).is_err());
    assert!(manifest.can_publish_to_campo("tr", false).is_err());
    assert!(manifest.can_publish_to_campo("ru", false).is_err());
    
    // No aprobado pero forzado explícitamente en laboratorio (--force-unvetted-stress-test)
    assert!(manifest.can_publish_to_campo("ru", true).is_ok());
    assert!(manifest.can_publish_to_campo("it", true).is_ok());
    
    // Idioma no listado en el manifiesto
    assert!(manifest.can_publish_to_campo("zh-Hans", false).is_err());
}

#[test]
fn test_manifest_paper_deserialization_from_toml() {
    let toml_str = r#"
        work_id = "felices"
        version = 1
        class = "A"
        profiles = ["foto", "doc", "papel"]
        papers = ["a4", "letter"]
        dict_id = "zstd_eco"
        granularity = "coarse"

        [[translations]]
        lang = "es"
        approved = true

        [[translations]]
        lang = "ar"
        approved = false

        [[translations]]
        lang = "it"
        approved = false
    "#;

    let manifest: WorkManifest = toml::from_str(toml_str).expect("Debe deserializar manifest.toml con papers");
    assert_eq!(manifest.work_id, "felices");
    assert_eq!(manifest.version, 1);
    assert_eq!(manifest.dict_id, Some("zstd_eco".to_string()));
    assert_eq!(manifest.granularity, Some("coarse".to_string()));
    assert_eq!(manifest.papers, Some(vec!["a4".to_string(), "letter".to_string()]));
    assert_eq!(manifest.translations.len(), 3);
    assert!(manifest.translations[0].approved);
    assert!(!manifest.translations[1].approved);
    assert!(!manifest.translations[2].approved);
}

#[test]
fn test_d8_canonical_timestamp() {
    let dt = get_canonical_timestamp();
    assert_eq!(dt.year(), 2026);
    assert_eq!(dt.month(), 1);
    assert_eq!(dt.day(), 1);
    assert_eq!(dt.hour(), 0);
    assert_eq!(dt.minute(), 0);
    assert_eq!(dt.second(), 0);
}

#[test]
fn test_language_pack_deserialization() {
    use crate::language::LanguagePack;

    let toml_str = r#"
        code = "ur"
        slug = "ur"
        name = "Urdu"
        autonym = "اردو"
        direction = "rtl"
        script = "Arab"
        font_family = "Noto Nastaliq Urdu"
        line_height_scale = 1.65
        font_size_scale = 0.92
        locale = "ur_PK"
        approved = true
    "#;

    let pack: LanguagePack = toml::from_str(toml_str).expect("Debe deserializar paquete de idioma");
    assert_eq!(pack.code, "ur");
    assert_eq!(pack.autonym, "اردو");
    assert!(pack.is_rtl());
    assert_eq!(pack.font_family, "Noto Nastaliq Urdu");
    assert!((pack.line_height_scale - 1.65).abs() < 1e-4);
    assert!((pack.font_size_scale - 0.92).abs() < 1e-4);
    assert!(pack.approved);
}

#[test]
fn test_load_all_languages_discovers_all_16_packs() {
    use crate::language::load_all_languages;
    use std::path::Path;

    // Buscar el directorio languages/ en ruta local o desde el crate
    let lang_dir = if Path::new("languages").exists() {
        Path::new("languages")
    } else if Path::new("../../languages").exists() {
        Path::new("../../languages")
    } else {
        panic!("Directorio languages/ no encontrado");
    };

    let packs = load_all_languages(lang_dir).expect("Debe cargar todos los paquetes de idiomas");
    assert!(
        packs.len() >= 16,
        "Debe haber al menos los 16 paquetes de idiomas declarativos más stp registrados, encontrados: {}",
        packs.len()
    );

    // Verificar códigos canónicos (16 macrolenguas + stp Tepehuano del Sur)
    let expected_codes = [
        "ar", "bn", "en", "es", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "stp", "tr", "ur", "zh-Hans"
    ];
    for code in &expected_codes {
        assert!(packs.contains_key(*code), "Falta el paquete de idioma: {}", code);
    }

    // Verificar direccionamiento RTL
    assert!(packs["ar"].is_rtl(), "Árabe debe ser RTL");
    assert!(packs["ur"].is_rtl(), "Urdu debe ser RTL");
    assert!(packs["fa"].is_rtl(), "Persa debe ser RTL");

    // Verificar direccionamiento LTR
    assert!(!packs["es"].is_rtl(), "Español debe ser LTR");
    assert!(!packs["en"].is_rtl(), "Inglés debe ser LTR");
    assert!(!packs["zh-Hans"].is_rtl(), "Chino debe ser LTR");
    assert!(!packs["ja"].is_rtl(), "Japonés debe ser LTR");
    assert!(!packs["ko"].is_rtl(), "Coreano debe ser LTR");

    // Verificar fuentes específicas
    assert_eq!(packs["ur"].font_family, "Noto Nastaliq Urdu");
    assert_eq!(packs["ja"].font_family, "Noto Sans JP");
    assert_eq!(packs["ko"].font_family, "Noto Sans KR");
    assert_eq!(packs["zh-Hans"].font_family, "Noto Sans SC");

    // Verificar calibración tipográfica especial de Nastaliq Urdu
    assert!(packs["ur"].line_height_scale > 1.5, "Urdu requiere compensación de interlineado vertical");
}

#[test]
fn test_discover_all_works_dynamic() {
    use crate::work::discover_all_works;
    use std::path::Path;

    let path = if Path::new("obras").exists() {
        "obras"
    } else {
        "../../obras"
    };

    let works = discover_all_works(path).expect("Debe descubrir obras en el directorio obras/");
    assert!(works.len() >= 2, "Debe descubrir al menos felices y evangelios");

    let felices = works.iter().find(|w| w.id == "felices").expect("Debe existir obra felices");
    assert_eq!(felices.total_plates, 27);
    assert_eq!(felices.expected_sheets_pages(), 28);
    assert_eq!(felices.expected_booklet_spreads(), 14);

    let evangelios = works.iter().find(|w| w.id == "evangelios").expect("Debe existir obra evangelios");
    assert_eq!(evangelios.total_plates, 104);
    assert_eq!(evangelios.work_kind(), WorkKind::ContinuousEncounterManual);
    assert_eq!(evangelios.manifest.granularity.as_deref(), Some("encounter"));
    assert_eq!(evangelios.expected_sheets_pages(), 104);
    assert_eq!(evangelios.expected_booklet_spreads(), 52);

    let root = Path::new(path).parent().unwrap_or_else(|| Path::new("."));
    assert!(
        !root.join("obras/evangelios/gospels_3779_verses.json").exists(),
        "gospels_3779_verses.json V1 debris must remain removed"
    );
}


