//! Stella Rust - 3D NYT-Style Crossword Game
//!
//! A 3D crossword puzzle game built with Bevy and Rolt physics engine.
//! Features soft-body bouncy letter cubes with tactile interactions.

pub mod components;
pub mod resources;
pub mod mesh;
pub mod textures;
pub mod physics;
pub mod input;
pub mod ui;
pub mod game;
pub mod audio;
pub mod rounded_box;

// Rolt physics integration (optional - requires rolt crate to be available)
#[cfg(feature = "rolt_physics")]
pub mod rolt_physics;

pub use components::*;
pub use resources::*;
