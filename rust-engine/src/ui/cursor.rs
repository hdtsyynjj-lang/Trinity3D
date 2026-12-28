//! Состояние и настройки кастомного курсора и прицела.

use crate::core::config::CrosshairStyle;

#[derive(Debug, Clone)]
pub struct CursorState {
    pub x: f32,
    pub y: f32,
    pub visible: bool,
    pub grabbed: bool,
    pub style: CrosshairStyle,
    pub size: f32,
    pub color: [f32; 3],
}

impl Default for CursorState {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            visible: true,
            grabbed: false,
            style: CrosshairStyle::CrossDot,
            size: 1.0,
            color: [0.0, 1.0, 0.0],
        }
    }
}

impl CursorState {
    pub fn enter_game(&mut self) {
        self.visible = false;
        self.grabbed = true;
    }

    pub fn enter_menu(&mut self) {
        self.visible = true;
        self.grabbed = false;
    }
}
