//! Game Logic for 3D Crossword Game
//!
//! This module handles puzzle state, win conditions, and game flow.

use bevy::prelude::*;

use crate::components::{LetterCube, GameCamera, SoftBodyState, CubeVisuals};
use crate::resources::{GameState, PuzzleData, GridSettings, CubeAssets};
use crate::mesh::{generate_simple_rounded_cube, get_mesh_positions};
use crate::textures::{generate_all_letter_textures, LetterTextureConfig};
use crate::physics::initialize_soft_body_state;

/// Plugin for game logic systems
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<PuzzleData>()
            .init_resource::<GridSettings>()
            .init_resource::<CubeAssets>()
            .add_systems(Startup, (
                setup_scene,
                setup_cube_assets,
            ).chain())
            .add_systems(Startup, spawn_crossword_grid.after(setup_cube_assets))
            .add_systems(Startup, start_game.after(spawn_crossword_grid))
            .add_systems(Update, (
                check_puzzle_completion,
                animate_correct_letters,
            ).run_if(in_state(GameState::Playing)));
    }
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
    // Generate rounded cube mesh
    let cube_mesh = generate_simple_rounded_cube(1.0, 0.12);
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

/// Reset the puzzle to initial state
pub fn reset_puzzle(
    mut commands: Commands,
    mut cube_query: Query<(Entity, &mut LetterCube, &mut SoftBodyState)>,
    mut game_state: ResMut<NextState<GameState>>,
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

    game_state.set(GameState::Playing);
}
