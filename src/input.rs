//! Input Handling for 3D Crossword Game
//!
//! This module handles touch/mouse input, raycasting to cubes, and selection logic.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::input::touch::{TouchPhase, TouchInput};

use crate::components::{LetterCube, Selected, Hovered, InSelectionPath, SoftBodyState, GameCamera};
use crate::resources::{SelectionState, SelectionDirection, ActiveClue, PuzzleData};
use crate::physics::{apply_press_impulse, release_press};
use crate::audio::{PlaySoundEvent, SoundEffect};

/// Plugin for input handling systems
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectionState>()
            .init_resource::<ActiveClue>()
            .init_resource::<TouchState>()
            .add_systems(Update, (
                handle_touch_input,
                handle_cube_hover,
                handle_cube_click,
                handle_drag_selection,
                handle_keyboard_input,
                update_selection_visuals,
            ).chain());
    }
}

/// Touch input state resource
#[derive(Resource, Default)]
pub struct TouchState {
    /// Active touch ID if any
    pub active_touch: Option<u64>,
    /// Current touch position
    pub touch_position: Option<Vec2>,
    /// Whether touch is currently pressed
    pub is_touching: bool,
    /// Previous touch position for drag detection
    pub previous_position: Option<Vec2>,
}

/// System to handle touch input and convert to unified input state
pub fn handle_touch_input(
    mut touch_events: MessageReader<TouchInput>,
    mut touch_state: ResMut<TouchState>,
) {
    for event in touch_events.read() {
        match event.phase {
            TouchPhase::Started => {
                // Only track first touch
                if touch_state.active_touch.is_none() {
                    touch_state.active_touch = Some(event.id);
                    touch_state.touch_position = Some(event.position);
                    touch_state.is_touching = true;
                    touch_state.previous_position = None;
                }
            }
            TouchPhase::Moved => {
                if touch_state.active_touch == Some(event.id) {
                    touch_state.previous_position = touch_state.touch_position;
                    touch_state.touch_position = Some(event.position);
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                if touch_state.active_touch == Some(event.id) {
                    touch_state.active_touch = None;
                    touch_state.touch_position = None;
                    touch_state.is_touching = false;
                    touch_state.previous_position = None;
                }
            }
        }
    }
}

/// System to handle hovering over cubes
pub fn handle_cube_hover(
    mut commands: Commands,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    cube_query: Query<(Entity, &Transform, &LetterCube), Without<Hovered>>,
    hovered_query: Query<Entity, With<Hovered>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
) {
    // Don't update hover while dragging
    if mouse_buttons.pressed(MouseButton::Left) {
        return;
    }

    let Ok(window) = windows.single() else { return };
    let Some(cursor_pos) = window.cursor_position() else { return };
    let Ok((camera, camera_transform)) = camera_query.single() else { return };

    // Remove hover from all currently hovered cubes
    for entity in hovered_query.iter() {
        commands.entity(entity).remove::<Hovered>();
    }

    // Raycast to find hovered cube
    if let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_pos) {
        let mut closest_entity: Option<(Entity, f32)> = None;

        for (entity, transform, _cube) in cube_query.iter() {
            // Simple sphere intersection for cube (approximation)
            let sphere_radius = 0.6; // Slightly larger than half cube size
            if let Some(distance) = ray_sphere_intersection(
                ray.origin,
                *ray.direction,
                transform.translation,
                sphere_radius,
            ) {
                if closest_entity.map(|(_, d)| distance < d).unwrap_or(true) {
                    closest_entity = Some((entity, distance));
                }
            }
        }

        if let Some((entity, _)) = closest_entity {
            commands.entity(entity).insert(Hovered);
        }
    }
}

/// System to handle clicking on cubes (supports both mouse and touch)
pub fn handle_cube_click(
    mut commands: Commands,
    mut selection_state: ResMut<SelectionState>,
    mut active_clue: ResMut<ActiveClue>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    touch_state: Res<TouchState>,
    puzzle: Res<PuzzleData>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    cube_query: Query<(Entity, &Transform, &LetterCube)>,
    selected_query: Query<Entity, With<Selected>>,
    mut soft_body_query: Query<&mut SoftBodyState>,
    mut sound_events: MessageWriter<PlaySoundEvent>,
) {
    // Check for new press (mouse or touch)
    let just_pressed = mouse_buttons.just_pressed(MouseButton::Left)
        || (touch_state.is_touching && touch_state.previous_position.is_none());

    // Check for release (mouse or touch)
    let just_released = mouse_buttons.just_released(MouseButton::Left)
        || (!touch_state.is_touching && selection_state.is_dragging);

    // Get input position (prefer touch over mouse)
    let input_position = if touch_state.is_touching {
        touch_state.touch_position
    } else {
        windows.single().ok().and_then(|w| w.cursor_position())
    };

    if just_pressed {
        // Clear previous selection
        for entity in selected_query.iter() {
            commands.entity(entity).remove::<Selected>();
        }

        // Find cube at input position
        if let (Some(pos), Ok((camera, camera_transform))) = (input_position, camera_query.single()) {
            if let Ok(ray) = camera.viewport_to_world(camera_transform, pos) {
                let mut closest: Option<(Entity, f32, &LetterCube)> = None;

                for (entity, transform, cube) in cube_query.iter() {
                    if let Some(distance) = ray_sphere_intersection(
                        ray.origin,
                        *ray.direction,
                        transform.translation,
                        0.6,
                    ) {
                        if closest.map(|(_, d, _)| distance < d).unwrap_or(true) {
                            closest = Some((entity, distance, cube));
                        }
                    }
                }

                if let Some((entity, _, cube)) = closest {
                    commands.entity(entity).insert(Selected);
                    selection_state.start_selection(entity, cube.grid_pos);

                    // Apply press impulse for tactile feedback
                    if let Ok(mut soft_body) = soft_body_query.get_mut(entity) {
                        apply_press_impulse(&mut soft_body, Vec3::ZERO, 1.5);
                    }

                    // Play press sound
                    sound_events.write(PlaySoundEvent::new(SoundEffect::CubePress));

                    // Update active clue based on selected cube
                    update_active_clue(&puzzle, cube, &mut active_clue);
                } else {
                    selection_state.clear();
                    active_clue.clue_number = None;
                    active_clue.direction = None;
                    active_clue.text.clear();
                }
            }
        }
    }

    if just_released {
        selection_state.is_dragging = false;

        // Release press on all cubes in selection
        for entity in &selection_state.selection_path {
            if let Ok(mut soft_body) = soft_body_query.get_mut(*entity) {
                release_press(&mut soft_body);
            }
        }
    }
}

/// System to handle drag selection across multiple cubes (supports touch)
pub fn handle_drag_selection(
    mut commands: Commands,
    mut selection_state: ResMut<SelectionState>,
    touch_state: Res<TouchState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    cube_query: Query<(Entity, &Transform, &LetterCube)>,
    mut soft_body_query: Query<&mut SoftBodyState>,
    mut sound_events: MessageWriter<PlaySoundEvent>,
) {
    if !selection_state.is_dragging {
        return;
    }

    // Get input position (prefer touch over mouse)
    let input_position = if touch_state.is_touching {
        touch_state.touch_position
    } else {
        windows.single().ok().and_then(|w| w.cursor_position())
    };

    let Some(cursor_pos) = input_position else { return };
    let Ok((camera, camera_transform)) = camera_query.single() else { return };

    // Raycast to find current cube under cursor
    if let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_pos) {
        let mut closest: Option<(Entity, f32, (usize, usize))> = None;

        for (entity, transform, cube) in cube_query.iter() {
            let sphere_radius = 0.6;
            if let Some(distance) = ray_sphere_intersection(
                ray.origin,
                *ray.direction,
                transform.translation,
                sphere_radius,
            ) {
                if closest.map(|(_, d, _)| distance < d).unwrap_or(true) {
                    closest = Some((entity, distance, cube.grid_pos));
                }
            }
        }

        if let Some((entity, _, grid_pos)) = closest {
            // Check if this is a new cube not in selection path
            if !selection_state.selection_path.contains(&entity) {
                // Determine if we should add this cube to selection
                if let Some(start_pos) = selection_state.drag_start {
                    let should_add = if selection_state.direction.is_none() {
                        // First movement - determine direction
                        if grid_pos.0 == start_pos.0 && grid_pos.1 != start_pos.1 {
                            selection_state.direction = Some(SelectionDirection::Across);
                            true
                        } else if grid_pos.1 == start_pos.1 && grid_pos.0 != start_pos.0 {
                            selection_state.direction = Some(SelectionDirection::Down);
                            true
                        } else {
                            false // Diagonal or same position - ignore
                        }
                    } else {
                        // Check if movement is in the established direction
                        match selection_state.direction {
                            Some(SelectionDirection::Across) => grid_pos.0 == start_pos.0,
                            Some(SelectionDirection::Down) => grid_pos.1 == start_pos.1,
                            None => false,
                        }
                    };

                    if should_add {
                        let order = selection_state.selection_path.len();
                        selection_state.selection_path.push(entity);
                        commands.entity(entity).insert(InSelectionPath { order });
                        commands.entity(entity).insert(Selected);

                        // Apply press impulse
                        if let Ok(mut soft_body) = soft_body_query.get_mut(entity) {
                            apply_press_impulse(&mut soft_body, Vec3::ZERO, 1.2);
                        }

                        // Play selection sound
                        sound_events.write(PlaySoundEvent::new(SoundEffect::CubeSelect));
                    }
                }
            }
        }
    }
}

/// System to handle keyboard input for typing letters
pub fn handle_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    selection_state: Res<SelectionState>,
    mut cube_query: Query<(&mut LetterCube, &mut SoftBodyState)>,
    puzzle: Res<PuzzleData>,
    mut sound_events: MessageWriter<PlaySoundEvent>,
) {
    // Only process if we have a selection
    if selection_state.selection_path.is_empty() {
        return;
    }

    // Get the first selected cube for input
    let Some(&first_entity) = selection_state.selection_path.first() else { return };

    // Map key codes to letters
    let letter = get_pressed_letter(&keyboard);
    if let Some(letter) = letter {
        if let Ok((mut cube, mut soft_body)) = cube_query.get_mut(first_entity) {
            cube.letter = Some(letter);
            cube.is_correct = cube.check_answer();

            // Small bounce for feedback
            if cube.is_correct {
                crate::physics::apply_celebration_bounce(&mut soft_body, 2.0);
                sound_events.write(PlaySoundEvent::new(SoundEffect::LetterCorrect));
            } else {
                sound_events.write(PlaySoundEvent::new(SoundEffect::CubeBounce));
            }
        }
    }

    // Handle backspace
    if keyboard.just_pressed(KeyCode::Backspace) {
        if let Ok((mut cube, _)) = cube_query.get_mut(first_entity) {
            cube.letter = None;
            cube.is_correct = false;
        }
    }
}

/// System to update visual appearance based on selection state
pub fn update_selection_visuals(
    mut materials: ResMut<Assets<StandardMaterial>>,
    cube_query: Query<(&LetterCube, &MeshMaterial3d<StandardMaterial>, Option<&Selected>, Option<&Hovered>)>,
) {
    for (cube, material_handle, selected, hovered) in cube_query.iter() {
        if let Some(material) = materials.get_mut(&material_handle.0) {
            let base_color = if cube.is_correct {
                Color::srgb(0.5, 0.85, 0.5) // Green for correct
            } else if selected.is_some() {
                Color::srgb(0.4, 0.6, 0.9) // Blue for selected
            } else if hovered.is_some() {
                Color::srgb(0.8, 0.85, 0.95) // Light blue for hover
            } else {
                Color::srgb(0.95, 0.95, 0.90) // Default off-white
            };

            material.base_color = base_color;
        }
    }
}

/// Helper function for ray-sphere intersection
fn ray_sphere_intersection(
    ray_origin: Vec3,
    ray_direction: Vec3,
    sphere_center: Vec3,
    sphere_radius: f32,
) -> Option<f32> {
    let oc = ray_origin - sphere_center;
    let a = ray_direction.dot(ray_direction);
    let b = 2.0 * oc.dot(ray_direction);
    let c = oc.dot(oc) - sphere_radius * sphere_radius;
    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        None
    } else {
        let t = (-b - discriminant.sqrt()) / (2.0 * a);
        if t > 0.0 {
            Some(t)
        } else {
            let t = (-b + discriminant.sqrt()) / (2.0 * a);
            if t > 0.0 { Some(t) } else { None }
        }
    }
}

/// Update the active clue based on selected cube
fn update_active_clue(puzzle: &PuzzleData, cube: &LetterCube, active_clue: &mut ActiveClue) {
    // Find the clue for this cube's position
    // Prefer across clue first, then down
    for (num, clue) in &puzzle.across_clues {
        if cube.grid_pos.0 == clue.start_row
            && cube.grid_pos.1 >= clue.start_col
            && cube.grid_pos.1 < clue.start_col + clue.answer.len()
        {
            active_clue.clue_number = Some(*num);
            active_clue.direction = Some(SelectionDirection::Across);
            active_clue.text = format!("{}-Across: {}", num, clue.text);
            return;
        }
    }

    for (num, clue) in &puzzle.down_clues {
        if cube.grid_pos.1 == clue.start_col
            && cube.grid_pos.0 >= clue.start_row
            && cube.grid_pos.0 < clue.start_row + clue.answer.len()
        {
            active_clue.clue_number = Some(*num);
            active_clue.direction = Some(SelectionDirection::Down);
            active_clue.text = format!("{}-Down: {}", num, clue.text);
            return;
        }
    }
}

/// Get the letter from pressed keys
fn get_pressed_letter(keyboard: &ButtonInput<KeyCode>) -> Option<char> {
    let key_map = [
        (KeyCode::KeyA, 'A'),
        (KeyCode::KeyB, 'B'),
        (KeyCode::KeyC, 'C'),
        (KeyCode::KeyD, 'D'),
        (KeyCode::KeyE, 'E'),
        (KeyCode::KeyF, 'F'),
        (KeyCode::KeyG, 'G'),
        (KeyCode::KeyH, 'H'),
        (KeyCode::KeyI, 'I'),
        (KeyCode::KeyJ, 'J'),
        (KeyCode::KeyK, 'K'),
        (KeyCode::KeyL, 'L'),
        (KeyCode::KeyM, 'M'),
        (KeyCode::KeyN, 'N'),
        (KeyCode::KeyO, 'O'),
        (KeyCode::KeyP, 'P'),
        (KeyCode::KeyQ, 'Q'),
        (KeyCode::KeyR, 'R'),
        (KeyCode::KeyS, 'S'),
        (KeyCode::KeyT, 'T'),
        (KeyCode::KeyU, 'U'),
        (KeyCode::KeyV, 'V'),
        (KeyCode::KeyW, 'W'),
        (KeyCode::KeyX, 'X'),
        (KeyCode::KeyY, 'Y'),
        (KeyCode::KeyZ, 'Z'),
    ];

    for (key, letter) in key_map {
        if keyboard.just_pressed(key) {
            return Some(letter);
        }
    }
    None
}
