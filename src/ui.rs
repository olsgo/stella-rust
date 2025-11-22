//! UI Overlay for 3D Crossword Game
//!
//! This module handles the UI elements displayed over the 3D scene,
//! including clue display, score, and controls.

use bevy::prelude::*;

use crate::components::{ClueDisplay, ActiveClueText};
use crate::resources::{ActiveClue, PuzzleData, SelectionDirection};

/// Plugin for UI systems
pub struct GameUIPlugin;

impl Plugin for GameUIPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ClueListState>()
            .add_systems(Startup, (setup_ui, setup_clue_list_panel))
            .add_systems(Update, (
                update_clue_display,
                update_puzzle_title,
                toggle_clue_list,
                update_clue_list_highlighting,
            ));
    }
}

/// State for the clue list panel
#[derive(Resource, Default)]
pub struct ClueListState {
    /// Whether the clue list is visible
    pub is_visible: bool,
}

/// Marker for the clue list panel
#[derive(Component)]
pub struct ClueListPanel;

/// Marker for clue list items
#[derive(Component)]
pub struct ClueListItem {
    pub clue_number: usize,
    pub is_across: bool,
}

/// Marker for the toggle button
#[derive(Component)]
pub struct ClueListToggle;

/// Set up the UI layout
fn setup_ui(mut commands: Commands, puzzle: Res<PuzzleData>) {
    // Root UI container
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            ClueDisplay,
        ))
        .with_children(|parent| {
            // Top bar with puzzle title
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(60.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|parent| {
                    parent.spawn((
                        Text::new(puzzle.title.clone()),
                        TextFont {
                            font_size: 28.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.9, 0.95)),
                    ));
                });

            // Spacer to push clue bar to bottom
            parent.spawn(Node {
                flex_grow: 1.0,
                ..default()
            });

            // Bottom clue bar
            parent
                .spawn((
                    Node {
                        width: Val::Percent(90.0),
                        min_height: Val::Px(60.0),
                        padding: UiRect::all(Val::Px(15.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.1, 0.1, 0.15, 0.85)),
                    BorderRadius::all(Val::Px(10.0)),
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("Tap a letter to begin"),
                        TextFont {
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.9, 0.9, 0.95)),
                        ActiveClueText,
                    ));
                });
        });

    // Instructions overlay (top-right)
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(20.0),
            top: Val::Px(80.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                Text::new("Controls:\nClick: Select\nDrag: Select word\nType: Enter letter"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgba(0.7, 0.7, 0.75, 0.8)),
            ));
        });
}

/// Set up the clue list panel
fn setup_clue_list_panel(mut commands: Commands, puzzle: Res<PuzzleData>) {
    // Toggle button (always visible)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(10.0),
                top: Val::Px(80.0),
                width: Val::Px(36.0),
                height: Val::Px(36.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.2, 0.2, 0.25, 0.9)),
            BorderRadius::all(Val::Px(8.0)),
            Button,
            ClueListToggle,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("="),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });

    // Clue list panel (initially hidden)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(10.0),
                top: Val::Px(125.0),
                width: Val::Px(280.0),
                max_height: Val::Percent(60.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                overflow: Overflow::clip_y(),
                display: Display::None, // Hidden by default
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.15, 0.95)),
            BorderRadius::all(Val::Px(10.0)),
            ClueListPanel,
        ))
        .with_children(|parent| {
            // Across section
            parent.spawn((
                Text::new("ACROSS"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.8, 1.0)),
            ));

            parent.spawn(Node {
                height: Val::Px(8.0),
                ..default()
            });

            // Across clues
            let mut across_nums: Vec<_> = puzzle.across_clues.keys().collect();
            across_nums.sort();
            for num in across_nums {
                if let Some(clue) = puzzle.across_clues.get(num) {
                    spawn_clue_item(parent, *num, &clue.text, true);
                }
            }

            parent.spawn(Node {
                height: Val::Px(16.0),
                ..default()
            });

            // Down section
            parent.spawn((
                Text::new("DOWN"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.6, 0.8, 1.0)),
            ));

            parent.spawn(Node {
                height: Val::Px(8.0),
                ..default()
            });

            // Down clues
            let mut down_nums: Vec<_> = puzzle.down_clues.keys().collect();
            down_nums.sort();
            for num in down_nums {
                if let Some(clue) = puzzle.down_clues.get(num) {
                    spawn_clue_item(parent, *num, &clue.text, false);
                }
            }
        });
}

/// Spawn a single clue item in the list
fn spawn_clue_item(parent: &mut ChildSpawnerCommands, num: usize, text: &str, is_across: bool) {
    parent
        .spawn((
            Node {
                padding: UiRect::vertical(Val::Px(4.0)),
                ..default()
            },
            ClueListItem {
                clue_number: num,
                is_across,
            },
        ))
        .with_children(|clue_parent| {
            clue_parent.spawn((
                Text::new(format!("{}. {}", num, text)),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.85, 0.9)),
            ));
        });
}

/// Toggle clue list visibility
fn toggle_clue_list(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<ClueListToggle>)>,
    mut clue_list_state: ResMut<ClueListState>,
    mut panel_query: Query<&mut Node, With<ClueListPanel>>,
) {
    for interaction in interaction_query.iter() {
        if *interaction == Interaction::Pressed {
            clue_list_state.is_visible = !clue_list_state.is_visible;

            for mut node in panel_query.iter_mut() {
                node.display = if clue_list_state.is_visible {
                    Display::Flex
                } else {
                    Display::None
                };
            }
        }
    }
}

/// Update highlighting of clue list items based on active clue
fn update_clue_list_highlighting(
    active_clue: Res<ActiveClue>,
    mut clue_items: Query<(&ClueListItem, &Children)>,
    mut text_query: Query<&mut TextColor>,
) {
    if !active_clue.is_changed() {
        return;
    }

    for (item, children) in clue_items.iter_mut() {
        let is_active = active_clue.clue_number == Some(item.clue_number)
            && active_clue.direction.map(|d| matches!(d, SelectionDirection::Across) == item.is_across).unwrap_or(false);

        // Update text color for children
        for child in children.iter() {
            if let Ok(mut text_color) = text_query.get_mut(child) {
                text_color.0 = if is_active {
                    Color::srgb(1.0, 0.9, 0.3) // Highlighted yellow
                } else {
                    Color::srgb(0.85, 0.85, 0.9) // Normal
                };
            }
        }
    }
}

/// Update the clue display when selection changes
fn update_clue_display(
    active_clue: Res<ActiveClue>,
    mut text_query: Query<&mut Text, With<ActiveClueText>>,
) {
    if !active_clue.is_changed() {
        return;
    }

    for mut text in text_query.iter_mut() {
        if active_clue.text.is_empty() {
            text.0 = "Tap a letter to begin".to_string();
        } else {
            text.0 = active_clue.text.clone();
        }
    }
}

/// Update puzzle title display
fn update_puzzle_title(
    puzzle: Res<PuzzleData>,
    mut title_query: Query<&mut Text, Without<ActiveClueText>>,
) {
    // This could be used to update title dynamically if needed
    // For now, title is set at startup
}

/// Create the completion screen
pub fn spawn_completion_screen(commands: &mut Commands, puzzle: &PuzzleData) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Px(400.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(30.0)),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.15, 0.2)),
                    BorderRadius::all(Val::Px(15.0)),
                ))
                .with_children(|parent| {
                    // Completion title
                    parent.spawn((
                        Text::new("Puzzle Complete!"),
                        TextFont {
                            font_size: 32.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.4, 0.9, 0.4)),
                    ));

                    // Theme reveal
                    if let Some(theme) = &puzzle.theme {
                        parent.spawn(Node {
                            height: Val::Px(20.0),
                            ..default()
                        });

                        parent.spawn((
                            Text::new(format!("Theme: {}", theme)),
                            TextFont {
                                font_size: 18.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.8, 0.8, 0.85)),
                        ));
                    }
                });
        });
}

/// Build an on-screen keyboard (for touch devices)
pub fn spawn_onscreen_keyboard(commands: &mut Commands) {
    let rows = [
        vec!['Q', 'W', 'E', 'R', 'T', 'Y', 'U', 'I', 'O', 'P'],
        vec!['A', 'S', 'D', 'F', 'G', 'H', 'J', 'K', 'L'],
        vec!['Z', 'X', 'C', 'V', 'B', 'N', 'M'],
    ];

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(80.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.2, 0.2, 0.25, 0.9)),
        ))
        .with_children(|parent| {
            for row in &rows {
                parent
                    .spawn(Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::Center,
                        margin: UiRect::vertical(Val::Px(2.0)),
                        ..default()
                    })
                    .with_children(|row_parent| {
                        for &key in row {
                            spawn_keyboard_key(row_parent, key);
                        }
                    });
            }
        });
}

/// Spawn a single keyboard key button
fn spawn_keyboard_key(parent: &mut ChildSpawnerCommands, key: char) {
    parent
        .spawn((
            Node {
                width: Val::Px(32.0),
                height: Val::Px(40.0),
                margin: UiRect::all(Val::Px(2.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.35, 0.35, 0.4)),
            BorderRadius::all(Val::Px(5.0)),
            Button,
            crate::components::KeyboardButton { key },
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(key.to_string()),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}
