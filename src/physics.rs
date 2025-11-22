//! Physics System for Soft-Body Cube Simulation
//!
//! This module handles the soft-body physics for the bouncy letter cubes.
//! It provides a simplified mass-spring simulation that creates the "Play-Doh" feel.

use bevy::prelude::*;
use crate::components::SoftBodyState;
use crate::resources::PhysicsSettings;

/// Plugin for physics systems
pub struct SoftBodyPhysicsPlugin;

impl Plugin for SoftBodyPhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PhysicsSettings>()
            .add_systems(Update, (
                update_soft_body_physics,
                apply_deformation_to_transform,
            ).chain());
    }
}

/// System to update soft-body physics simulation
pub fn update_soft_body_physics(
    time: Res<Time>,
    settings: Res<PhysicsSettings>,
    mut query: Query<&mut SoftBodyState>,
) {
    let dt = time.delta_secs().min(0.05); // Cap delta to prevent instability

    for mut soft_body in query.iter_mut() {
        if soft_body.rest_positions.is_empty() {
            continue;
        }

        let num_vertices = soft_body.rest_positions.len();

        // Initialize velocities if needed
        if soft_body.velocities.len() != num_vertices {
            soft_body.velocities = vec![Vec3::ZERO; num_vertices];
        }
        if soft_body.deformation.len() != num_vertices {
            soft_body.deformation = vec![Vec3::ZERO; num_vertices];
        }

        // Read state we need
        let is_pressed = soft_body.is_pressed;
        let press_point = soft_body.press_point;

        // Collect updates first, then apply them
        let mut velocity_updates = Vec::with_capacity(num_vertices);
        let mut deformation_updates = Vec::with_capacity(num_vertices);

        for i in 0..num_vertices {
            let rest_pos = soft_body.rest_positions[i];
            let current_offset = soft_body.deformation[i];
            let velocity = soft_body.velocities[i];

            // Spring force: F = -k * x (Hooke's law)
            let spring_force = -settings.stiffness * current_offset;

            // Damping force: F = -c * v
            let damping_force = -settings.damping * velocity;

            // Total force and acceleration
            let total_force = spring_force + damping_force;
            let mut acceleration = total_force / settings.mass;

            // Apply press force if being pressed
            if is_pressed {
                if let Some(point) = press_point {
                    // Calculate distance from press point to this vertex
                    let vertex_pos = rest_pos + current_offset;
                    let distance = (vertex_pos - point).length();

                    // Apply force that falls off with distance
                    let falloff = (-distance * 2.0).exp();
                    let press_direction = Vec3::NEG_Y; // Press downward
                    acceleration += press_direction * settings.press_force * falloff;
                }
            }

            // Calculate new velocity
            let new_velocity = velocity + acceleration * dt;
            velocity_updates.push(new_velocity);

            // Calculate new deformation
            let mut new_deformation = current_offset + new_velocity * dt;

            // Clamp deformation to maximum
            let deform_length = new_deformation.length();
            if deform_length > settings.max_deformation {
                new_deformation = new_deformation.normalize() * settings.max_deformation;
            }
            deformation_updates.push(new_deformation);
        }

        // Apply all updates
        for i in 0..num_vertices {
            soft_body.velocities[i] = velocity_updates[i];
            soft_body.deformation[i] = deformation_updates[i];

            // Dampen velocity if we hit the deformation limit
            if soft_body.deformation[i].length() >= settings.max_deformation * 0.99 {
                soft_body.velocities[i] *= 0.5;
            }
        }
    }
}

/// System to apply deformation to the visible transform
/// This creates a simple "squish" effect on the cube
pub fn apply_deformation_to_transform(
    mut query: Query<(&SoftBodyState, &mut Transform)>,
) {
    for (soft_body, mut transform) in query.iter_mut() {
        if soft_body.deformation.is_empty() {
            continue;
        }

        // Calculate average deformation to apply as scale/translation adjustment
        let avg_deformation: Vec3 = soft_body.deformation.iter().copied().sum::<Vec3>()
            / soft_body.deformation.len() as f32;

        // Apply a subtle scale effect based on vertical deformation
        // When pressed down, the cube should bulge horizontally
        let vertical_deform = avg_deformation.y;
        let horizontal_bulge = (-vertical_deform * 0.5).clamp(-0.1, 0.1);

        // Calculate new scale (subtle effect)
        let scale_y = 1.0 + vertical_deform * 0.3;
        let scale_xz = 1.0 + horizontal_bulge;

        transform.scale = Vec3::new(
            scale_xz.clamp(0.9, 1.1),
            scale_y.clamp(0.85, 1.05),
            scale_xz.clamp(0.9, 1.1),
        );

        // Also apply a small translation offset
        transform.translation.y = avg_deformation.y * 0.2;
    }
}

/// Initialize soft body state for a cube
pub fn initialize_soft_body_state(mesh_positions: &[Vec3]) -> SoftBodyState {
    SoftBodyState {
        rest_positions: mesh_positions.to_vec(),
        deformation: vec![Vec3::ZERO; mesh_positions.len()],
        velocities: vec![Vec3::ZERO; mesh_positions.len()],
        is_pressed: false,
        press_point: None,
    }
}

/// Apply a press impulse to a soft body at a given point
pub fn apply_press_impulse(soft_body: &mut SoftBodyState, press_point: Vec3, force: f32) {
    soft_body.is_pressed = true;
    soft_body.press_point = Some(press_point);

    // Apply initial impulse to nearby vertices
    for i in 0..soft_body.rest_positions.len() {
        let vertex_pos = soft_body.rest_positions[i] + soft_body.deformation[i];
        let distance = (vertex_pos - press_point).length();
        let falloff = (-distance * 3.0).exp();

        // Apply downward impulse
        soft_body.velocities[i] += Vec3::NEG_Y * force * falloff;
    }
}

/// Release press from a soft body
pub fn release_press(soft_body: &mut SoftBodyState) {
    soft_body.is_pressed = false;
    soft_body.press_point = None;
}

/// Check if the soft body has settled (velocities near zero)
#[allow(dead_code)]
pub fn is_settled(soft_body: &SoftBodyState, threshold: f32) -> bool {
    soft_body.velocities.iter().all(|v| v.length() < threshold)
        && soft_body.deformation.iter().all(|d| d.length() < threshold)
}

/// Apply a "pop" animation to celebrate correct letter
pub fn apply_celebration_bounce(soft_body: &mut SoftBodyState, strength: f32) {
    for velocity in soft_body.velocities.iter_mut() {
        *velocity += Vec3::Y * strength;
    }
}
