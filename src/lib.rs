//! Stella Rust - 3D NYT-style Crossword Game
//!
//! A tactile, interactive 3D crossword puzzle game built with Bevy and Rolt physics.
//!
//! # Features
//!
//! - 3D crossword grid with soft-body physics
//! - Touch/mouse interaction with raycasting
//! - Drag-to-select word input
//! - UI overlay for clue display
//! - Cross-platform: iOS (Metal), Web (WASM), Desktop
//!
//! # Architecture
//!
//! The game is organized into several modules:
//! - `components`: ECS components for game entities
//! - `puzzle`: Crossword puzzle data structures
//! - `rendering`: Mesh generation and materials
//! - `physics`: Soft-body physics simulation
//! - `systems`: Game logic systems
//! - `plugins`: Bevy plugin bundles

pub mod components;
pub mod puzzle;
pub mod rendering;
pub mod physics;
pub mod systems;
pub mod plugins;

pub use plugins::CrosswordGamePlugin;
