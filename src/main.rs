//! Stella Rust - 3D NYT-Style Crossword Game
//!
//! Main entry point for the 3D crossword puzzle game.
//! Features soft-body bouncy letter cubes with tactile interactions.

use bevy::prelude::*;

mod components;
mod resources;
mod mesh;
mod textures;
mod physics;
mod input;
mod ui;
mod game;
mod audio;
mod rounded_box;

// Rolt physics integration (optional feature)
#[cfg(feature = "rolt_physics")]
mod rolt_physics;

use physics::SoftBodyPhysicsPlugin;
use input::InputPlugin;
use ui::GameUIPlugin;
use game::GamePlugin;
use audio::GameAudioPlugin;

fn main() {
    App::new()
        // Bevy default plugins with custom window settings
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Stella - 3D Crossword".to_string(),
                resolution: (1280u32, 720u32).into(),
                canvas: Some("#bevy".to_owned()), // For WASM
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }))
        // Game plugins
        .add_plugins((
            GamePlugin,
            SoftBodyPhysicsPlugin,
            InputPlugin,
            GameUIPlugin,
            GameAudioPlugin,
        ))
        // Clear color for the scene
        .insert_resource(ClearColor(Color::srgb(0.15, 0.18, 0.22)))
        .run();
}
