use std::f32::consts::PI;

use cgmath::{num_traits::clamp, Angle, Matrix4, One, Quaternion, Rad, Rotation3, Vector3, Zero};
use legion::system;

use crate::input::InputState;

use super::{
    transform::{TransformID, TransformSystem},
    utility::VectorDamp,
};

// const CAM_SPEED: f32 = 2.;
const MOUSE_SENSITIVITY: f32 = 0.01;
const CAM_DAMP_STRENGTH: f32 = 40.;

/// Camera translation smoothly follows transform while the transform rotation is updated to match the camera
pub struct Camera {
    pub fov: Rad<f32>,
    rotation: Quaternion<f32>,
    smooth_pos: Vector3<f32>,
    pub transform: TransformID,
    damper: VectorDamp,
}

/// rotate associated transform based on mouse movement in an fps style
pub struct MouseRotate {
    // sensitivity
}

impl Camera {
    /// Rotate a given rotation based on mouse movements
    pub fn mouse_rotation(current: &mut Quaternion<f32>, dx: f32, dy: f32) {
        let old_pitch = Rad::atan(current.v.x / current.s);
        let delta_pitch = clamp(
            Rad(-dy * MOUSE_SENSITIVITY),
            Rad(-PI / 4.01) - old_pitch,
            Rad(PI / 4.01) - old_pitch,
        );

        *current = Quaternion::from_angle_y(Rad(-dx * MOUSE_SENSITIVITY))
            * (*current)
            * Quaternion::from_angle_x(delta_pitch);
    }

    pub fn set_rotation(&mut self, rotation: Quaternion<f32>) {
        self.rotation = rotation;
    }
    pub fn move_rotation(&mut self, dx: f32, dy: f32) {
        Self::mouse_rotation(&mut self.rotation, dx, dy);
    }
    // pub fn rotate(&mut self, dx: f32, dy: f32) {
    //     Self::camera_rotation(&mut self.rotation, dx, dy);
    // }

    /// Lerp camera slightly towards target position
    ///
    /// Update transform rotation to match camera
    pub fn sync_transform(&mut self, transforms: &mut TransformSystem) {
        let model = transforms.get_lerp_model(&self.transform).unwrap();
        let transform = transforms.get_transform_mut(&self.transform).unwrap();
        // self.smooth_pos = self
        //     .damper
        //     .smooth_follow(self.smooth_pos, model.w.truncate());
        self.smooth_pos = model.w.truncate();
        transform.set_rotation(self.rotation);
    }

    pub fn view_matrix(&self) -> Matrix4<f32> {
        // Matrix4::from(transform.rotation.conjugate().clone())
        //     * Matrix4::from_translation(-transform.translation.clone())
        Matrix4::from(self.rotation.conjugate()) * Matrix4::from_translation(-self.smooth_pos)
    }
    pub fn projection_matrix(&self, aspect: f32) -> Matrix4<f32> {
        let mut projection = cgmath::perspective(self.fov, aspect, 0.05, 200.);
        projection.y.y *= -1.;
        projection
    }

    pub fn from_transform(transform: TransformID) -> Self {
        Self {
            fov: Rad(1.2),
            rotation: Quaternion::one(),
            smooth_pos: Vector3::zero(),
            transform,
            damper: VectorDamp::new(CAM_DAMP_STRENGTH),
        }
    }
}

#[system(for_each)]
pub fn update_mouse_rotate(
    transform_id: &TransformID,
    _mouse_rotate: &MouseRotate,
    #[resource] transforms: &mut TransformSystem,
    #[resource] inputs: &InputState,
) {
    if let Some(transform) = transforms.get_transform_mut(transform_id) {
        transform.mutate(|_, rot, _| {
            Camera::mouse_rotation(rot, inputs.mouse_move.x, inputs.mouse_move.y);
            // inputs.mouse_move = [0., 0.].into();
        });
    }
}
