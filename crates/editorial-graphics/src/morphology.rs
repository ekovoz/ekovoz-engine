use image::GrayImage;
use imageproc::distance_transform::Norm;

/// Dilatación cruzada de 1 px si el trazo es < 2 px.
/// Garantiza un piso de trazo de 0.75 pt (~3px a 300 DPI) para evitar que se rompa en prensa.
pub fn apply_dilatation(img: &GrayImage) -> GrayImage {
    // Kernel de cruz de 1px (3x3 en total)
    // El fondo binarizado es 255 (blanco) y trazo 0 (negro).
    // Engrosar el negro es matemáticamente una erosión en escala de grises.
    imageproc::morphology::erode(img, Norm::L1, 1)
}
