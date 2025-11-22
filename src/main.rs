//! Stella Rust - 3D NYT-style Crossword Game
//!
//! Entry point for the crossword puzzle application.

use bevy::prelude::*;

mod components;
mod puzzle;
mod rendering;
mod physics;
mod systems;
mod plugins;

use plugins::CrosswordGamePlugin;
use systems::scene::setup_scene;

fn main() {
    App::new()
        // Default Bevy plugins with custom window settings
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Stella - 3D Crossword".to_string(),
                resolution: (1280u32, 720u32).into(),
                canvas: Some("#bevy".to_string()), // For WASM
                fit_canvas_to_parent: true,
                prevent_default_event_handling: false,
                ..default()
            }),
            ..default()
        }))
        // Game plugin with all systems
        .add_plugins(CrosswordGamePlugin)
        // Scene setup (camera, lights)
        .add_systems(Startup, setup_scene)
        // Run the app
        .run();
}
