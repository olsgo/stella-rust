//! Custom Bevy plugins for the crossword game.

use bevy::prelude::*;
use crate::puzzle::PuzzlePlugin;
use crate::physics::PhysicsPlugin;
use crate::rendering::RenderingPlugin;
use crate::systems::{GridPlugin, InputPlugin, SelectionPlugin, UiPlugin};

/// Main game plugin that bundles all game functionality.
pub struct CrosswordGamePlugin;

impl Plugin for CrosswordGamePlugin {
    fn build(&self, app: &mut App) {
        app
            // Data/resources
            .add_plugins(PuzzlePlugin)
            .add_plugins(RenderingPlugin)
            .add_plugins(PhysicsPlugin)
            // Systems
            .add_plugins(GridPlugin)
            .add_plugins(InputPlugin)
            .add_plugins(SelectionPlugin)
            .add_plugins(UiPlugin);
    }
}
