//! Rendering utilities for the crossword game.
//!
//! This module contains mesh generation, texture generation, and material setup.

pub mod cube_mesh;
pub mod letter_texture;
pub mod materials;

pub use cube_mesh::*;
pub use letter_texture::*;
pub use materials::*;

use bevy::prelude::*;

/// Plugin for rendering-related functionality.
pub struct RenderingPlugin;

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LetterTextureCache>()
            .init_resource::<CubeMeshHandle>();
    }
}
