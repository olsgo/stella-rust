//! Game Logic for 3D Crossword Game
//!
//! This module handles puzzle state, win conditions, and game flow.

use bevy::prelude::*;

use crate::components::{LetterCube, GameCamera, SoftBodyState, CubeVisuals};
use crate::resources::{GameState, PuzzleData, GridSettings, CubeAssets};
use crate::mesh::get_mesh_positions;
use crate::textures::{generate_all_letter_textures, LetterTextureConfig};
use crate::physics::{initialize_soft_body_state, apply_celebration_bounce};
use crate::audio::{PlaySoundEvent, SoundEffect};
use crate::rounded_box::RoundedBox;

/// Plugin for game logic systems
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<PuzzleData>()
            .init_resource::<GridSettings>()
            .init_resource::<CubeAssets>()
            .init_resource::<CompletedWords>()
            .add_message::<WordCompletedEvent>()
            .add_systems(Startup, (
                setup_scene,
                setup_cube_assets,
            ).chain())
            .add_systems(Startup, spawn_crossword_grid.after(setup_cube_assets))
            .add_systems(Startup, start_game.after(spawn_crossword_grid))
            .add_systems(Update, (
                check_word_completion,
                handle_word_celebration,
                check_puzzle_completion,
                animate_correct_letters,
                animate_celebration_particles,
            ).chain().run_if(in_state(GameState::Playing)));
    }
}

/// Resource to track completed words
#[derive(Resource, Default)]
pub struct CompletedWords {
    pub across: Vec<usize>,
    pub down: Vec<usize>,
}

/// Event fired when a word is completed
#[derive(Event, Message)]
pub struct WordCompletedEvent {
    pub word: String,
    pub is_across: bool,
    pub clue_number: usize,
}

/// Marker component for celebration particles
#[derive(Component)]
pub struct CelebrationParticle {
    pub lifetime: f32,
    pub velocity: Vec3,
}

/// Start the game after initialization
fn start_game(mut game_state: ResMut<NextState<GameState>>) {
    game_state.set(GameState::Playing);
}

/// Set up the 3D scene with camera and lighting
fn setup_scene(mut commands: Commands) {
    // Camera positioned to view the grid from above at an angle
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 8.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
        GameCamera,
    ));

    // Main directional light (sun-like)
    commands.spawn((
        DirectionalLight {
            illuminance: 15000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.7, 0.3, 0.0)),
    ));

    // Ambient light for softer shadows
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.9, 0.9, 1.0),
        brightness: 300.0,
        ..default()
    });

    // Ground plane / board
    commands.spawn((
        Mesh3d(Handle::default()), // Will be set up properly
        Transform::from_xyz(0.0, -0.6, 0.0),
    ));
}

/// Set up cube mesh and texture assets
fn setup_cube_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cube_assets: ResMut<CubeAssets>,
) {
    // Generate rounded cube mesh using vendored bevy_mod_rounded_box
    let cube_mesh = RoundedBox::cube(1.0, 0.12)
        .mesh()
        .with_uv()
        .subdivisions(6)
        .build();
    cube_assets.cube_mesh = Some(meshes.add(cube_mesh));

    // Generate letter textures
    let texture_config = LetterTextureConfig::default();
    cube_assets.letter_textures = generate_all_letter_textures(&mut images, &texture_config);

    // Create base material
    let base_material = StandardMaterial {
        base_color: Color::srgb(0.95, 0.95, 0.90),
        perceptual_roughness: 0.6,
        metallic: 0.0,
        ..default()
    };
    cube_assets.base_material = Some(materials.add(base_material));

    // Create selected material
    let selected_material = StandardMaterial {
        base_color: Color::srgb(0.4, 0.6, 0.9),
        perceptual_roughness: 0.5,
        metallic: 0.1,
        ..default()
    };
    cube_assets.selected_material = Some(materials.add(selected_material));

    // Create hover material
    let hover_material = StandardMaterial {
        base_color: Color::srgb(0.8, 0.85, 0.95),
        perceptual_roughness: 0.55,
        metallic: 0.05,
        ..default()
    };
    cube_assets.hover_material = Some(materials.add(hover_material));
}

/// Spawn the crossword grid with letter cubes
fn spawn_crossword_grid(
    mut commands: Commands,
    puzzle: Res<PuzzleData>,
    grid_settings: Res<GridSettings>,
    cube_assets: Res<CubeAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(cube_mesh_handle) = &cube_assets.cube_mesh else {
        eprintln!("Cube mesh not ready!");
        return;
    };

    // Get mesh positions for soft-body initialization
    let mesh_positions = if let Some(mesh) = meshes.get(cube_mesh_handle) {
        get_mesh_positions(mesh)
    } else {
        Vec::new()
    };

    for row in 0..puzzle.height {
        for col in 0..puzzle.width {
            if let Some(solution_letter) = puzzle.get_letter(row, col) {
                // Calculate world position
                let position = grid_settings.grid_to_world(row, col, puzzle.width, puzzle.height);

                // Get letter texture
                let letter_texture = cube_assets
                    .letter_textures
                    .get(&solution_letter)
                    .or_else(|| cube_assets.letter_textures.get(&' '))
                    .cloned();

                // Create material with letter texture
                let material = StandardMaterial {
                    base_color: Color::srgb(0.95, 0.95, 0.90),
                    base_color_texture: letter_texture,
                    perceptual_roughness: 0.6,
                    metallic: 0.0,
                    ..default()
                };
                let material_handle = materials.add(material);

                // Initialize soft body state
                let soft_body = initialize_soft_body_state(&mesh_positions);

                // Spawn the cube entity
                commands.spawn((
                    Mesh3d(cube_mesh_handle.clone()),
                    MeshMaterial3d(material_handle),
                    Transform::from_translation(position),
                    LetterCube::with_letter(solution_letter, (row, col), solution_letter), // Show letters for demo
                    soft_body,
                    CubeVisuals::default(),
                ));
            }
            // Black cells are simply not spawned (empty space)
        }
    }

    // Spawn a ground plane for visual reference
    let ground_mesh = meshes.add(Plane3d::new(Vec3::Y, Vec2::splat(10.0)));
    let ground_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.35, 0.4),
        perceptual_roughness: 0.9,
        metallic: 0.0,
        ..default()
    });

    commands.spawn((
        Mesh3d(ground_mesh),
        MeshMaterial3d(ground_material),
        Transform::from_xyz(0.0, -0.55, 0.0),
    ));
}

/// Check if the puzzle is complete
fn check_puzzle_completion(
    mut commands: Commands,
    cube_query: Query<&LetterCube>,
    mut game_state: ResMut<NextState<GameState>>,
    current_state: Res<State<GameState>>,
    puzzle: Res<PuzzleData>,
) {
    if *current_state.get() != GameState::Playing {
        return;
    }

    let all_correct = cube_query.iter().all(|cube| cube.is_correct);

    if all_correct && !cube_query.is_empty() {
        println!("Puzzle completed!");
        game_state.set(GameState::Completed);

        // Spawn the completion screen
        crate::ui::spawn_completion_screen(&mut commands, &puzzle);
    }
}

/// Animate correctly filled letters with a subtle bounce
fn animate_correct_letters(
    time: Res<Time>,
    mut query: Query<(&LetterCube, &mut Transform)>,
) {
    let t = time.elapsed_secs();

    for (cube, mut transform) in query.iter_mut() {
        if cube.is_correct {
            // Subtle floating animation for correct letters
            let offset = (t * 2.0 + (cube.grid_pos.0 + cube.grid_pos.1) as f32 * 0.5).sin() * 0.02;
            transform.translation.y = offset;
        }
    }
}

/// Check if any words have been completed
fn check_word_completion(
    puzzle: Res<PuzzleData>,
    cube_query: Query<&LetterCube>,
    mut completed_words: ResMut<CompletedWords>,
    mut word_events: MessageWriter<WordCompletedEvent>,
    grid_settings: Res<GridSettings>,
) {
    // Build a map of grid positions to cube letters
    let mut grid_letters: std::collections::HashMap<(usize, usize), Option<char>> =
        std::collections::HashMap::new();

    for cube in cube_query.iter() {
        grid_letters.insert(cube.grid_pos, cube.letter);
    }

    // Check across clues
    for (num, clue) in &puzzle.across_clues {
        if completed_words.across.contains(num) {
            continue; // Already completed
        }

        let mut word_complete = true;
        for (i, expected_char) in clue.answer.chars().enumerate() {
            let pos = (clue.start_row, clue.start_col + i);
            if let Some(&letter) = grid_letters.get(&pos) {
                if letter != Some(expected_char) {
                    word_complete = false;
                    break;
                }
            } else {
                word_complete = false;
                break;
            }
        }

        if word_complete {
            completed_words.across.push(*num);
            word_events.write(WordCompletedEvent {
                word: clue.answer.clone(),
                is_across: true,
                clue_number: *num,
            });
        }
    }

    // Check down clues
    for (num, clue) in &puzzle.down_clues {
        if completed_words.down.contains(num) {
            continue; // Already completed
        }

        let mut word_complete = true;
        for (i, expected_char) in clue.answer.chars().enumerate() {
            let pos = (clue.start_row + i, clue.start_col);
            if let Some(&letter) = grid_letters.get(&pos) {
                if letter != Some(expected_char) {
                    word_complete = false;
                    break;
                }
            } else {
                word_complete = false;
                break;
            }
        }

        if word_complete {
            completed_words.down.push(*num);
            word_events.write(WordCompletedEvent {
                word: clue.answer.clone(),
                is_across: false,
                clue_number: *num,
            });
        }
    }
}

/// Handle word completion celebrations
fn handle_word_celebration(
    mut commands: Commands,
    mut word_events: MessageReader<WordCompletedEvent>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sound_events: MessageWriter<PlaySoundEvent>,
    cube_query: Query<(Entity, &LetterCube, &Transform, &mut SoftBodyState)>,
    puzzle: Res<PuzzleData>,
) {
    for event in word_events.read() {
        println!("Word completed: {} ({}-{})", event.word, event.clue_number,
            if event.is_across { "Across" } else { "Down" });

        // Play celebration sound
        sound_events.write(PlaySoundEvent::new(SoundEffect::WordComplete));

        // Find the clue to get positions
        let clue = if event.is_across {
            puzzle.across_clues.get(&event.clue_number)
        } else {
            puzzle.down_clues.get(&event.clue_number)
        };

        if let Some(clue) = clue {
            // Apply celebration bounce to all cubes in the word
            for (entity, cube, transform, _) in cube_query.iter() {
                let in_word = if event.is_across {
                    cube.grid_pos.0 == clue.start_row
                        && cube.grid_pos.1 >= clue.start_col
                        && cube.grid_pos.1 < clue.start_col + clue.answer.len()
                } else {
                    cube.grid_pos.1 == clue.start_col
                        && cube.grid_pos.0 >= clue.start_row
                        && cube.grid_pos.0 < clue.start_row + clue.answer.len()
                };

                if in_word {
                    // Spawn celebration particles around the cube
                    let center = transform.translation;
                    spawn_celebration_particles(&mut commands, &mut meshes, &mut materials, center);
                }
            }
        }
    }
}

/// Spawn celebration particles at a position
fn spawn_celebration_particles(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    center: Vec3,
) {
    let particle_mesh = meshes.add(Sphere::new(0.05));

    // Spawn 8 particles in a burst
    for i in 0..8 {
        let angle = (i as f32 / 8.0) * std::f32::consts::TAU;
        let velocity = Vec3::new(
            angle.cos() * 2.0,
            3.0 + (i as f32 * 0.2),
            angle.sin() * 2.0,
        );

        let color = match i % 4 {
            0 => Color::srgb(1.0, 0.8, 0.2),  // Gold
            1 => Color::srgb(0.2, 0.8, 1.0),  // Blue
            2 => Color::srgb(1.0, 0.4, 0.6),  // Pink
            _ => Color::srgb(0.4, 1.0, 0.6),  // Green
        };

        let particle_material = materials.add(StandardMaterial {
            base_color: color,
            emissive: LinearRgba::from(color),
            ..default()
        });

        commands.spawn((
            Mesh3d(particle_mesh.clone()),
            MeshMaterial3d(particle_material),
            Transform::from_translation(center),
            CelebrationParticle {
                lifetime: 1.5,
                velocity,
            },
        ));
    }
}

/// Animate celebration particles
fn animate_celebration_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Transform, &mut CelebrationParticle)>,
) {
    let dt = time.delta_secs();

    for (entity, mut transform, mut particle) in query.iter_mut() {
        particle.lifetime -= dt;

        if particle.lifetime <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }

        // Apply gravity and velocity
        particle.velocity.y -= 9.8 * dt;
        transform.translation += particle.velocity * dt;

        // Fade out by scaling down
        let scale = (particle.lifetime / 1.5).clamp(0.0, 1.0);
        transform.scale = Vec3::splat(scale);
    }
}

/// Reset the puzzle to initial state
pub fn reset_puzzle(
    mut commands: Commands,
    mut cube_query: Query<(Entity, &mut LetterCube, &mut SoftBodyState)>,
    mut game_state: ResMut<NextState<GameState>>,
    mut completed_words: ResMut<CompletedWords>,
) {
    for (entity, mut cube, mut soft_body) in cube_query.iter_mut() {
        cube.letter = None;
        cube.is_correct = false;

        // Reset soft body state
        soft_body.deformation.fill(Vec3::ZERO);
        soft_body.velocities.fill(Vec3::ZERO);
        soft_body.is_pressed = false;
        soft_body.press_point = None;
    }

    // Reset completed words tracking
    completed_words.across.clear();
    completed_words.down.clear();

    game_state.set(GameState::Playing);
}
