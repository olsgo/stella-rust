//! Puzzle data structures and loading.
//!
//! This module contains the data structures for representing crossword puzzles
//! and functionality for loading puzzle data.

use bevy::prelude::*;

/// Represents a single clue in the crossword.
#[derive(Debug, Clone)]
pub struct Clue {
    /// The clue number (e.g., 1, 2, 3...).
    pub number: usize,
    /// The clue text.
    pub text: String,
    /// The answer to the clue.
    pub answer: String,
    /// Starting row position (0-indexed).
    pub start_row: usize,
    /// Starting column position (0-indexed).
    pub start_col: usize,
    /// Direction of the clue.
    pub direction: ClueDirection,
}

impl Clue {
    /// Returns the positions of all cells this clue spans.
    pub fn cell_positions(&self) -> Vec<(usize, usize)> {
        let len = self.answer.len();
        match self.direction {
            ClueDirection::Across => (0..len)
                .map(|i| (self.start_row, self.start_col + i))
                .collect(),
            ClueDirection::Down => (0..len)
                .map(|i| (self.start_row + i, self.start_col))
                .collect(),
        }
    }
}

/// Direction of a clue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClueDirection {
    Across,
    Down,
}

/// A cell in the crossword grid.
#[derive(Debug, Clone)]
pub enum Cell {
    /// A letter cell with the solution character.
    Letter(char),
    /// A black/blocked cell.
    Black,
}

/// Represents a complete crossword puzzle.
#[derive(Resource, Debug, Clone)]
pub struct Puzzle {
    /// Title of the puzzle.
    pub title: String,
    /// Theme of the puzzle (if any).
    pub theme: Option<String>,
    /// Width of the grid (number of columns).
    pub width: usize,
    /// Height of the grid (number of rows).
    pub height: usize,
    /// The grid cells (row-major order).
    pub grid: Vec<Vec<Cell>>,
    /// Across clues.
    pub across_clues: Vec<Clue>,
    /// Down clues.
    pub down_clues: Vec<Clue>,
}

impl Default for Puzzle {
    fn default() -> Self {
        Self::sample_puzzle()
    }
}

impl Puzzle {
    /// Get the cell at a specific position.
    pub fn get_cell(&self, row: usize, col: usize) -> Option<&Cell> {
        self.grid.get(row).and_then(|r| r.get(col))
    }

    /// Check if a position contains a letter cell.
    pub fn is_letter_cell(&self, row: usize, col: usize) -> bool {
        matches!(self.get_cell(row, col), Some(Cell::Letter(_)))
    }

    /// Get the letter at a position (if it's a letter cell).
    pub fn get_letter(&self, row: usize, col: usize) -> Option<char> {
        match self.get_cell(row, col) {
            Some(Cell::Letter(c)) => Some(*c),
            _ => None,
        }
    }

    /// Find clues that include a specific cell.
    pub fn find_clues_for_cell(&self, row: usize, col: usize) -> (Option<&Clue>, Option<&Clue>) {
        let across = self
            .across_clues
            .iter()
            .find(|c| c.cell_positions().contains(&(row, col)));
        let down = self
            .down_clues
            .iter()
            .find(|c| c.cell_positions().contains(&(row, col)));
        (across, down)
    }

    /// Creates a sample puzzle for testing.
    pub fn sample_puzzle() -> Self {
        // A simple 5x5 puzzle with a Brazilian theme
        let grid = vec![
            vec![
                Cell::Letter('S'),
                Cell::Letter('A'),
                Cell::Letter('M'),
                Cell::Letter('B'),
                Cell::Letter('A'),
            ],
            vec![
                Cell::Letter('A'),
                Cell::Black,
                Cell::Letter('A'),
                Cell::Black,
                Cell::Letter('C'),
            ],
            vec![
                Cell::Letter('O'),
                Cell::Letter('C'),
                Cell::Letter('E'),
                Cell::Letter('A'),
                Cell::Letter('N'),
            ],
            vec![
                Cell::Black,
                Cell::Letter('A'),
                Cell::Letter('R'),
                Cell::Black,
                Cell::Letter('E'),
            ],
            vec![
                Cell::Letter('R'),
                Cell::Letter('I'),
                Cell::Letter('O'),
                Cell::Letter('S'),
                Cell::Letter('A'),
            ],
        ];

        let across_clues = vec![
            Clue {
                number: 1,
                text: "Brazilian dance and music genre".to_string(),
                answer: "SAMBA".to_string(),
                start_row: 0,
                start_col: 0,
                direction: ClueDirection::Across,
            },
            Clue {
                number: 3,
                text: "Large body of salt water".to_string(),
                answer: "OCEAN".to_string(),
                start_row: 2,
                start_col: 0,
                direction: ClueDirection::Across,
            },
            Clue {
                number: 5,
                text: "Famous Brazilian city, for short".to_string(),
                answer: "RIOSA".to_string(),
                start_row: 4,
                start_col: 0,
                direction: ClueDirection::Across,
            },
        ];

        let down_clues = vec![
            Clue {
                number: 1,
                text: "Brazilian city, ___ Paulo".to_string(),
                answer: "SAO".to_string(),
                start_row: 0,
                start_col: 0,
                direction: ClueDirection::Down,
            },
            Clue {
                number: 2,
                text: "Hot food from Mexico or Brazil".to_string(),
                answer: "MAERO".to_string(),
                start_row: 0,
                start_col: 2,
                direction: ClueDirection::Down,
            },
            Clue {
                number: 4,
                text: "Sugar producer region".to_string(),
                answer: "ACANA".to_string(),
                start_row: 0,
                start_col: 4,
                direction: ClueDirection::Down,
            },
        ];

        Self {
            title: "Brazilian Beats".to_string(),
            theme: Some("Brazilian Culture".to_string()),
            width: 5,
            height: 5,
            grid,
            across_clues,
            down_clues,
        }
    }
}

/// Plugin for puzzle-related functionality.
pub struct PuzzlePlugin;

impl Plugin for PuzzlePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Puzzle>();
    }
}
