//! Procedural Mesh Generation for 3D Crossword Game
//!
//! This module handles generation of rounded cube meshes with proper UVs for letter textures.
//!
//! ## Future Improvements
//! When updated for Bevy 0.17+, consider using these crates instead:
//! - `bevy_mod_rounded_box` (<https://github.com/komadori/bevy_mod_rounded_box>) - High quality rounded boxes
//! - `bevy_more_shapes` (<https://crates.io/crates/bevy_more_shapes>) - Additional shape primitives
//!
//! As of this writing, these crates only support up to Bevy 0.16.x.

use bevy::prelude::*;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::asset::RenderAssetUsages;

/// Configuration for rounded cube generation
#[derive(Debug, Clone)]
pub struct RoundedCubeConfig {
    /// Size of the cube (edge length)
    pub size: f32,
    /// Radius of the rounded corners (as fraction of size, 0.0-0.5)
    pub corner_radius: f32,
    /// Number of segments for the rounded corners
    pub corner_segments: u32,
    /// Number of subdivisions per face (for soft-body deformation)
    pub face_subdivisions: u32,
}

impl Default for RoundedCubeConfig {
    fn default() -> Self {
        Self {
            size: 1.0,
            corner_radius: 0.1,
            corner_segments: 4,
            face_subdivisions: 4,
        }
    }
}

/// Generate a rounded cube mesh
pub fn generate_rounded_cube(config: &RoundedCubeConfig) -> Mesh {
    let half_size = config.size / 2.0;
    let radius = (config.corner_radius * config.size).min(half_size * 0.9);
    let inner_size = half_size - radius;

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Generate the 6 faces of the cube with rounded edges
    // Face order: +Y (top), -Y (bottom), +X (right), -X (left), +Z (front), -Z (back)

    // For simplicity, we'll generate a beveled cube by creating the main faces
    // and chamfered edges between them

    let subs = config.face_subdivisions.max(1);

    // Generate each face with subdivisions
    generate_face(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        Vec3::Y,          // normal
        Vec3::X,          // right
        Vec3::NEG_Z,      // up (in face space)
        half_size,
        inner_size,
        radius,
        subs,
        config.corner_segments,
        true, // This is the top face - primary letter display
    );

    generate_face(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        Vec3::NEG_Y,
        Vec3::X,
        Vec3::Z,
        half_size,
        inner_size,
        radius,
        subs,
        config.corner_segments,
        false,
    );

    generate_face(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        Vec3::X,
        Vec3::NEG_Z,
        Vec3::Y,
        half_size,
        inner_size,
        radius,
        subs,
        config.corner_segments,
        false,
    );

    generate_face(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        Vec3::NEG_X,
        Vec3::Z,
        Vec3::Y,
        half_size,
        inner_size,
        radius,
        subs,
        config.corner_segments,
        false,
    );

    generate_face(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        Vec3::Z,
        Vec3::X,
        Vec3::Y,
        half_size,
        inner_size,
        radius,
        subs,
        config.corner_segments,
        false,
    );

    generate_face(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        Vec3::NEG_Z,
        Vec3::NEG_X,
        Vec3::Y,
        half_size,
        inner_size,
        radius,
        subs,
        config.corner_segments,
        false,
    );

    // Generate edge chamfers
    generate_all_edges(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        half_size,
        inner_size,
        radius,
        config.corner_segments,
    );

    // Generate corner pieces
    generate_all_corners(
        &mut positions,
        &mut normals,
        &mut uvs,
        &mut indices,
        half_size,
        inner_size,
        radius,
        config.corner_segments,
    );

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));

    mesh
}

/// Generate a single face of the rounded cube
fn generate_face(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    normal: Vec3,
    right: Vec3,
    up: Vec3,
    half_size: f32,
    inner_size: f32,
    _radius: f32,
    subdivisions: u32,
    _corner_segments: u32,
    is_letter_face: bool,
) {
    let base_index = positions.len() as u32;

    // Generate a subdivided quad for the inner (flat) part of the face
    let step = (inner_size * 2.0) / subdivisions as f32;

    for j in 0..=subdivisions {
        for i in 0..=subdivisions {
            let u = i as f32 / subdivisions as f32;
            let v = j as f32 / subdivisions as f32;

            let local_x = -inner_size + i as f32 * step;
            let local_y = -inner_size + j as f32 * step;

            let pos = normal * half_size + right * local_x + up * local_y;

            positions.push([pos.x, pos.y, pos.z]);
            normals.push([normal.x, normal.y, normal.z]);

            // UV mapping - letter face gets full texture, others get a small portion
            if is_letter_face {
                uvs.push([u, 1.0 - v]);
            } else {
                // Non-letter faces use a neutral UV region
                uvs.push([0.5, 0.5]);
            }
        }
    }

    // Generate indices for the subdivided quad
    for j in 0..subdivisions {
        for i in 0..subdivisions {
            let row = subdivisions + 1;
            let tl = base_index + j * row + i;
            let tr = base_index + j * row + i + 1;
            let bl = base_index + (j + 1) * row + i;
            let br = base_index + (j + 1) * row + i + 1;

            indices.push(tl);
            indices.push(bl);
            indices.push(tr);

            indices.push(tr);
            indices.push(bl);
            indices.push(br);
        }
    }
}

/// Generate all 12 edges of the rounded cube
fn generate_all_edges(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    half_size: f32,
    inner_size: f32,
    radius: f32,
    segments: u32,
) {
    // Edge definitions: (start_normal, end_normal, edge_direction)
    let edges = [
        // Top edges
        (Vec3::Y, Vec3::X, Vec3::NEG_Z),
        (Vec3::Y, Vec3::NEG_X, Vec3::NEG_Z),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::Y, Vec3::NEG_Z, Vec3::X),
        // Bottom edges
        (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        (Vec3::NEG_Y, Vec3::NEG_X, Vec3::Z),
        (Vec3::NEG_Y, Vec3::Z, Vec3::NEG_X),
        (Vec3::NEG_Y, Vec3::NEG_Z, Vec3::NEG_X),
        // Vertical edges
        (Vec3::X, Vec3::Z, Vec3::Y),
        (Vec3::X, Vec3::NEG_Z, Vec3::Y),
        (Vec3::NEG_X, Vec3::Z, Vec3::Y),
        (Vec3::NEG_X, Vec3::NEG_Z, Vec3::Y),
    ];

    for &(n1, n2, dir) in &edges {
        generate_edge(
            positions,
            normals,
            uvs,
            indices,
            n1,
            n2,
            dir,
            half_size,
            inner_size,
            radius,
            segments,
        );
    }
}

/// Generate a single edge chamfer
fn generate_edge(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    normal1: Vec3,
    normal2: Vec3,
    edge_dir: Vec3,
    half_size: f32,
    inner_size: f32,
    radius: f32,
    segments: u32,
) {
    let base_index = positions.len() as u32;

    // Edge center position
    let edge_center = (normal1 + normal2).normalize() * (half_size - radius) * std::f32::consts::SQRT_2;

    // Generate arc vertices along the edge
    for s in 0..=segments {
        let t = s as f32 / segments as f32;
        let angle = t * std::f32::consts::FRAC_PI_2;

        let arc_normal = (normal1 * angle.cos() + normal2 * angle.sin()).normalize();
        let offset = arc_normal * radius;

        // Two positions along the edge direction
        for &edge_t in &[-inner_size, inner_size] {
            let center = normal1 * (half_size - radius) + normal2 * (half_size - radius) + edge_dir * edge_t;
            let pos = center + offset;

            positions.push([pos.x, pos.y, pos.z]);
            normals.push([arc_normal.x, arc_normal.y, arc_normal.z]);
            uvs.push([0.5, 0.5]); // Neutral UV for edges
        }
    }

    // Generate triangles
    for s in 0..segments {
        let row = 2;
        let i0 = base_index + s * row;
        let i1 = base_index + s * row + 1;
        let i2 = base_index + (s + 1) * row;
        let i3 = base_index + (s + 1) * row + 1;

        indices.push(i0);
        indices.push(i2);
        indices.push(i1);

        indices.push(i1);
        indices.push(i2);
        indices.push(i3);
    }
}

/// Generate all 8 corners of the rounded cube
fn generate_all_corners(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    half_size: f32,
    inner_size: f32,
    radius: f32,
    segments: u32,
) {
    // Corner definitions: (x_sign, y_sign, z_sign)
    let corners = [
        (1.0, 1.0, 1.0),
        (1.0, 1.0, -1.0),
        (1.0, -1.0, 1.0),
        (1.0, -1.0, -1.0),
        (-1.0, 1.0, 1.0),
        (-1.0, 1.0, -1.0),
        (-1.0, -1.0, 1.0),
        (-1.0, -1.0, -1.0),
    ];

    for &(sx, sy, sz) in &corners {
        generate_corner(
            positions,
            normals,
            uvs,
            indices,
            Vec3::new(sx, sy, sz),
            half_size,
            inner_size,
            radius,
            segments,
        );
    }
}

/// Generate a single corner sphere segment
fn generate_corner(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    indices: &mut Vec<u32>,
    signs: Vec3,
    half_size: f32,
    _inner_size: f32,
    radius: f32,
    segments: u32,
) {
    let base_index = positions.len() as u32;

    // Corner center (where the sphere is centered)
    let corner_center = Vec3::new(
        signs.x * (half_size - radius),
        signs.y * (half_size - radius),
        signs.z * (half_size - radius),
    );

    // Generate sphere octant vertices
    let segs = segments.max(2);

    for j in 0..=segs {
        for i in 0..=segs {
            let u = i as f32 / segs as f32;
            let v = j as f32 / segs as f32;

            // Spherical coordinates for the octant
            let theta = u * std::f32::consts::FRAC_PI_2; // 0 to 90 degrees
            let phi = v * std::f32::consts::FRAC_PI_2;   // 0 to 90 degrees

            // Normal direction in the octant
            let nx = signs.x * theta.sin() * phi.cos();
            let ny = signs.y * phi.sin();
            let nz = signs.z * theta.cos() * phi.cos();

            let normal = Vec3::new(nx, ny, nz).normalize();
            let pos = corner_center + normal * radius;

            positions.push([pos.x, pos.y, pos.z]);
            normals.push([normal.x, normal.y, normal.z]);
            uvs.push([0.5, 0.5]); // Neutral UV for corners
        }
    }

    // Generate triangles
    for j in 0..segs {
        for i in 0..segs {
            let row = segs + 1;
            let tl = base_index + j * row + i;
            let tr = base_index + j * row + i + 1;
            let bl = base_index + (j + 1) * row + i;
            let br = base_index + (j + 1) * row + i + 1;

            // Winding order depends on which octant we're in
            if signs.x * signs.y * signs.z > 0.0 {
                indices.push(tl);
                indices.push(tr);
                indices.push(bl);

                indices.push(tr);
                indices.push(br);
                indices.push(bl);
            } else {
                indices.push(tl);
                indices.push(bl);
                indices.push(tr);

                indices.push(tr);
                indices.push(bl);
                indices.push(br);
            }
        }
    }
}

/// Generate a simple rounded cube (less detailed, for performance)
pub fn generate_simple_rounded_cube(size: f32, radius_fraction: f32) -> Mesh {
    let config = RoundedCubeConfig {
        size,
        corner_radius: radius_fraction,
        corner_segments: 3,
        face_subdivisions: 2,
    };
    generate_rounded_cube(&config)
}

/// Get vertex positions from a mesh (for soft-body physics initialization)
pub fn get_mesh_positions(mesh: &Mesh) -> Vec<Vec3> {
    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|attr| {
            if let VertexAttributeValues::Float32x3(positions) = attr {
                Some(
                    positions
                        .iter()
                        .map(|p| Vec3::new(p[0], p[1], p[2]))
                        .collect(),
                )
            } else {
                None
            }
        })
        .unwrap_or_default()
}
