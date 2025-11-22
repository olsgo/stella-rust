//! Game components for the crossword puzzle game.
//!
//! This module contains all ECS components used in the game.

use bevy::prelude::*;

/// Marker component for crossword cube entities.
#[derive(Component, Debug, Clone)]
pub struct CrosswordCube {
    /// The row in the crossword grid (0-indexed from top).
    pub row: usize,
    /// The column in the crossword grid (0-indexed from left).
    pub col: usize,
    /// The solution letter for this cube (uppercase A-Z).
    pub solution_letter: char,
    /// The currently displayed letter (None if empty/not filled).
    pub current_letter: Option<char>,
    /// Whether this cube's letter has been correctly filled.
    pub is_solved: bool,
}

impl CrosswordCube {
    pub fn new(row: usize, col: usize, solution_letter: char) -> Self {
        Self {
            row,
            col,
            solution_letter: solution_letter.to_ascii_uppercase(),
            current_letter: None,
            is_solved: false,
        }
    }

    /// Check if the current letter matches the solution.
    pub fn check_letter(&self) -> bool {
        self.current_letter
            .map(|c| c.to_ascii_uppercase() == self.solution_letter)
            .unwrap_or(false)
    }
}

/// Component for cubes that belong to a clue slot.
#[derive(Component, Debug, Clone)]
pub struct ClueSlotMember {
    /// Index of the clue this cube belongs to (across).
    pub across_clue_index: Option<usize>,
    /// Index of the clue this cube belongs to (down).
    pub down_clue_index: Option<usize>,
}

/// Component marking a cube as currently selected.
#[derive(Component, Debug, Clone, Default)]
pub struct Selected;

/// Component marking a cube as hovered.
#[derive(Component, Debug, Clone, Default)]
pub struct Hovered;

/// Component for soft-body physics state.
#[derive(Component, Debug, Clone)]
pub struct SoftBodyState {
    /// Deformation amount (0.0 = no deformation, 1.0 = max deformation).
    pub deformation: f32,
    /// Velocity of deformation for spring-back animation.
    pub velocity: f32,
    /// Target deformation (what we're animating towards).
    pub target: f32,
}

impl Default for SoftBodyState {
    fn default() -> Self {
        Self {
            deformation: 0.0,
            velocity: 0.0,
            target: 0.0,
        }
    }
}

/// Resource tracking the current selection state.
#[derive(Resource, Debug, Clone, Default)]
pub struct SelectionState {
    /// Whether a drag selection is currently active.
    pub is_dragging: bool,
    /// The direction of the current selection (Across or Down).
    pub direction: Option<SelectionDirection>,
    /// Ordered list of selected cube entities.
    pub selected_cubes: Vec<Entity>,
    /// The starting position of the drag.
    pub start_position: Option<(usize, usize)>,
}

impl SelectionState {
    pub fn clear(&mut self) {
        self.is_dragging = false;
        self.direction = None;
        self.selected_cubes.clear();
        self.start_position = None;
    }
}

/// Direction of word selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionDirection {
    Across,
    Down,
}

/// Resource for the current active clue.
#[derive(Resource, Debug, Clone, Default)]
pub struct ActiveClue {
    /// The clue text to display.
    pub text: Option<String>,
    /// The clue number and direction label (e.g., "5-Across").
    pub label: Option<String>,
    /// Expected answer length.
    pub length: Option<usize>,
}

/// Component for UI elements that display clue text.
#[derive(Component, Debug, Clone, Default)]
pub struct ClueDisplayText;

/// Component for UI elements that display clue label.
#[derive(Component, Debug, Clone, Default)]
pub struct ClueLabelText;

/// Marker component for the main 3D camera.
#[derive(Component, Debug, Clone, Default)]
pub struct MainCamera;
