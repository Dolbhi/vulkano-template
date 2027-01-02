use std::sync::{Arc, RwLock};

use cgmath::{InnerSpace, Vector2, Vector3, Zero};
use legion::system;

use crate::{
    game_objects::{
        transform::{TransformID, TransformSystem},
        Camera,
    },
    input::InputState,
    physics::{ColliderSystem, RigidBody},
};

const WALKER_MAX_GROUND_SEP: f32 = 0.2;
const PLAYER_WALK_VEL: f32 = 6.0;

/// Attempt to move at target_vel relative to the ground
pub struct Walker {
    pub target_vel: Vector2<f32>,
    pub max_friction: f32,
    pub rel_feet_pos: Vector3<f32>,
    pub instance_impulse: Vector3<f32>,
}

/// Walker entity will be player controlled
pub struct PlayerWalkerController;

#[system(for_each)]
pub fn update_walker(
    transform_id: &TransformID,
    walker: &mut Walker,
    rigid_body: &mut Arc<RwLock<RigidBody>>,
    #[resource] transforms: &mut TransformSystem,
    #[resource] colliders: &ColliderSystem,
) {
    let model = transforms
        .get_global_model(transform_id)
        .expect("Cannot find transform associated with walker");
    let rb_rotation = transforms.get_global_rotation(transform_id).unwrap();

    let mut rb_guard = rigid_body.write().unwrap();
    rb_guard.apply_impulse_rel([0., 0., 0.].into(), walker.instance_impulse, rb_rotation);
    walker.instance_impulse = Vector3::zero();

    if let Some((_, coll)) = colliders.raycast(
        transforms,
        (model * walker.rel_feet_pos.extend(1.)).truncate(),
        -model.y.truncate(), // only checks down
        WALKER_MAX_GROUND_SEP,
    ) {
        let ground_vel = if let Some(ground_rb) = coll.get_rigidbody() {
            ground_rb.read().unwrap().velocity
        } else {
            [0., 0., 0.].into()
        };

        // cannot move inf mass
        if rb_guard.inv_mass < f32::EPSILON {
            return;
        }

        let hori_rel_vel = {
            let dv = rb_guard.velocity - ground_vel;
            Vector2::new(dv.x, dv.z)
        };

        let target_impulse = (walker.target_vel - hori_rel_vel) / rb_guard.inv_mass;
        let target_imp_mag = target_impulse.magnitude();

        if target_imp_mag <= f32::EPSILON {
            return;
        }

        let clamped_impulse = target_impulse.normalize_to(walker.max_friction.min(target_imp_mag));
        rb_guard.apply_impulse_rel(
            [0., 0., 0.].into(),
            [clamped_impulse.x, 0., clamped_impulse.y].into(),
            rb_rotation,
        );
    };
}

#[system(for_each)]
pub fn update_player_walker_controller(
    _transform_id: &TransformID,
    walker: &mut Walker,
    _controller: &PlayerWalkerController,
    #[resource] inputs: &InputState,
    #[resource] transforms: &TransformSystem,
    #[resource] camera: &Camera,
) {
    // Transform id is currently unused since we use the cam orientation instead
    let mut movement = Vector3::zero();
    if inputs.w.get_was_pressed() {
        movement.z -= 1.; // forward
    } else if inputs.s.get_was_pressed() {
        movement.z += 1.; // backwards
    }
    if inputs.a.get_was_pressed() {
        movement.x -= 1.; // left
    } else if inputs.d.get_was_pressed() {
        movement.x += 1.; // right
    }

    // let mut y_movement = 0.;
    // if self.space.was_pressed {
    //     y_movement += 1.;
    // } else if self.lshift.was_pressed {
    //     y_movement -= 1.;
    // }
    if inputs.space.get_just_pressed() {
        walker.instance_impulse += [0.0, 50.0, 0.0].into();
    }

    if movement.is_zero() {
        walker.target_vel = [0., 0.].into();
        return;
    }

    let movement = transforms.get_global_rotation(&camera.transform).unwrap() * movement;
    let movement = Vector2::new(movement.x, movement.z);
    walker.target_vel = movement.normalize_to(PLAYER_WALK_VEL);
}
