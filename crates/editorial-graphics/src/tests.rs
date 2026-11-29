use crate::{bilateral, morphology, sauvola};
use image::{GrayImage, Luma};

#[test]
fn test_bilateral_clamping_white_residual() {
    let mut img = GrayImage::new(10, 10);
    // Llenar con fondo blanco y motas de grafito claro (246 a 250)
    for y in 0..10 {
        for x in 0..10 {
            img.put_pixel(x, y, Luma([248]));
        }
    }
    // Píxel oscuro (trazo)
    img.put_pixel(5, 5, Luma([20]));

    let clamped = bilateral::clamp_residual_white(&img, 245);
    // Los píxeles 248 deben quedar en 255 puro
    assert_eq!(clamped.get_pixel(0, 0)[0], 255);
    // El trazo oscuro debe permanecer intacto
    assert_eq!(clamped.get_pixel(5, 5)[0], 20);
}

#[test]
fn test_sauvola_o1_binary_separation() {
    let mut img = GrayImage::new(40, 40);
    // Fondo claro con gradiente suave
    for y in 0..40 {
        for x in 0..40 {
            let bg_val = (240 + (x % 10)) as u8;
            img.put_pixel(x, y, Luma([bg_val]));
        }
    }

    // Dibujar línea vertical negra (trazo estructural de dibujo)
    for y in 5..35 {
        img.put_pixel(20, y, Luma([30]));
    }

    let binarized = sauvola::apply_sauvola(&img);

    // Verificar que el trazo central es negro puro (0)
    for y in 5..35 {
        assert_eq!(binarized.get_pixel(20, y)[0], 0, "El trazo debe ser negro a y={}", y);
    }

    // Verificar que el fondo circundante es blanco puro (255)
    assert_eq!(binarized.get_pixel(5, 5)[0], 255, "El fondo debe ser blanco");
    assert_eq!(binarized.get_pixel(35, 35)[0], 255, "El fondo debe ser blanco");
}

#[test]
fn test_morphology_stroke_reinforcement() {
    let mut img = GrayImage::new(20, 20);
    // Todo blanco
    for pixel in img.pixels_mut() {
        pixel[0] = 255;
    }
    // Un solo pixel negro en (10, 10)
    img.put_pixel(10, 10, Luma([0]));

    let dilated = morphology::apply_dilatation(&img);
    // La cruz L1 alrededor de (10, 10) debe haberse engrosado a negro
    assert_eq!(dilated.get_pixel(10, 10)[0], 0);
    assert_eq!(dilated.get_pixel(9, 10)[0], 0);
    assert_eq!(dilated.get_pixel(11, 10)[0], 0);
    assert_eq!(dilated.get_pixel(10, 9)[0], 0);
    assert_eq!(dilated.get_pixel(10, 11)[0], 0);
    // Las esquinas lejanas siguen blancas
    assert_eq!(dilated.get_pixel(0, 0)[0], 255);
}
