//! Grid spawning and cube management systems.

use bevy::prelude::*;
use crate::components::{CrosswordCube, ClueSlotMember, SoftBodyState};
use crate::puzzle::{Puzzle, Cell};
use crate::rendering::{
    CubeMeshHandle, LetterTextureCache,
    setup_cube_mesh, setup_letter_textures,
    create_cube_material,
};

/// Resource to track grid layout parameters.
#[derive(Resource, Debug, Clone)]
pub struct GridLayout {
    /// Spacing between cube centers.
    pub spacing: f32,
    /// Size of each cube.
    pub cube_size: f32,
    /// Offset to center the grid.
    pub offset: Vec3,
}

impl Default for GridLayout {
    fn default() -> Self {
        Self {
            spacing: 1.2,
            cube_size: 1.0,
            offset: Vec3::ZERO,
        }
    }
}

/// Plugin for grid-related functionality.
pub struct GridPlugin;

impl Plugin for GridPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GridLayout>()
            .add_systems(Startup, (
                setup_cube_mesh,
                setup_letter_textures,
            ).chain())
            .add_systems(Startup, spawn_crossword_grid.after(setup_letter_textures));
    }
}

/// System to spawn the crossword grid based on puzzle data.
pub fn spawn_crossword_grid(
    mut commands: Commands,
    puzzle: Res<Puzzle>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cube_mesh: Res<CubeMeshHandle>,
    texture_cache: Res<LetterTextureCache>,
    mut layout: ResMut<GridLayout>,
) {
    let Some(mesh_handle) = cube_mesh.handle.clone() else {
        eprintln!("Warning: Cube mesh not initialized!");
        return;
    };

    // Calculate grid offset to center it
    let grid_width = puzzle.width as f32 * layout.spacing;
    let grid_height = puzzle.height as f32 * layout.spacing;
    layout.offset = Vec3::new(
        -(grid_width - layout.spacing) / 2.0,
        0.0,
        -(grid_height - layout.spacing) / 2.0,
    );

    // Spawn ground plane
    crate::systems::scene::spawn_ground_plane(
        &mut commands,
        &mut meshes,
        &mut materials,
        grid_width,
        grid_height,
    );

    // Spawn cubes for each letter cell
    for row in 0..puzzle.height {
        for col in 0..puzzle.width {
            if let Some(Cell::Letter(letter)) = puzzle.get_cell(row, col) {
                spawn_cube(
                    &mut commands,
                    &mut materials,
                    &mesh_handle,
                    &texture_cache,
                    &puzzle,
                    &layout,
                    row,
                    col,
                    *letter,
                );
            }
        }
    }

    #[cfg(debug_assertions)]
    eprintln!(
        "Spawned crossword grid: {}x{} with {} letter cells",
        puzzle.width,
        puzzle.height,
        count_letter_cells(&puzzle)
    );
}

/// Spawn a single cube entity.
fn spawn_cube(
    commands: &mut Commands,
    materials: &mut Assets<StandardMaterial>,
    mesh_handle: &Handle<Mesh>,
    texture_cache: &LetterTextureCache,
    puzzle: &Puzzle,
    layout: &GridLayout,
    row: usize,
    col: usize,
    letter: char,
) {
    // Get or create the texture for this letter
    let texture = texture_cache
        .textures
        .get(&letter.to_ascii_uppercase())
        .cloned()
        .or_else(|| texture_cache.blank_texture.clone())
        .unwrap_or_default();

    let material = create_cube_material(materials, texture);

    // Calculate world position
    let position = Vec3::new(
        layout.offset.x + col as f32 * layout.spacing,
        0.0,
        layout.offset.z + row as f32 * layout.spacing,
    );

    // Find which clues this cell belongs to
    let (across, down) = puzzle.find_clues_for_cell(row, col);
    let across_idx = across.map(|c| {
        puzzle.across_clues.iter().position(|x| x.number == c.number)
    }).flatten();
    let down_idx = down.map(|c| {
        puzzle.down_clues.iter().position(|x| x.number == c.number)
    }).flatten();

    commands.spawn((
        Mesh3d(mesh_handle.clone()),
        MeshMaterial3d(material),
        Transform::from_translation(position).with_scale(Vec3::splat(layout.cube_size)),
        CrosswordCube::new(row, col, letter),
        ClueSlotMember {
            across_clue_index: across_idx,
            down_clue_index: down_idx,
        },
        SoftBodyState::default(),
    ));
}

/// Count the number of letter cells in the puzzle.
fn count_letter_cells(puzzle: &Puzzle) -> usize {
    puzzle.grid.iter()
        .flat_map(|row| row.iter())
        .filter(|cell| matches!(cell, Cell::Letter(_)))
        .count()
}

/// Get the world position for a grid cell.
pub fn grid_to_world(row: usize, col: usize, layout: &GridLayout) -> Vec3 {
    Vec3::new(
        layout.offset.x + col as f32 * layout.spacing,
        0.0,
        layout.offset.z + row as f32 * layout.spacing,
    )
}

/// Find the nearest grid cell for a world position.
pub fn world_to_grid(position: Vec3, layout: &GridLayout) -> Option<(usize, usize)> {
    let local_x = position.x - layout.offset.x;
    let local_z = position.z - layout.offset.z;

    let col = (local_x / layout.spacing + 0.5).floor() as i32;
    let row = (local_z / layout.spacing + 0.5).floor() as i32;

    if col >= 0 && row >= 0 {
        Some((row as usize, col as usize))
    } else {
        None
    }
}
