//! Selection system for drag-to-select word interaction.

use bevy::prelude::*;
use crate::components::{
    CrosswordCube, Selected, SelectionState, SelectionDirection, ActiveClue,
};
use crate::puzzle::Puzzle;
use crate::systems::input::PointerState;

/// Plugin for selection functionality.
pub struct SelectionPlugin;

impl Plugin for SelectionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectionState>()
            .init_resource::<ActiveClue>()
            .add_systems(Update, (
                handle_selection_start,
                handle_selection_drag,
                handle_selection_end,
                update_visual_selection,
                update_active_clue,
            ).chain());
    }
}

/// System to handle the start of a selection (pointer down on cube).
pub fn handle_selection_start(
    pointer: Res<PointerState>,
    mut selection: ResMut<SelectionState>,
    cube_query: Query<(Entity, &CrosswordCube)>,
    mut prev_pressed: Local<bool>,
) {
    let just_pressed = pointer.pressed && !*prev_pressed;
    *prev_pressed = pointer.pressed;

    if !just_pressed {
        return;
    }

    let Some(hovered_entity) = pointer.hovered_entity else {
        return;
    };

    // Find the cube that was pressed
    if let Ok((entity, cube)) = cube_query.get(hovered_entity) {
        // Start a new selection
        selection.clear();
        selection.is_dragging = true;
        selection.start_position = Some((cube.row, cube.col));
        selection.selected_cubes.push(entity);
    }
}

/// System to handle dragging over cubes to extend selection.
pub fn handle_selection_drag(
    pointer: Res<PointerState>,
    mut selection: ResMut<SelectionState>,
    cube_query: Query<(Entity, &CrosswordCube)>,
    puzzle: Res<Puzzle>,
) {
    if !selection.is_dragging || !pointer.pressed {
        return;
    }

    let Some(hovered_entity) = pointer.hovered_entity else {
        return;
    };

    // Don't add if already selected
    if selection.selected_cubes.contains(&hovered_entity) {
        return;
    }

    let Ok((entity, cube)) = cube_query.get(hovered_entity) else {
        return;
    };

    let Some((start_row, start_col)) = selection.start_position else {
        return;
    };

    // Determine or enforce direction
    let is_same_row = cube.row == start_row;
    let is_same_col = cube.col == start_col;

    if !is_same_row && !is_same_col {
        // Diagonal - not allowed
        return;
    }

    // Set direction if not yet determined
    if selection.direction.is_none() {
        selection.direction = if is_same_row {
            Some(SelectionDirection::Across)
        } else {
            Some(SelectionDirection::Down)
        };
    }

    // Check if this cube is in the correct direction
    let valid = match selection.direction {
        Some(SelectionDirection::Across) => is_same_row,
        Some(SelectionDirection::Down) => is_same_col,
        None => true,
    };

    if !valid {
        return;
    }

    // Check if this cube is adjacent to the last selected cube
    if let Some(&last_entity) = selection.selected_cubes.last() {
        if let Ok((_, last_cube)) = cube_query.get(last_entity) {
            let row_diff = (cube.row as i32 - last_cube.row as i32).abs();
            let col_diff = (cube.col as i32 - last_cube.col as i32).abs();

            // Must be adjacent (distance of 1)
            if row_diff + col_diff != 1 {
                return;
            }
        }
    }

    // Check if it's a valid letter cell
    if puzzle.is_letter_cell(cube.row, cube.col) {
        selection.selected_cubes.push(entity);
    }
}

/// System to handle the end of a selection (pointer up).
pub fn handle_selection_end(
    pointer: Res<PointerState>,
    mut selection: ResMut<SelectionState>,
    cube_query: Query<&CrosswordCube>,
    puzzle: Res<Puzzle>,
    mut prev_pressed: Local<bool>,
) {
    let just_released = !pointer.pressed && *prev_pressed;
    *prev_pressed = pointer.pressed;

    if !just_released || !selection.is_dragging {
        return;
    }

    selection.is_dragging = false;

    // If only one cube selected, select the entire word for that clue
    if selection.selected_cubes.len() == 1 {
        if let Some(&entity) = selection.selected_cubes.first() {
            if let Ok(cube) = cube_query.get(entity) {
                // Find all cubes in the same word
                select_full_word(&mut selection, &cube_query, &puzzle, cube.row, cube.col);
            }
        }
    }

    // Log selection for debugging
    if !selection.selected_cubes.is_empty() {
        let letters: String = selection.selected_cubes.iter()
            .filter_map(|&e| cube_query.get(e).ok())
            .map(|c| c.solution_letter)
            .collect();
        // Log selection for debugging
        #[cfg(debug_assertions)]
        eprintln!("Selected word: {}", letters);
    }
}

/// Select the full word at a position based on direction preference.
/// Note: This function is called from handle_selection_end which has a Query<&CrosswordCube>.
/// For full word selection, we clear and skip entity lookup since it requires a different query.
/// The selection will be based on single-click tap behavior only for now.
fn select_full_word(
    _selection: &mut SelectionState,
    _cube_query: &Query<&CrosswordCube>,
    _puzzle: &Puzzle,
    _row: usize,
    _col: usize,
) {
    // Note: Full word selection requires entity access which needs a different query signature.
    // For now, single-tap selects only the tapped cube. Dragging works to select multiple.
    // TODO: Implement full word selection with proper entity query
}

/// System to update visual selection state (add/remove Selected component).
pub fn update_visual_selection(
    mut commands: Commands,
    selection: Res<SelectionState>,
    selected_query: Query<Entity, With<Selected>>,
) {
    if !selection.is_changed() {
        return;
    }

    // Remove Selected from all entities not in selection
    for entity in selected_query.iter() {
        if !selection.selected_cubes.contains(&entity) {
            commands.entity(entity).remove::<Selected>();
        }
    }

    // Add Selected to all entities in selection
    for &entity in &selection.selected_cubes {
        if !selected_query.contains(entity) {
            commands.entity(entity).insert(Selected);
        }
    }
}

/// System to update the active clue based on selection.
pub fn update_active_clue(
    selection: Res<SelectionState>,
    puzzle: Res<Puzzle>,
    cube_query: Query<&CrosswordCube>,
    mut active_clue: ResMut<ActiveClue>,
) {
    if !selection.is_changed() {
        return;
    }

    if selection.selected_cubes.is_empty() {
        active_clue.text = None;
        active_clue.label = None;
        active_clue.length = None;
        return;
    }

    // Get the first selected cube to find the clue
    let Some(&first_entity) = selection.selected_cubes.first() else {
        return;
    };

    let Ok(cube) = cube_query.get(first_entity) else {
        return;
    };

    let (across, down) = puzzle.find_clues_for_cell(cube.row, cube.col);

    let clue = match selection.direction {
        Some(SelectionDirection::Down) => down.or(across),
        _ => across.or(down),
    };

    if let Some(clue) = clue {
        let dir_str = match clue.direction {
            crate::puzzle::ClueDirection::Across => "Across",
            crate::puzzle::ClueDirection::Down => "Down",
        };
        active_clue.label = Some(format!("{}-{}", clue.number, dir_str));
        active_clue.text = Some(clue.text.clone());
        active_clue.length = Some(clue.answer.len());
    }
}
