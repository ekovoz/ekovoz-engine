use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use image::{RgbaImage, Rgba};
use imageproc::drawing::draw_filled_rect_mut;
use imageproc::rect::Rect;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Mask {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

pub fn load_masks(path: &str) -> HashMap<String, Option<Mask>> {
    let file = fs::File::open(path).expect("No se pudo leer masks.json");
    serde_json::from_reader(file).expect("JSON de máscaras inválido")
}

pub fn apply_mask(image: &mut RgbaImage, mask: &Mask) {
    let rect = Rect::at(mask.x as i32, mask.y as i32).of_size(mask.width, mask.height);
    let color = Rgba([255u8, 255u8, 255u8, 255u8]); // Blanco Sólido
    draw_filled_rect_mut(image, rect, color);
}
