//! Rounded cube mesh generation.
//!
//! Procedurally generates a cube mesh with rounded/beveled edges
//! for a soft, tactile appearance.

use bevy::prelude::*;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::asset::RenderAssetUsages;

/// Resource holding the shared cube mesh handle.
#[derive(Resource, Default)]
pub struct CubeMeshHandle {
    pub handle: Option<Handle<Mesh>>,
}

/// Parameters for rounded cube generation.
#[derive(Debug, Clone)]
pub struct RoundedCubeParams {
    /// Size of the cube (edge length).
    pub size: f32,
    /// Radius of the rounded corners/edges.
    pub corner_radius: f32,
    /// Number of segments for the rounded portions.
    pub corner_segments: u32,
}

impl Default for RoundedCubeParams {
    fn default() -> Self {
        Self {
            size: 1.0,
            corner_radius: 0.15,
            corner_segments: 4,
        }
    }
}

/// Generates a rounded cube mesh with beveled edges.
///
/// The cube is centered at the origin with faces aligned to the axes.
/// UVs are set up such that each face can display a portion of a texture.
pub fn generate_rounded_cube(params: &RoundedCubeParams) -> Mesh {
    let half_size = params.size / 2.0;
    let radius = params.corner_radius.min(half_size * 0.5);
    let inner_half = half_size - radius;
    let segments = params.corner_segments.max(1);

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Generate 6 faces with rounded corners
    // For simplicity, we'll create a subdivided face for each side
    // with corners that curve inward to create the rounded effect

    let faces = [
        // (normal, right, up) - defines orientation of each face
        (Vec3::Z, Vec3::X, Vec3::Y),   // Front (+Z)
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y), // Back (-Z)
        (Vec3::X, Vec3::NEG_Z, Vec3::Y), // Right (+X)
        (Vec3::NEG_X, Vec3::Z, Vec3::Y), // Left (-X)
        (Vec3::Y, Vec3::X, Vec3::NEG_Z), // Top (+Y)
        (Vec3::NEG_Y, Vec3::X, Vec3::Z), // Bottom (-Y)
    ];

    let subdivisions = (segments * 2 + 1) as usize;

    for (face_idx, (normal, right, up)) in faces.iter().enumerate() {
        let base_vertex = positions.len() as u32;

        // Generate vertices for this face
        for j in 0..=subdivisions {
            for i in 0..=subdivisions {
                let u = i as f32 / subdivisions as f32;
                let v = j as f32 / subdivisions as f32;

                // Map u, v to position on the face
                let local_x = (u - 0.5) * 2.0 * half_size;
                let local_y = (v - 0.5) * 2.0 * half_size;

                // Calculate the actual position with rounding
                let (pos_x, norm_x) = round_coordinate(local_x, inner_half, radius);
                let (pos_y, norm_y) = round_coordinate(local_y, inner_half, radius);

                // The face is at distance half_size from center along normal
                // But we need to account for the rounding at edges
                let edge_factor = calculate_edge_factor(pos_x, pos_y, inner_half, radius, half_size);

                let pos = *normal * edge_factor
                    + *right * pos_x
                    + *up * pos_y;

                // Calculate smoothed normal for rounded edges
                let mut n = *normal;
                if pos_x.abs() > inner_half {
                    n += *right * norm_x * 0.5;
                }
                if pos_y.abs() > inner_half {
                    n += *up * norm_y * 0.5;
                }
                n = n.normalize();

                positions.push(pos.to_array());
                normals.push(n.to_array());

                // UVs: Top face gets special UV mapping for the letter
                // Other faces get simpler UVs
                if face_idx == 4 {
                    // Top face - letter goes here
                    uvs.push([u, 1.0 - v]);
                } else {
                    // Other faces - solid color region
                    uvs.push([u * 0.1, v * 0.1]);
                }
            }
        }

        // Generate indices for this face
        let verts_per_row = (subdivisions + 1) as u32;
        for j in 0..subdivisions as u32 {
            for i in 0..subdivisions as u32 {
                let v0 = base_vertex + j * verts_per_row + i;
                let v1 = base_vertex + j * verts_per_row + i + 1;
                let v2 = base_vertex + (j + 1) * verts_per_row + i + 1;
                let v3 = base_vertex + (j + 1) * verts_per_row + i;

                // Two triangles per quad
                indices.extend_from_slice(&[v0, v1, v2]);
                indices.extend_from_slice(&[v0, v2, v3]);
            }
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));

    mesh
}

/// Round a coordinate near the edges.
fn round_coordinate(coord: f32, inner: f32, radius: f32) -> (f32, f32) {
    if coord.abs() <= inner {
        (coord, 0.0)
    } else {
        let sign = coord.signum();
        let excess = coord.abs() - inner;
        let t = (excess / radius).min(1.0);
        let angle = t * std::f32::consts::FRAC_PI_2;
        let rounded = inner + radius * angle.sin();
        (sign * rounded, sign * angle.cos())
    }
}

/// Calculate the edge factor for the face position.
fn calculate_edge_factor(x: f32, y: f32, inner: f32, radius: f32, half_size: f32) -> f32 {
    let x_excess = (x.abs() - inner).max(0.0);
    let y_excess = (y.abs() - inner).max(0.0);

    if x_excess == 0.0 && y_excess == 0.0 {
        half_size
    } else {
        let tx = (x_excess / radius).min(1.0);
        let ty = (y_excess / radius).min(1.0);
        let ax = tx * std::f32::consts::FRAC_PI_2;
        let ay = ty * std::f32::consts::FRAC_PI_2;

        // Blend based on corner vs edge
        let fx = ax.cos();
        let fy = ay.cos();
        inner + radius * (fx * fy).sqrt()
    }
}

/// Create the shared rounded cube mesh and store it in the resource.
pub fn setup_cube_mesh(
    mut meshes: ResMut<Assets<Mesh>>,
    mut cube_mesh: ResMut<CubeMeshHandle>,
) {
    let params = RoundedCubeParams::default();
    let mesh = generate_rounded_cube(&params);
    cube_mesh.handle = Some(meshes.add(mesh));
}
