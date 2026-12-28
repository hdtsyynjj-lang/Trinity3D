//! Современное управление: WASD + Space + Shift + C + мышь (mouselook).

use std::collections::HashSet;
use winit::keyboard::KeyCode;

use crate::core::pmove::UserCmd;

#[derive(Default)]
pub struct InputState {
    keys: HashSet<KeyCode>,
    mouse_dx: f32,
    mouse_dy: f32,
    pub sensitivity: f32,
    pub invert_y: bool,
}

impl InputState {
    pub fn new(sensitivity: f32, invert_y: bool) -> Self {
        Self {
            keys: HashSet::new(),
            mouse_dx: 0.0,
            mouse_dy: 0.0,
            sensitivity,
            invert_y,
        }
    }

    pub fn set_key(&mut self, key: KeyCode, pressed: bool) {
        if pressed {
            self.keys.insert(key);
        } else {
            self.keys.remove(&key);
        }
    }

    pub fn add_mouse_delta(&mut self, dx: f64, dy: f64) {
        self.mouse_dx += dx as f32;
        self.mouse_dy += dy as f32;
    }

    pub fn take_look_delta(&mut self) -> (f32, f32) {
        let yaw = self.mouse_dx * self.sensitivity * 0.1;
        let sign = if self.invert_y { 1.0 } else { -1.0 };
        let pitch = self.mouse_dy * self.sensitivity * 0.1 * sign;
        self.mouse_dx = 0.0;
        self.mouse_dy = 0.0;
        (yaw, pitch)
    }

    pub fn build_user_cmd(&self) -> UserCmd {
        let mut forward = 0.0;
        let mut side = 0.0;
        if self.keys.contains(&KeyCode::KeyW) { forward += 1.0; }
        if self.keys.contains(&KeyCode::KeyS) { forward -= 1.0; }
        if self.keys.contains(&KeyCode::KeyD) { side += 1.0; }
        if self.keys.contains(&KeyCode::KeyA) { side -= 1.0; }

        let mut buttons = 0u32;
        if self.keys.contains(&KeyCode::Space) { buttons |= 1; }
        if self.keys.contains(&KeyCode::ShiftLeft) { buttons |= 2; }
        if self.keys.contains(&KeyCode::KeyC) { buttons |= 4; }

        UserCmd {
            forward,
            side,
            up: if self.keys.contains(&KeyCode::Space) { 1.0 } else { 0.0 },
            pitch: 0.0,
            yaw: 0.0,
            buttons,
            impulse: 0,
        }
    }
}
