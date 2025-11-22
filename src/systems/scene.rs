//! Scene setup systems for 3D environment.

use bevy::prelude::*;
use crate::components::MainCamera;

/// Setup the 3D scene with camera and lighting.
pub fn setup_scene(mut commands: Commands) {
    // Main 3D camera with an angled view of the crossword grid
    // Position the camera above and in front of the grid, looking down at an angle
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 8.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        MainCamera,
    ));

    // Main directional light (sun-like)
    commands.spawn((
        DirectionalLight {
            color: Color::WHITE,
            illuminance: 15000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(5.0, 10.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Ambient light for softer shadows
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.9, 0.9, 1.0),
        brightness: 300.0,
        affects_lightmapped_meshes: false,
    });

    // Ground plane / board for the crossword to sit on
    // This will be added separately when we know the grid size
}

/// Spawn a ground plane beneath the crossword grid.
pub fn spawn_ground_plane(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    grid_width: f32,
    grid_height: f32,
) -> Entity {
    let padding = 2.0;
    let plane_width = grid_width + padding;
    let plane_height = grid_height + padding;

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(plane_width, plane_height))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.25, 0.2), // Dark wood-like color
            metallic: 0.0,
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.6, 0.0),
    )).id()
}
