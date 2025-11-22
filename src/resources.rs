//! Game Resources for the 3D Crossword Game
//!
//! This module defines global game state and resources.

use bevy::prelude::*;
use std::collections::HashMap;

/// Current game state
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Loading,
    Playing,
    Paused,
    Completed,
}

/// Direction of word selection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionDirection {
    Across,
    Down,
}

/// Resource tracking the current selection state
#[derive(Resource, Debug, Clone, Default)]
pub struct SelectionState {
    /// Currently selected cube entity
    pub selected_cube: Option<Entity>,
    /// Current selection direction (across or down)
    pub direction: Option<SelectionDirection>,
    /// List of cubes in the current selection path (for drag selection)
    pub selection_path: Vec<Entity>,
    /// Whether we're currently in a drag operation
    pub is_dragging: bool,
    /// Starting position of the current drag
    pub drag_start: Option<(usize, usize)>,
}

impl SelectionState {
    pub fn clear(&mut self) {
        self.selected_cube = None;
        self.direction = None;
        self.selection_path.clear();
        self.is_dragging = false;
        self.drag_start = None;
    }

    pub fn start_selection(&mut self, entity: Entity, grid_pos: (usize, usize)) {
        self.selected_cube = Some(entity);
        self.selection_path.clear();
        self.selection_path.push(entity);
        self.is_dragging = true;
        self.drag_start = Some(grid_pos);
        self.direction = None; // Will be determined by first drag movement
    }
}

/// Resource holding the current puzzle data
#[derive(Resource, Debug, Clone)]
pub struct PuzzleData {
    /// Width of the crossword grid
    pub width: usize,
    /// Height of the crossword grid
    pub height: usize,
    /// Grid of cells (None = black cell, Some(char) = letter cell with solution)
    pub grid: Vec<Vec<Option<char>>>,
    /// Across clues: clue_number -> (clue_text, answer, start_row, start_col)
    pub across_clues: HashMap<usize, Clue>,
    /// Down clues: clue_number -> (clue_text, answer, start_row, start_col)
    pub down_clues: HashMap<usize, Clue>,
    /// Title of the puzzle
    pub title: String,
    /// Theme description (revealed after completion)
    pub theme: Option<String>,
}

/// A crossword clue
#[derive(Debug, Clone)]
pub struct Clue {
    /// The clue number (1, 2, 3, etc.)
    pub number: usize,
    /// The clue text
    pub text: String,
    /// The answer
    pub answer: String,
    /// Starting row in the grid
    pub start_row: usize,
    /// Starting column in the grid
    pub start_col: usize,
}

impl Default for PuzzleData {
    fn default() -> Self {
        // Create a simple demo puzzle
        Self::demo_puzzle()
    }
}

impl PuzzleData {
    /// Creates a simple demo puzzle for testing
    pub fn demo_puzzle() -> Self {
        // A simple 5x5 puzzle with a Brazilian theme
        let grid = vec![
            vec![Some('S'), Some('A'), Some('M'), Some('B'), Some('A')],
            vec![Some('A'), None, Some('A'), None, Some('C')],
            vec![Some('O'), Some('C'), Some('R'), Some('A'), Some('I')],
            vec![None, Some('A'), Some('I'), None, Some('A')],
            vec![Some('R'), Some('I'), Some('O'), None, Some('I')],
        ];

        let mut across_clues = HashMap::new();
        across_clues.insert(
            1,
            Clue {
                number: 1,
                text: "Brazilian dance and music genre".to_string(),
                answer: "SAMBA".to_string(),
                start_row: 0,
                start_col: 0,
            },
        );
        across_clues.insert(
            3,
            Clue {
                number: 3,
                text: "Brazilian berry superfood".to_string(),
                answer: "ACAI".to_string(),
                start_row: 2,
                start_col: 1,
            },
        );
        across_clues.insert(
            5,
            Clue {
                number: 5,
                text: "Famous Brazilian city (abbrev.)".to_string(),
                answer: "RIO".to_string(),
                start_row: 4,
                start_col: 0,
            },
        );

        let mut down_clues = HashMap::new();
        down_clues.insert(
            1,
            Clue {
                number: 1,
                text: "City in Brazil known for beaches".to_string(),
                answer: "SAO".to_string(),
                start_row: 0,
                start_col: 0,
            },
        );
        down_clues.insert(
            2,
            Clue {
                number: 2,
                text: "Type of music from Brazil".to_string(),
                answer: "MARIO".to_string(),
                start_row: 0,
                start_col: 2,
            },
        );
        down_clues.insert(
            4,
            Clue {
                number: 4,
                text: "Brazilian capoeira".to_string(),
                answer: "ACAI".to_string(),
                start_row: 1,
                start_col: 4,
            },
        );

        Self {
            width: 5,
            height: 5,
            grid,
            across_clues,
            down_clues,
            title: "Brazilian Vibes".to_string(),
            theme: Some("Explore the culture and flavors of Brazil!".to_string()),
        }
    }

    /// Get the letter at a grid position
    pub fn get_letter(&self, row: usize, col: usize) -> Option<char> {
        self.grid.get(row).and_then(|r| r.get(col).copied()).flatten()
    }

    /// Check if a position is a black cell
    pub fn is_black_cell(&self, row: usize, col: usize) -> bool {
        self.grid
            .get(row)
            .and_then(|r| r.get(col))
            .map(|c| c.is_none())
            .unwrap_or(true)
    }
}

/// Resource for cube mesh and material handles
#[derive(Resource, Debug, Clone, Default)]
pub struct CubeAssets {
    /// Handle to the rounded cube mesh
    pub cube_mesh: Option<Handle<Mesh>>,
    /// Letter textures: character -> texture handle
    pub letter_textures: HashMap<char, Handle<Image>>,
    /// Base material for cubes
    pub base_material: Option<Handle<StandardMaterial>>,
    /// Selected material
    pub selected_material: Option<Handle<StandardMaterial>>,
    /// Hovered material
    pub hover_material: Option<Handle<StandardMaterial>>,
}

/// Physics settings resource
#[derive(Resource, Debug, Clone)]
pub struct PhysicsSettings {
    /// Stiffness of the soft-body springs
    pub stiffness: f32,
    /// Damping factor for oscillation
    pub damping: f32,
    /// Mass of each cube
    pub mass: f32,
    /// Maximum deformation distance
    pub max_deformation: f32,
    /// Force applied on press
    pub press_force: f32,
}

impl Default for PhysicsSettings {
    fn default() -> Self {
        Self {
            stiffness: 150.0,
            damping: 8.0,
            mass: 1.0,
            max_deformation: 0.15,
            press_force: 2.0,
        }
    }
}

/// Grid layout settings
#[derive(Resource, Debug, Clone)]
pub struct GridSettings {
    /// Size of each cube
    pub cube_size: f32,
    /// Spacing between cubes
    pub cube_spacing: f32,
    /// Offset to center the grid
    pub grid_offset: Vec3,
}

impl Default for GridSettings {
    fn default() -> Self {
        Self {
            cube_size: 1.0,
            cube_spacing: 0.1,
            grid_offset: Vec3::ZERO,
        }
    }
}

impl GridSettings {
    /// Calculate world position for a grid cell
    pub fn grid_to_world(&self, row: usize, col: usize, grid_width: usize, grid_height: usize) -> Vec3 {
        let total_width = grid_width as f32 * (self.cube_size + self.cube_spacing) - self.cube_spacing;
        let total_height = grid_height as f32 * (self.cube_size + self.cube_spacing) - self.cube_spacing;

        let x = col as f32 * (self.cube_size + self.cube_spacing) - total_width / 2.0 + self.cube_size / 2.0;
        let z = row as f32 * (self.cube_size + self.cube_spacing) - total_height / 2.0 + self.cube_size / 2.0;

        Vec3::new(x, 0.0, z) + self.grid_offset
    }
}

/// Current active clue resource
#[derive(Resource, Debug, Clone, Default)]
pub struct ActiveClue {
    pub clue_number: Option<usize>,
    pub direction: Option<SelectionDirection>,
    pub text: String,
}
