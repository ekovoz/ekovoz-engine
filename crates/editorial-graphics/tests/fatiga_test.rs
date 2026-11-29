use editorial_graphics::{bilateral, morphology, sauvola};
use image::{GrayImage, Luma};

#[test]
fn test_fatiga_fotocopia_tercera_generacion() {
    // 1. Crear lienzo de 120x120 simulando una página escaneada degradada
    let mut canvas = GrayImage::new(120, 120);

    // Simular iluminación no uniforme (sombra de fotocopiadora barata: 210 a 248)
    for y in 0..120 {
        for x in 0..120 {
            let base_light = 220 + ((x * 20) / 120) as u8;
            // Ruido de salpicado de tóner (motas claras entre 246 y 252)
            let speckle = if (x * 17 + y * 31) % 19 == 0 { 246 } else { base_light };
            canvas.put_pixel(x, y, Luma([speckle]));
        }
    }

    // 2. Dibujar trazo de dibujo lineal (un círculo o cruz estructural con gris 40-70)
    for i in 20..100 {
        // Línea horizontal
        canvas.put_pixel(i, 60, Luma([50]));
        // Línea vertical
        canvas.put_pixel(60, i, Luma([55]));
    }

    // 3. Ejecutar el pipeline canónico D5-C
    // Paso 1: Filtro bilateral con clipeo de grafito/motas
    let step1 = bilateral::apply_bilateral_filter(&canvas);

    // Paso 2: Binarización Sauvola O(1) con radio 15 y k=0.2
    let step2 = sauvola::apply_sauvola(&step1);

    // Paso 3: Dilatación morfológica para garantizar piso de 0.75 pt en prensa humilde
    let clean_plate = morphology::apply_dilatation(&step2);

    // 4. Validar Criterios de Aceptación D5-C:
    // A) Continuidad del trazo estructural: toda la cruz debe ser negra (0)
    for i in 25..95 {
        assert_eq!(
            clean_plate.get_pixel(i, 60)[0],
            0,
            "Trazo horizontal roto en x={}",
            i
        );
        assert_eq!(
            clean_plate.get_pixel(60, i)[0],
            0,
            "Trazo vertical roto en y={}",
            i
        );
    }

    // B) Purga del fondo: esquinas y zonas sin trazo deben ser 100% blanco puro (255)
    assert_eq!(clean_plate.get_pixel(5, 5)[0], 255, "Fondo superior izquierdo contaminado");
    assert_eq!(clean_plate.get_pixel(110, 5)[0], 255, "Fondo superior derecho contaminado");
    assert_eq!(clean_plate.get_pixel(5, 110)[0], 255, "Fondo inferior izquierdo contaminado");
    assert_eq!(clean_plate.get_pixel(110, 110)[0], 255, "Fondo inferior derecho contaminado");
}
