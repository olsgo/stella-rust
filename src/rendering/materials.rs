//! Material definitions for the crossword game.

use bevy::prelude::*;

/// Create a standard material for a cube with a letter texture.
pub fn create_cube_material(
    materials: &mut Assets<StandardMaterial>,
    texture: Handle<Image>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color_texture: Some(texture),
        base_color: Color::WHITE,
        metallic: 0.0,
        perceptual_roughness: 0.7, // Slightly rough for a matte, Play-Doh look
        reflectance: 0.3,
        ..default()
    })
}

/// Create a highlighted material for selected cubes.
pub fn create_highlighted_material(
    materials: &mut Assets<StandardMaterial>,
    texture: Handle<Image>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color_texture: Some(texture),
        base_color: Color::srgb(0.7, 0.85, 1.0), // Light blue tint
        metallic: 0.0,
        perceptual_roughness: 0.6,
        reflectance: 0.4,
        emissive: LinearRgba::new(0.1, 0.15, 0.25, 1.0),
        ..default()
    })
}

/// Create a hovered material for cubes under the pointer.
pub fn create_hovered_material(
    materials: &mut Assets<StandardMaterial>,
    texture: Handle<Image>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color_texture: Some(texture),
        base_color: Color::srgb(1.0, 1.0, 0.9), // Slight warm tint
        metallic: 0.0,
        perceptual_roughness: 0.65,
        reflectance: 0.35,
        emissive: LinearRgba::new(0.05, 0.05, 0.02, 1.0),
        ..default()
    })
}

/// Create a solved material for correctly filled cubes.
pub fn create_solved_material(
    materials: &mut Assets<StandardMaterial>,
    texture: Handle<Image>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color_texture: Some(texture),
        base_color: Color::srgb(0.8, 1.0, 0.8), // Light green tint
        metallic: 0.0,
        perceptual_roughness: 0.6,
        reflectance: 0.35,
        emissive: LinearRgba::new(0.05, 0.15, 0.05, 1.0),
        ..default()
    })
}
