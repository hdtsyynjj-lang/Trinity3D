//! Аудио-подсистема Trinity3D (cpal).

pub struct AudioEngine {
    pub master_volume: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
    pub muted: bool,
}

impl Default for AudioEngine {
    fn default() -> Self {
        Self {
            master_volume: 0.8,
            sfx_volume: 0.8,
            music_volume: 0.6,
            muted: false,
        }
    }
}
