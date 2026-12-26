use cgmath::{InnerSpace, Rotation, Vector2, Vector3, Zero};
use winit::{
    event::ElementState,
    keyboard::{KeyCode, PhysicalKey},
};

use crate::game_objects::transform::Transform;

/// Macro for creating the InputState struct, provide tuples of input names and the corresponding key code, followed by non keyboard input names
///
/// Automatically generate function for updating keyboard inputs, other inputs must be updated some other way
macro_rules! create_input_struct {
    {$(($key_name:ident, $code:pat)),+,$($other_name:ident),*} => {
        /// Input state is stored as a ButtonState (for rising edge detection)
        #[derive(Clone)]
        pub struct InputState {
            $(pub $key_name: ButtonState),+,
            $(pub $other_name: ButtonState),*,

            pub mouse_move: Vector2<f32>,
        }

        impl InputState {
            /// update key state, returns true if the key was just pressed (state changed from released to pressed after this func call)
            pub fn handle_keyboard_input(&mut self, key_code: PhysicalKey, state: ElementState) -> bool {
                match key_code {
                    $(PhysicalKey::Code($code) => self.$key_name.update_state(state),)+
                    _ => false
                }
            }
        }

        impl Default for InputState {
            fn default() -> Self {
                Self {
                    $($key_name: ButtonState::default()),+,
                    $($other_name: ButtonState::default()),*,

                    mouse_move: [0., 0.].into()
                }
            }
        }
    };
}

create_input_struct! {
    (w, KeyCode::KeyW),
    (a, KeyCode::KeyA),
    (s, KeyCode::KeyS),
    (d, KeyCode::KeyD),
    (space, KeyCode::Space),
    (lshift, KeyCode::ShiftLeft),
    (lctrl, KeyCode::ControlLeft),

    (q, KeyCode::KeyQ),
    (r, KeyCode::KeyR),
    (i, KeyCode::KeyI),
    (o, KeyCode::KeyO),
    (p, KeyCode::KeyP),
    (escape, KeyCode::Escape),
    (equal, KeyCode::Equal),

    lmb,
    rmb
}

#[derive(Clone)]
pub struct ButtonState {
    was_pressed: bool,
    /// true if last input update changed button state from released to pressed
    just_pressed: bool,
}


impl InputState {
    /// FPS movement
    pub fn move_transform(
        &self,
        transform: &mut Transform,
        seconds_passed: f32,
        speed: f32,
        slow_coeff: f32,
    ) {
        let mut movement = Vector3::zero();
        let mut y_movement = 0.;
        if self.w.was_pressed {
            movement.z -= 1.; // forward
        } else if self.s.was_pressed {
            movement.z += 1.; // backwards
        }
        if self.a.was_pressed {
            movement.x -= 1.; // left
        } else if self.d.was_pressed {
            movement.x += 1.; // right
        }
        if self.space.was_pressed {
            y_movement += 1.;
        } else if self.lshift.was_pressed {
            y_movement -= 1.;
        }

        let view = transform.get_local_transform();
        movement.y = 0.;

        movement = view.rotation.rotate_vector(movement);
        movement.y = 0.;
        if !movement.is_zero() {
            movement = movement.normalize();
        }

        movement.y = y_movement;

        if self.lctrl.was_pressed {
            movement *= slow_coeff;
        }

        // apply movement
        transform.set_translation(view.translation + movement * speed * seconds_passed);
    }
}

impl ButtonState {
    fn new() -> Self {
        Self {
            was_pressed: false,
            just_pressed: false,
        }
    }

    /// Updates state and return new just_pressed
    pub fn update_state(&mut self, state: ElementState) -> bool {
        let pressed = state == ElementState::Pressed;
        self.just_pressed = pressed && !self.was_pressed;
        self.was_pressed = pressed;
        self.just_pressed
    }

    /// True if button was held down last frame
    pub fn get_was_pressed(&self) -> bool {
        self.was_pressed
    }
    /// True if button switched from pressed to not pressed last frame
    pub fn get_just_pressed(&self) -> bool {
        self.just_pressed
    }

    /// get just_pressed and reset it (kinda like an Option::take() actually)
    pub fn consume_button_down(&mut self) -> bool {
        if self.just_pressed {
            self.just_pressed = false;
            true
        } else {
            false
        }
    }
}
impl Default for ButtonState {
    fn default() -> Self {
        Self::new()
    }
}
