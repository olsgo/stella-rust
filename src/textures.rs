//! Letter Texture Generation for 3D Crossword Game
//!
//! This module handles procedural generation of letter textures for cube faces.

use bevy::prelude::*;
use std::collections::HashMap;

/// Configuration for letter texture generation
#[derive(Debug, Clone)]
pub struct LetterTextureConfig {
    /// Width and height of the texture in pixels
    pub size: u32,
    /// Background color
    pub background_color: Color,
    /// Letter color
    pub letter_color: Color,
    /// Font scale (relative to texture size)
    pub font_scale: f32,
}

impl Default for LetterTextureConfig {
    fn default() -> Self {
        Self {
            size: 128,
            background_color: Color::srgb(0.95, 0.95, 0.90), // Off-white
            letter_color: Color::srgb(0.1, 0.1, 0.15),       // Dark gray
            font_scale: 0.7,
        }
    }
}

/// Generate raw RGBA pixels for a letter texture
fn generate_letter_pixels(letter: char, config: &LetterTextureConfig) -> Vec<u8> {
    let size = config.size as usize;
    let mut pixels = vec![0u8; size * size * 4]; // RGBA

    // Get background color components
    let bg = config.background_color.to_srgba();
    let bg_r = (bg.red * 255.0) as u8;
    let bg_g = (bg.green * 255.0) as u8;
    let bg_b = (bg.blue * 255.0) as u8;

    // Get letter color components
    let fg = config.letter_color.to_srgba();
    let fg_r = (fg.red * 255.0) as u8;
    let fg_g = (fg.green * 255.0) as u8;
    let fg_b = (fg.blue * 255.0) as u8;

    // Fill with background
    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            pixels[idx] = bg_r;
            pixels[idx + 1] = bg_g;
            pixels[idx + 2] = bg_b;
            pixels[idx + 3] = 255;
        }
    }

    // Get bitmap pattern for the letter
    let pattern = get_letter_bitmap(letter);

    // Calculate letter dimensions
    let letter_size = (size as f32 * config.font_scale) as usize;
    let offset_x = (size - letter_size) / 2;
    let offset_y = (size - letter_size) / 2;

    // Draw the letter
    let pattern_size = 7; // Our bitmap font is 7x7
    let scale = letter_size as f32 / pattern_size as f32;

    for py in 0..pattern_size {
        for px in 0..pattern_size {
            if pattern[py][px] == 1 {
                // Calculate the area this pixel covers in the output
                let start_x = offset_x + (px as f32 * scale) as usize;
                let end_x = offset_x + ((px + 1) as f32 * scale) as usize;
                let start_y = offset_y + (py as f32 * scale) as usize;
                let end_y = offset_y + ((py + 1) as f32 * scale) as usize;

                // Fill the scaled pixel area
                for y in start_y..end_y.min(size) {
                    for x in start_x..end_x.min(size) {
                        let idx = (y * size + x) * 4;
                        pixels[idx] = fg_r;
                        pixels[idx + 1] = fg_g;
                        pixels[idx + 2] = fg_b;
                        pixels[idx + 3] = 255;
                    }
                }
            }
        }
    }

    pixels
}

/// Generate a texture for a single letter using a bitmap font approach
pub fn generate_letter_texture(letter: char, config: &LetterTextureConfig) -> Image {
    let size = config.size;
    let pixels = generate_letter_pixels(letter, config);

    Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        &[255, 255, 255, 255], // Placeholder - will be overwritten
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::MAIN_WORLD | bevy::asset::RenderAssetUsages::RENDER_WORLD,
    ).with_data(pixels)
}

/// Generate a blank/empty cell texture
pub fn generate_blank_texture(config: &LetterTextureConfig) -> Image {
    let size = config.size as usize;
    let mut pixels = vec![0u8; size * size * 4];

    let bg = config.background_color.to_srgba();
    let r = (bg.red * 255.0) as u8;
    let g = (bg.green * 255.0) as u8;
    let b = (bg.blue * 255.0) as u8;

    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            pixels[idx] = r;
            pixels[idx + 1] = g;
            pixels[idx + 2] = b;
            pixels[idx + 3] = 255;
        }
    }

    Image::new_fill(
        bevy::render::render_resource::Extent3d {
            width: config.size,
            height: config.size,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        &[255, 255, 255, 255],
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::MAIN_WORLD | bevy::asset::RenderAssetUsages::RENDER_WORLD,
    ).with_data(pixels)
}

/// Generate all letter textures and return handles
pub fn generate_all_letter_textures(
    images: &mut Assets<Image>,
    config: &LetterTextureConfig,
) -> HashMap<char, Handle<Image>> {
    let mut textures = HashMap::new();

    // Generate A-Z
    for c in 'A'..='Z' {
        let image = generate_letter_texture(c, config);
        let handle = images.add(image);
        textures.insert(c, handle);
    }

    // Generate blank texture
    let blank = generate_blank_texture(config);
    textures.insert(' ', images.add(blank));

    textures
}

/// Get a 7x7 bitmap pattern for a letter
fn get_letter_bitmap(letter: char) -> [[u8; 7]; 7] {
    match letter.to_ascii_uppercase() {
        'A' => [
            [0, 0, 1, 1, 1, 0, 0],
            [0, 1, 0, 0, 0, 1, 0],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 1, 1, 1, 1, 1, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
        ],
        'B' => [
            [1, 1, 1, 1, 1, 0, 0],
            [1, 0, 0, 0, 0, 1, 0],
            [1, 0, 0, 0, 0, 1, 0],
            [1, 1, 1, 1, 1, 0, 0],
            [1, 0, 0, 0, 0, 1, 0],
            [1, 0, 0, 0, 0, 1, 0],
            [1, 1, 1, 1, 1, 0, 0],
        ],
        'C' => [
            [0, 1, 1, 1, 1, 1, 0],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 1],
            [0, 1, 1, 1, 1, 1, 0],
        ],
        'D' => [
            [1, 1, 1, 1, 1, 0, 0],
            [1, 0, 0, 0, 0, 1, 0],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 1, 0],
            [1, 1, 1, 1, 1, 0, 0],
        ],
        'E' => [
            [1, 1, 1, 1, 1, 1, 1],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 1, 1, 1, 1, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 1, 1, 1, 1, 1, 1],
        ],
        'F' => [
            [1, 1, 1, 1, 1, 1, 1],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 1, 1, 1, 1, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
        ],
        'G' => [
            [0, 1, 1, 1, 1, 1, 0],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 1, 1, 1, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [0, 1, 1, 1, 1, 1, 0],
        ],
        'H' => [
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 1, 1, 1, 1, 1, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
        ],
        'I' => [
            [1, 1, 1, 1, 1, 1, 1],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [1, 1, 1, 1, 1, 1, 1],
        ],
        'J' => [
            [0, 0, 0, 0, 0, 0, 1],
            [0, 0, 0, 0, 0, 0, 1],
            [0, 0, 0, 0, 0, 0, 1],
            [0, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [0, 1, 1, 1, 1, 1, 0],
        ],
        'K' => [
            [1, 0, 0, 0, 0, 1, 0],
            [1, 0, 0, 0, 1, 0, 0],
            [1, 0, 0, 1, 0, 0, 0],
            [1, 1, 1, 0, 0, 0, 0],
            [1, 0, 0, 1, 0, 0, 0],
            [1, 0, 0, 0, 1, 0, 0],
            [1, 0, 0, 0, 0, 1, 0],
        ],
        'L' => [
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 1, 1, 1, 1, 1, 1],
        ],
        'M' => [
            [1, 0, 0, 0, 0, 0, 1],
            [1, 1, 0, 0, 0, 1, 1],
            [1, 0, 1, 0, 1, 0, 1],
            [1, 0, 0, 1, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
        ],
        'N' => [
            [1, 0, 0, 0, 0, 0, 1],
            [1, 1, 0, 0, 0, 0, 1],
            [1, 0, 1, 0, 0, 0, 1],
            [1, 0, 0, 1, 0, 0, 1],
            [1, 0, 0, 0, 1, 0, 1],
            [1, 0, 0, 0, 0, 1, 1],
            [1, 0, 0, 0, 0, 0, 1],
        ],
        'O' => [
            [0, 1, 1, 1, 1, 1, 0],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [0, 1, 1, 1, 1, 1, 0],
        ],
        'P' => [
            [1, 1, 1, 1, 1, 1, 0],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 1, 1, 1, 1, 1, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
            [1, 0, 0, 0, 0, 0, 0],
        ],
        'Q' => [
            [0, 1, 1, 1, 1, 1, 0],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 1, 0, 0, 1],
            [1, 0, 0, 0, 1, 0, 1],
            [0, 1, 1, 1, 1, 1, 1],
        ],
        'R' => [
            [1, 1, 1, 1, 1, 1, 0],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 1, 1, 1, 1, 1, 0],
            [1, 0, 0, 1, 0, 0, 0],
            [1, 0, 0, 0, 1, 0, 0],
            [1, 0, 0, 0, 0, 1, 0],
        ],
        'S' => [
            [0, 1, 1, 1, 1, 1, 0],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 0],
            [0, 1, 1, 1, 1, 1, 0],
            [0, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [0, 1, 1, 1, 1, 1, 0],
        ],
        'T' => [
            [1, 1, 1, 1, 1, 1, 1],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
        ],
        'U' => [
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [0, 1, 1, 1, 1, 1, 0],
        ],
        'V' => [
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [0, 1, 0, 0, 0, 1, 0],
            [0, 1, 0, 0, 0, 1, 0],
            [0, 0, 1, 0, 1, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
        ],
        'W' => [
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 0, 0, 0, 1],
            [1, 0, 0, 1, 0, 0, 1],
            [1, 0, 1, 0, 1, 0, 1],
            [1, 1, 0, 0, 0, 1, 1],
            [1, 0, 0, 0, 0, 0, 1],
        ],
        'X' => [
            [1, 0, 0, 0, 0, 0, 1],
            [0, 1, 0, 0, 0, 1, 0],
            [0, 0, 1, 0, 1, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 1, 0, 1, 0, 0],
            [0, 1, 0, 0, 0, 1, 0],
            [1, 0, 0, 0, 0, 0, 1],
        ],
        'Y' => [
            [1, 0, 0, 0, 0, 0, 1],
            [0, 1, 0, 0, 0, 1, 0],
            [0, 0, 1, 0, 1, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
        ],
        'Z' => [
            [1, 1, 1, 1, 1, 1, 1],
            [0, 0, 0, 0, 0, 1, 0],
            [0, 0, 0, 0, 1, 0, 0],
            [0, 0, 0, 1, 0, 0, 0],
            [0, 0, 1, 0, 0, 0, 0],
            [0, 1, 0, 0, 0, 0, 0],
            [1, 1, 1, 1, 1, 1, 1],
        ],
        _ => [
            [0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0],
            [0, 0, 0, 0, 0, 0, 0],
        ],
    }
}

/// Image extension trait for setting data
trait ImageWithData {
    fn with_data(self, data: Vec<u8>) -> Self;
}

impl ImageWithData for Image {
    fn with_data(mut self, data: Vec<u8>) -> Self {
        self.data = Some(data);
        self
    }
}
