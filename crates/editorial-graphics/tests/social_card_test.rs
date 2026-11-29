use editorial_graphics::social_preview::{generate_social_card, SocialCardConfig, OG_WIDTH, OG_HEIGHT};
use std::path::PathBuf;

#[test]
fn test_social_card_dimensions_and_weight() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root_dir = manifest_dir.parent().unwrap().parent().unwrap();
    let plate_path = root_dir.join("assets/plates_clean/0005.png");

    let out_dir = manifest_dir.join("../../target/tmp_test");
    let out_file = out_dir.join("test_og.png");

    let config = SocialCardConfig::default();

    let img = generate_social_card(&plate_path, &config, &out_file)
        .expect("Fallo al generar social card");

    // 1. Validar dimensiones exactas (1200 x 630 px)
    assert_eq!(img.width(), OG_WIDTH, "El ancho debe ser exactamente 1200 px");
    assert_eq!(img.height(), OG_HEIGHT, "El alto debe ser exactamente 630 px");

    // 2. Validar ratio 1.9047 ~ 1.91
    let ratio = img.width() as f32 / img.height() as f32;
    assert!((ratio - 1.9047).abs() < 0.01, "El aspect ratio debe ser 1.9047 (1.91:1)");

    // 3. Validar peso en disco <= 300 KB
    let metadata = std::fs::metadata(&out_file).expect("Fallo al leer metadatos de test_og.png");
    let size_kb = metadata.len() / 1024;
    println!("Tamaño generado de test_og.png: {} KB", size_kb);
    assert!(size_kb <= 300, "El peso de og.png debe ser <= 300 KB para WhatsApp (actual: {} KB)", size_kb);
    assert!(size_kb > 20, "El archivo no debe estar corrupto ni vacío");

    // 4. Validar que la página del libro tiene contenido
    // Píxel en la página del libro (ej. x = 750, y = 300)
    let px = img.get_pixel(750, 300);
    // No debe ser idéntico al fondo oscuro (#0f141e)
    assert!(px[0] > 100 || px[1] > 100 || px[2] > 100, "La página del libro debe tener fondo claro");

    // Limpiar archivo temporal de test
    let _ = std::fs::remove_file(&out_file);
    let _ = std::fs::remove_dir(&out_dir);
}
