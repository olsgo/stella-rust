//! UI Overlay for 3D Crossword Game
//!
//! This module handles the UI elements displayed over the 3D scene,
//! including clue display, score, and controls.

use bevy::prelude::*;

use crate::components::{ClueDisplay, ActiveClueText};
use crate::resources::{ActiveClue, PuzzleData};

/// Plugin for UI systems
pub struct GameUIPlugin;

impl Plugin for GameUIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ui)
            .add_systems(Update, (
                update_clue_display,
                update_puzzle_title,
            ));
    }
}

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
