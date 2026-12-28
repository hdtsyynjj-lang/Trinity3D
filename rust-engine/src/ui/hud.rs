//! HUD (здоровье, броня, патроны, FPS).

#[derive(Debug, Clone)]
pub struct HudState {
    pub health: i32,
    pub armor: i32,
    pub ammo: i32,
    pub fps: f32,
    pub show_fps: bool,
    pub scale: f32,
}

impl Default for HudState {
    fn default() -> Self {
        Self {
            health: 100,
            armor: 0,
            ammo: 50,
            fps: 0.0,
            show_fps: true,
            scale: 1.0,
        }
    }
}
