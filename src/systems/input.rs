//! Input handling systems for touch/mouse interaction.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::components::{
    MainCamera, CrosswordCube, Hovered, SoftBodyState,
};
use crate::physics::{PhysicsConfig, apply_press_impulse, release_press};

/// Resource tracking the current pointer state.
#[derive(Resource, Default, Debug)]
pub struct PointerState {
    /// Current screen position of the pointer.
    pub position: Option<Vec2>,
    /// Whether the primary button is pressed.
    pub pressed: bool,
    /// The entity currently under the pointer (if any).
    pub hovered_entity: Option<Entity>,
    /// World position of the last raycast hit.
    pub hit_position: Option<Vec3>,
}

/// Plugin for input handling.
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PointerState>()
            .add_systems(Update, (
                update_pointer_position,
                raycast_to_cubes,
                handle_hover_state,
                handle_press_physics,
            ).chain());
    }
}

/// System to track pointer (mouse/touch) position.
pub fn update_pointer_position(
    mut pointer: ResMut<PointerState>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
) {
    let Ok(window) = window_query.single() else {
        return;
    };

    // Handle mouse input
    if let Some(cursor_pos) = window.cursor_position() {
        pointer.position = Some(cursor_pos);
    }

    // Handle touch input (override mouse if touch is active)
    if let Some(touch) = touches.iter().next() {
        pointer.position = Some(touch.position());
        pointer.pressed = true;
    } else {
        pointer.pressed = mouse_button.pressed(MouseButton::Left);
    }
}

/// System to raycast from the camera to find cubes under the pointer.
pub fn raycast_to_cubes(
    mut pointer: ResMut<PointerState>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    cube_query: Query<(Entity, &GlobalTransform), With<CrosswordCube>>,
) {
    let Some(screen_pos) = pointer.position else {
        pointer.hovered_entity = None;
        pointer.hit_position = None;
        return;
    };

    let Ok(_window) = window_query.single() else {
        return;
    };

    let Ok((camera, camera_transform)) = camera_query.single() else {
        return;
    };

    // Convert screen position to ray
    let Ok(ray) = camera.viewport_to_world(camera_transform, screen_pos) else {
        return;
    };

    // Simple sphere-based intersection test for each cube
    // (More accurate would be actual mesh intersection, but this is fast)
    let cube_radius = 0.6; // Approximate cube as sphere for hit testing
    let mut closest_hit: Option<(Entity, f32, Vec3)> = None;

    for (entity, transform) in cube_query.iter() {
        let cube_center = transform.translation();

        // Ray-sphere intersection
        if let Some((t, hit_point)) = ray_sphere_intersection(
            ray.origin,
            ray.direction.as_vec3(),
            cube_center,
            cube_radius,
        ) {
            if closest_hit.map(|(_, d, _)| t < d).unwrap_or(true) {
                closest_hit = Some((entity, t, hit_point));
            }
        }
    }

    if let Some((entity, _, hit_point)) = closest_hit {
        pointer.hovered_entity = Some(entity);
        pointer.hit_position = Some(hit_point);
    } else {
        pointer.hovered_entity = None;
        pointer.hit_position = None;
    }
}

/// Ray-sphere intersection test.
/// Returns (t, hit_point) if intersection occurs.
fn ray_sphere_intersection(
    ray_origin: Vec3,
    ray_dir: Vec3,
    sphere_center: Vec3,
    sphere_radius: f32,
) -> Option<(f32, Vec3)> {
    let oc = ray_origin - sphere_center;
    let a = ray_dir.dot(ray_dir);
    let b = 2.0 * oc.dot(ray_dir);
    let c = oc.dot(oc) - sphere_radius * sphere_radius;
    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return None;
    }

    let t = (-b - discriminant.sqrt()) / (2.0 * a);
    if t > 0.0 {
        let hit_point = ray_origin + ray_dir * t;
        Some((t, hit_point))
    } else {
        None
    }
}

/// System to manage hover state on cubes.
pub fn handle_hover_state(
    mut commands: Commands,
    pointer: Res<PointerState>,
    hovered_query: Query<Entity, With<Hovered>>,
) {
    // Remove Hovered from all entities that no longer have it
    for entity in hovered_query.iter() {
        if pointer.hovered_entity != Some(entity) {
            commands.entity(entity).remove::<Hovered>();
        }
    }

    // Add Hovered to current entity
    if let Some(entity) = pointer.hovered_entity {
        if !hovered_query.contains(entity) {
            commands.entity(entity).insert(Hovered);
        }
    }
}

/// System to apply physics when cubes are pressed.
pub fn handle_press_physics(
    pointer: Res<PointerState>,
    config: Res<PhysicsConfig>,
    mut query: Query<(Entity, &mut SoftBodyState), With<CrosswordCube>>,
    mut prev_pressed: Local<bool>,
) {
    let just_pressed = pointer.pressed && !*prev_pressed;
    let just_released = !pointer.pressed && *prev_pressed;
    *prev_pressed = pointer.pressed;

    for (entity, mut state) in query.iter_mut() {
        let is_hovered = pointer.hovered_entity == Some(entity);

        if is_hovered && just_pressed {
            // Apply press impulse
            apply_press_impulse(&mut state, &config);
        } else if is_hovered && pointer.pressed {
            // Keep pressed
            state.target = config.max_deformation;
        } else if just_released || !pointer.pressed {
            // Release - let spring back
            if state.target != 0.0 {
                release_press(&mut state);
            }
        }
    }
}
