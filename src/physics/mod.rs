//! Physics integration using Rolt (Jolt Physics).
//!
//! This module handles soft-body physics simulation for the bouncy cubes.
//! Due to the complexity of true soft-body physics, we implement a spring-based
//! deformation system that gives the appearance of soft, squishy cubes.

use bevy::prelude::*;
use crate::components::SoftBodyState;

/// Physics configuration parameters.
#[derive(Resource, Debug, Clone)]
pub struct PhysicsConfig {
    /// Spring stiffness for returning to original shape.
    pub stiffness: f32,
    /// Damping factor to prevent endless oscillation.
    pub damping: f32,
    /// Maximum deformation amount.
    pub max_deformation: f32,
    /// Speed of deformation when pressed.
    pub press_speed: f32,
}

impl Default for PhysicsConfig {
    fn default() -> Self {
        Self {
            stiffness: 150.0,
            damping: 8.0,
            max_deformation: 0.15,
            press_speed: 2.0,
        }
    }
}

/// Plugin for physics-related functionality.
pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PhysicsConfig>()
            .add_systems(Update, (
                update_soft_body_physics,
                apply_soft_body_transforms,
            ).chain());
    }
}

/// System to update soft-body physics simulation.
///
/// Uses a spring-damper model to animate deformation:
/// - When target != 0, cube deforms towards target
/// - When target == 0, cube springs back to original shape
pub fn update_soft_body_physics(
    time: Res<Time>,
    config: Res<PhysicsConfig>,
    mut query: Query<&mut SoftBodyState>,
) {
    let dt = time.delta_secs();

    for mut state in query.iter_mut() {
        // Spring-damper equation: F = -k*x - c*v
        // where x = displacement from target, v = velocity
        let displacement = state.deformation - state.target;
        let spring_force = -config.stiffness * displacement;
        let damping_force = -config.damping * state.velocity;
        let acceleration = spring_force + damping_force;

        // Update velocity and position
        state.velocity += acceleration * dt;
        state.deformation += state.velocity * dt;

        // Clamp deformation to valid range
        state.deformation = state.deformation.clamp(-config.max_deformation, config.max_deformation);

        // If close to target and velocity is small, snap to target
        if (state.deformation - state.target).abs() < 0.001 && state.velocity.abs() < 0.01 {
            state.deformation = state.target;
            state.velocity = 0.0;
        }
    }
}

/// System to apply soft-body deformation to cube transforms.
///
/// Deformation is visualized as a slight scale change:
/// - Pressing causes the cube to squish (compress in Y, expand in X/Z)
pub fn apply_soft_body_transforms(
    mut query: Query<(&SoftBodyState, &mut Transform)>,
) {
    for (state, mut transform) in query.iter_mut() {
        // Apply squish effect: compress vertically, expand horizontally
        let squish = 1.0 - state.deformation;
        let expand = 1.0 + state.deformation * 0.5;

        transform.scale = Vec3::new(expand, squish, expand);
    }
}

/// Apply an impulse to a soft body (e.g., when clicked).
pub fn apply_press_impulse(state: &mut SoftBodyState, config: &PhysicsConfig) {
    state.target = config.max_deformation;
    state.velocity = config.press_speed;
}

/// Release a soft body to spring back to original shape.
pub fn release_press(state: &mut SoftBodyState) {
    state.target = 0.0;
}

// Note: Full Rolt/Jolt soft-body integration would go here.
// For now, we use the simplified spring-based system above.
// When Rolt's soft-body features are more mature, this can be extended
// to use actual physics simulation with vertex deformation.

/// Initialize Rolt physics world (placeholder for future full integration).
#[allow(dead_code)]
pub fn init_rolt_physics() {
    // Future: Initialize Jolt physics system
    // let physics_system = rolt::PhysicsSystem::new(...);
    // Configure collision groups, layers, etc.
    //
    // For soft bodies, we would:
    // 1. Create a SoftBodySharedSettings with the cube mesh vertices
    // 2. Create SoftBodyCreationSettings for each cube
    // 3. Add soft bodies to the physics system
    // 4. Each frame, step the physics and retrieve deformed vertex positions
}
