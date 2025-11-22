//! ECS Components for the 3D Crossword Game
//!
//! This module defines all the components used in the game's entity-component system.

use bevy::prelude::*;

/// Marker component for crossword letter cubes
#[derive(Component, Debug, Clone)]
pub struct LetterCube {
    /// The letter displayed on this cube (None if blank/empty)
    pub letter: Option<char>,
    /// The correct letter (solution) for this cell
    pub solution: char,
    /// Grid position (row, column)
    pub grid_pos: (usize, usize),
    /// Whether this cube has been correctly filled
    pub is_correct: bool,
}

impl LetterCube {
    pub fn new(solution: char, grid_pos: (usize, usize)) -> Self {
        Self {
            letter: None,
            solution,
            grid_pos,
            is_correct: false,
        }
    }

    pub fn with_letter(solution: char, grid_pos: (usize, usize), letter: char) -> Self {
        Self {
            letter: Some(letter),
            solution,
            grid_pos,
            is_correct: letter == solution,
        }
    }

    /// Check if the cube shows the correct letter
    pub fn check_answer(&self) -> bool {
        self.letter.map(|l| l == self.solution).unwrap_or(false)
    }
}

/// Component for cubes that are currently selected
#[derive(Component, Debug, Clone, Default)]
pub struct Selected;

/// Component for cubes that are being hovered over
#[derive(Component, Debug, Clone, Default)]
pub struct Hovered;

/// Component for cubes that are part of the current selection path (during drag)
#[derive(Component, Debug, Clone)]
pub struct InSelectionPath {
    /// Order in the selection path (0 = first selected)
    pub order: usize,
}

/// Component linking a cube to its clue(s)
#[derive(Component, Debug, Clone)]
pub struct ClueAssociation {
    /// Across clue ID (if part of an across word)
    pub across_clue: Option<usize>,
    /// Down clue ID (if part of a down word)
    pub down_clue: Option<usize>,
    /// Position within the across word (0-indexed)
    pub across_position: Option<usize>,
    /// Position within the down word (0-indexed)
    pub down_position: Option<usize>,
}

/// Component for soft-body physics state
#[derive(Component, Debug, Clone)]
pub struct SoftBodyState {
    /// Original vertex positions (for deformation reference)
    pub rest_positions: Vec<Vec3>,
    /// Current deformation offset from rest position
    pub deformation: Vec<Vec3>,
    /// Velocity of each vertex
    pub velocities: Vec<Vec3>,
    /// Whether the body is currently being pressed
    pub is_pressed: bool,
    /// Point where pressure is being applied (local space)
    pub press_point: Option<Vec3>,
}

impl Default for SoftBodyState {
    fn default() -> Self {
        Self {
            rest_positions: Vec::new(),
            deformation: Vec::new(),
            velocities: Vec::new(),
            is_pressed: false,
            press_point: None,
        }
    }
}

/// Marker component for black cells (non-playable cells in the grid)
#[derive(Component, Debug, Clone, Default)]
pub struct BlackCell;

/// Component for crossword grid entity
#[derive(Component, Debug, Clone)]
pub struct CrosswordGrid {
    pub width: usize,
    pub height: usize,
}

/// Component for the main game camera
#[derive(Component, Debug, Clone, Default)]
pub struct GameCamera;

/// Component for UI elements
#[derive(Component, Debug, Clone)]
pub struct ClueDisplay;

/// Component for the currently active clue text
#[derive(Component, Debug, Clone, Default)]
pub struct ActiveClueText;

/// Component for the on-screen keyboard (if used)
#[derive(Component, Debug, Clone)]
pub struct KeyboardButton {
    pub key: char,
}

/// Component for visual effects on cubes
#[derive(Component, Debug, Clone)]
pub struct CubeVisuals {
    /// Base color of the cube
    pub base_color: Color,
    /// Color when selected
    pub selected_color: Color,
    /// Color when hovered
    pub hover_color: Color,
    /// Color when correctly filled
    pub correct_color: Color,
}

impl Default for CubeVisuals {
    fn default() -> Self {
        Self {
            base_color: Color::srgb(0.95, 0.95, 0.90), // Off-white, paper-like
            selected_color: Color::srgb(0.4, 0.6, 0.9), // Blue highlight
            hover_color: Color::srgb(0.8, 0.85, 0.95), // Light blue
            correct_color: Color::srgb(0.5, 0.85, 0.5), // Green for correct
        }
    }
}
