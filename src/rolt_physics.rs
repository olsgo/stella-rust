//! Rolt/Jolt Physics Integration for 3D Crossword Game
//!
//! This module provides integration with the Jolt physics engine via Rolt
//! for more realistic soft-body simulation.

use bevy::prelude::*;
use rolt::{PhysicsSystem, BodyId, BodyCreationSettings, ShapeSettings, EMotionType};
use std::collections::HashMap;

use crate::components::{LetterCube, SoftBodyState};

/// Plugin for Rolt physics integration
pub struct RoltPhysicsPlugin;

impl Plugin for RoltPhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<JoltWorld>()
            .add_systems(Startup, initialize_physics_world)
            .add_systems(Update, (
                sync_physics_to_transforms,
                apply_physics_impulses,
            ).chain());
    }
}

/// Jolt physics world resource
#[derive(Resource)]
pub struct JoltWorld {
    /// The Jolt physics system
    pub physics_system: Option<PhysicsSystem>,
    /// Mapping from entity to Jolt body ID
    pub body_map: HashMap<Entity, BodyId>,
    /// Physics configuration
    pub config: JoltConfig,
}

impl Default for JoltWorld {
    fn default() -> Self {
        Self {
            physics_system: None,
            body_map: HashMap::new(),
            config: JoltConfig::default(),
        }
    }
}

/// Jolt physics configuration
#[derive(Debug, Clone)]
pub struct JoltConfig {
    /// Gravity vector (zero for floating cubes)
    pub gravity: Vec3,
    /// Maximum number of bodies
    pub max_bodies: u32,
    /// Number of body mutexes
    pub num_body_mutexes: u32,
    /// Maximum body pairs
    pub max_body_pairs: u32,
    /// Maximum contact constraints
    pub max_contact_constraints: u32,
    /// Collision steps per update
    pub collision_steps: i32,
}

impl Default for JoltConfig {
    fn default() -> Self {
        Self {
            gravity: Vec3::ZERO, // No gravity - cubes float
            max_bodies: 1024,
            num_body_mutexes: 0,
            max_body_pairs: 1024,
            max_contact_constraints: 1024,
            collision_steps: 1,
        }
    }
}

/// Initialize the Jolt physics world
fn initialize_physics_world(mut jolt_world: ResMut<JoltWorld>) {
    // Initialize the Jolt physics system
    match PhysicsSystem::new(
        jolt_world.config.max_bodies,
        jolt_world.config.num_body_mutexes,
        jolt_world.config.max_body_pairs,
        jolt_world.config.max_contact_constraints,
    ) {
        Ok(physics_system) => {
            jolt_world.physics_system = Some(physics_system);
            println!("Jolt physics system initialized successfully");
        }
        Err(e) => {
            eprintln!("Failed to initialize Jolt physics: {:?}", e);
        }
    }
}

/// Sync physics simulation to entity transforms
fn sync_physics_to_transforms(
    time: Res<Time>,
    mut jolt_world: ResMut<JoltWorld>,
    mut query: Query<(Entity, &mut Transform, &mut SoftBodyState), With<LetterCube>>,
) {
    let Some(ref mut physics) = jolt_world.physics_system else {
        return;
    };

    let dt = time.delta_secs().min(0.05);

    // Step the physics simulation
    if let Err(e) = physics.update(dt, jolt_world.config.collision_steps) {
        eprintln!("Physics update error: {:?}", e);
        return;
    }

    // Sync transforms from physics bodies
    for (entity, mut transform, mut soft_body) in query.iter_mut() {
        if let Some(&body_id) = jolt_world.body_map.get(&entity) {
            // Get position and rotation from Jolt
            if let Ok((pos, rot)) = physics.get_body_transform(body_id) {
                // Apply small oscillation based on soft-body state
                let wobble = if soft_body.is_pressed {
                    Vec3::new(
                        (time.elapsed_secs() * 20.0).sin() * 0.01,
                        -0.05,
                        (time.elapsed_secs() * 20.0).cos() * 0.01,
                    )
                } else {
                    // Damped return to rest
                    let avg_deform: Vec3 = if !soft_body.deformation.is_empty() {
                        soft_body.deformation.iter().copied().sum::<Vec3>()
                            / soft_body.deformation.len() as f32
                    } else {
                        Vec3::ZERO
                    };
                    avg_deform * 0.5
                };

                transform.translation = Vec3::new(pos.x, pos.y, pos.z) + wobble;
                transform.rotation = Quat::from_xyzw(rot.x, rot.y, rot.z, rot.w);
            }
        }
    }
}

/// Apply impulses from user input to physics bodies
fn apply_physics_impulses(
    jolt_world: ResMut<JoltWorld>,
    query: Query<(Entity, &SoftBodyState), (With<LetterCube>, Changed<SoftBodyState>)>,
) {
    let Some(ref physics) = jolt_world.physics_system else {
        return;
    };

    for (entity, soft_body) in query.iter() {
        if let Some(&body_id) = jolt_world.body_map.get(&entity) {
            if soft_body.is_pressed {
                if let Some(press_point) = soft_body.press_point {
                    // Apply downward impulse at press point
                    let impulse = Vec3::new(0.0, -0.5, 0.0);
                    let _ = physics.apply_impulse(body_id, impulse, press_point);
                }
            }
        }
    }
}

/// Create a physics body for a cube entity
#[allow(dead_code)]
pub fn create_cube_body(
    jolt_world: &mut JoltWorld,
    entity: Entity,
    position: Vec3,
    half_extent: f32,
) -> Option<BodyId> {
    let physics = jolt_world.physics_system.as_mut()?;

    // Create box shape
    let shape_settings = ShapeSettings::create_box(Vec3::splat(half_extent));
    let shape = shape_settings.create().ok()?;

    // Create body settings
    let body_settings = BodyCreationSettings::new(
        shape,
        position,
        Quat::IDENTITY,
        EMotionType::Dynamic,
        0, // Object layer
    );

    // Create the body
    let body_id = physics.create_body(body_settings).ok()?;

    // Store mapping
    jolt_world.body_map.insert(entity, body_id);

    Some(body_id)
}

/// Remove a physics body
#[allow(dead_code)]
pub fn remove_cube_body(jolt_world: &mut JoltWorld, entity: Entity) {
    if let Some(body_id) = jolt_world.body_map.remove(&entity) {
        if let Some(ref mut physics) = jolt_world.physics_system {
            let _ = physics.destroy_body(body_id);
        }
    }
}

/// Apply a force to a cube's physics body
#[allow(dead_code)]
pub fn apply_force_to_cube(
    jolt_world: &JoltWorld,
    entity: Entity,
    force: Vec3,
    point: Vec3,
) {
    if let Some(ref physics) = jolt_world.physics_system {
        if let Some(&body_id) = jolt_world.body_map.get(&entity) {
            let _ = physics.apply_force(body_id, force, point);
        }
    }
}
