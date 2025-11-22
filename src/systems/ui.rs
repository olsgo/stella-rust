//! UI overlay systems for clue display and HUD.

use bevy::prelude::*;
use crate::components::{ActiveClue, ClueDisplayText, ClueLabelText};
use crate::puzzle::Puzzle;

/// Plugin for UI functionality.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ui)
            .add_systems(Update, (
                update_clue_display,
                update_clue_label,
            ));
    }
}

/// Setup the UI overlay.
pub fn setup_ui(mut commands: Commands, puzzle: Res<Puzzle>) {
    // Root UI container
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        },
    )).with_children(|parent| {
        // Top bar with title and clue
        parent.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(16.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
        )).with_children(|bar| {
            // Puzzle title
            bar.spawn((
                Text::new(puzzle.title.clone()),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // Clue label (e.g., "1-Across")
            bar.spawn((
                Text::new("Tap a letter to begin"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.9, 1.0)),
                Node {
                    margin: UiRect::top(Val::Px(8.0)),
                    ..default()
                },
                ClueLabelText,
            ));

            // Clue text
            bar.spawn((
                Text::new(""),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.9)),
                Node {
                    margin: UiRect::top(Val::Px(4.0)),
                    max_width: Val::Px(600.0),
                    ..default()
                },
                ClueDisplayText,
            ));
        });

        // Bottom bar with instructions
        parent.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(12.0)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
        )).with_children(|bar| {
            bar.spawn((
                Text::new("Tap or drag to select letters"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
            ));
        });
    });
}

/// System to update the clue label display.
pub fn update_clue_label(
    active_clue: Res<ActiveClue>,
    mut query: Query<&mut Text, With<ClueLabelText>>,
) {
    if !active_clue.is_changed() {
        return;
    }

    for mut text in query.iter_mut() {
        if let Some(ref label) = active_clue.label {
            let length_str = active_clue.length
                .map(|l| format!(" ({})", l))
                .unwrap_or_default();
            text.0 = format!("{}{}", label, length_str);
        } else {
            text.0 = "Tap a letter to begin".to_string();
        }
    }
}

/// System to update the clue text display.
pub fn update_clue_display(
    active_clue: Res<ActiveClue>,
    mut query: Query<&mut Text, With<ClueDisplayText>>,
) {
    if !active_clue.is_changed() {
        return;
    }

    for mut text in query.iter_mut() {
        if let Some(ref clue_text) = active_clue.text {
            text.0 = clue_text.clone();
        } else {
            text.0 = String::new();
        }
    }
}
