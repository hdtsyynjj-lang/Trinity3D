//! Система настроек игры.
//! Поддержка 16:9, русского языка, чувствительности, FOV и т.д.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use log::info;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    // Видео
    pub resolution: Resolution,
    pub fullscreen: bool,
    pub vsync: bool,
    pub fov: f32,
    pub brightness: f32,
    pub render_scale: f32,
    pub antialiasing: bool,
    pub texture_filtering: TextureFilter,
    pub max_fps: u32,

    // Аудио
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub voice_volume: f32,
    pub mute: bool,

    // Управление
    pub mouse_sensitivity: f32,
    pub mouse_invert_y: bool,
    pub mouse_invert_x: bool,
    pub mouse_accel: f32,
    pub key_bindings: KeyBindings,
    pub gamepad_enabled: bool,
    pub gamepad_sensitivity: f32,

    // Геймплей
    pub difficulty: Difficulty,
    pub auto_jump: bool,
    pub auto_sprint: bool,
    pub crosshair: CrosshairStyle,
    pub crosshair_size: f32,
    pub crosshair_color: [f32; 3],
    pub show_fps: bool,
    pub show_hud: bool,
    pub hud_scale: f32,
    pub damage_indicator: bool,

    // Сеть
    pub server_port: u16,
    pub max_clients: u8,
    pub server_name: String,

    // Система
    pub language: Language,
    pub thread_count: usize,
    pub show_console: bool,
    pub console_height: f32,

    // Графика продвинутая
    pub shadows: bool,
    pub dynamic_lights: bool,
    pub particle_density: f32,
    pub view_distance: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Resolution {
    #[serde(rename = "1280x720")]
    HD720,
    #[serde(rename = "1366x768")]
    HD768,
    #[serde(rename = "1600x900")]
    HD900,
    #[serde(rename = "1920x1080")]
    FHD1080,
    #[serde(rename = "2560x1440")]
    QHD1440,
    #[serde(rename = "3840x2160")]
    UHD4K,
    #[serde(rename = "native")]
    Native,
    #[serde(rename = "custom")]
    Custom(u32, u32),
}

impl Resolution {
    pub fn width_height(&self) -> (u32, u32) {
        match self {
            Resolution::HD720 => (1280, 720),
            Resolution::HD768 => (1366, 768),
            Resolution::HD900 => (1600, 900),
            Resolution::FHD1080 => (1920, 1080),
            Resolution::QHD1440 => (2560, 1440),
            Resolution::UHD4K => (3840, 2160),
            Resolution::Native => (1920, 1080),
            Resolution::Custom(w, h) => (*w, *h),
        }
    }

    pub fn aspect_ratio(&self) -> f32 {
        let (w, h) = self.width_height();
        w as f32 / h as f32
    }

    pub fn is_16_9(&self) -> bool {
        let (w, h) = self.width_height();
        (w as f32 / h as f32 - 16.0 / 9.0).abs() < 0.01
    }

    pub fn all_16_9() -> Vec<Resolution> {
        vec![
            Resolution::HD720,
            Resolution::HD768,
            Resolution::HD900,
            Resolution::FHD1080,
            Resolution::QHD1440,
            Resolution::UHD4K,
        ]
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Resolution::HD720 => "1280×720 (16:9)",
            Resolution::HD768 => "1366×768 (16:9)",
            Resolution::HD900 => "1600×900 (16:9)",
            Resolution::FHD1080 => "1920×1080 (16:9)",
            Resolution::QHD1440 => "2560×1440 (16:9)",
            Resolution::UHD4K => "3840×2160 (16:9)",
            Resolution::Native => "Нативное",
            Resolution::Custom(_, _) => "Пользовательское",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TextureFilter {
    Nearest,
    Linear,
    Anisotropic(u8),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
    Nightmare,
}

impl Difficulty {
    pub fn damage_multiplier(&self) -> f32 {
        match self {
            Difficulty::Easy => 0.5,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 1.5,
            Difficulty::Nightmare => 2.0,
        }
    }
    pub fn name_ru(&self) -> &'static str {
        match self {
            Difficulty::Easy => "Лёгко",
            Difficulty::Normal => "Нормально",
            Difficulty::Hard => "Сложно",
            Difficulty::Nightmare => "Кошмар",
        }
    }
    pub fn name_en(&self) -> &'static str {
        match self {
            Difficulty::Easy => "Easy",
            Difficulty::Normal => "Normal",
            Difficulty::Hard => "Hard",
            Difficulty::Nightmare => "Nightmare",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CrosshairStyle {
    Dot,
    Cross,
    Circle,
    CrossDot,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Language {
    #[serde(rename = "ru")]
    Russian,
    #[serde(rename = "en")]
    English,
}

impl Default for Language {
    fn default() -> Self { Language::Russian }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyBindings {
    pub forward: String,
    pub back: String,
    pub left: String,
    pub right: String,
    pub jump: String,
    pub crouch: String,
    pub sprint: String,
    pub walk: String,
    pub attack: String,
    pub alt_attack: String,
    pub reload: String,
    pub interact: String,
    pub inventory: String,
    pub scoreboard: String,
    pub console: String,
    pub pause: String,
    pub weapon1: String,
    pub weapon2: String,
    pub weapon3: String,
    pub weapon4: String,
    pub weapon5: String,
    pub weapon6: String,
    pub weapon7: String,
    pub weapon8: String,
    pub weapon9: String,
    pub weapon10: String,
    pub flashlight: String,
    pub grenade: String,
    pub medkit: String,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            forward: "KeyW".into(),
            back: "KeyS".into(),
            left: "KeyA".into(),
            right: "KeyD".into(),
            jump: "Space".into(),
            crouch: "KeyC".into(),
            sprint: "ShiftLeft".into(),
            walk: "AltLeft".into(),
            attack: "MouseLeft".into(),
            alt_attack: "MouseRight".into(),
            reload: "KeyR".into(),
            interact: "KeyE".into(),
            inventory: "Tab".into(),
            scoreboard: "Tab".into(),
            console: "Backquote".into(),
            pause: "Escape".into(),
            weapon1: "Digit1".into(),
            weapon2: "Digit2".into(),
            weapon3: "Digit3".into(),
            weapon4: "Digit4".into(),
            weapon5: "Digit5".into(),
            weapon6: "Digit6".into(),
            weapon7: "Digit7".into(),
            weapon8: "Digit8".into(),
            weapon9: "Digit9".into(),
            weapon10: "Digit0".into(),
            flashlight: "KeyF".into(),
            grenade: "KeyG".into(),
            medkit: "KeyH".into(),
        }
    }
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            resolution: Resolution::FHD1080,
            fullscreen: false,
            vsync: true,
            fov: 90.0,
            brightness: 1.0,
            render_scale: 1.0,
            antialiasing: true,
            texture_filtering: TextureFilter::Anisotropic(8),
            max_fps: 144,
            master_volume: 0.8,
            music_volume: 0.6,
            sfx_volume: 0.8,
            voice_volume: 0.8,
            mute: false,
            mouse_sensitivity: 1.0,
            mouse_invert_y: false,
            mouse_invert_x: false,
            mouse_accel: 0.0,
            key_bindings: KeyBindings::default(),
            gamepad_enabled: true,
            gamepad_sensitivity: 1.0,
            difficulty: Difficulty::Normal,
            auto_jump: false,
            auto_sprint: false,
            crosshair: CrosshairStyle::CrossDot,
            crosshair_size: 1.0,
            crosshair_color: [0.0, 1.0, 0.0],
            show_fps: true,
            show_hud: true,
            hud_scale: 1.0,
            damage_indicator: true,
            server_port: 27910,
            max_clients: 16,
            server_name: "Trinity3D Server".into(),
            language: Language::Russian,
            thread_count: num_cpus(),
            show_console: false,
            console_height: 0.4,
            shadows: true,
            dynamic_lights: true,
            particle_density: 1.0,
            view_distance: 1000.0,
        }
    }
}

fn num_cpus() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
}

impl GameConfig {
    pub fn config_path() -> PathBuf {
        let mut p = dirs_config();
        p.push("trinity3d");
        p.push("config.toml");
        p
    }

    pub fn load_or_default() -> Self {
        let path = Self::config_path();
        if path.exists() {
            match std::fs::read_to_string(&path) {
                Ok(content) => match toml::from_str(&content) {
                    Ok(cfg) => {
                        info!("Загружена конфигурация из {:?}", path);
                        return cfg;
                    }
                    Err(e) => {
                        log::warn!("Ошибка парсинга конфига: {}, используем дефолт", e);
                    }
                },
                Err(e) => {
                    log::warn!("Не удалось прочитать конфиг: {}", e);
                }
            }
        }
        let cfg = Self::default();
        cfg.save();
        cfg
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match toml::to_string_pretty(self) {
            Ok(s) => {
                let _ = std::fs::write(&path, s);
                info!("Конфигурация сохранена в {:?}", path);
            }
            Err(e) => log::warn!("Не удалось сохранить конфиг: {}", e),
        }
    }

    pub fn apply_resolution(&mut self, res: Resolution) {
        self.resolution = res;
        self.save();
    }

    pub fn set_language(&mut self, lang: Language) {
        self.language = lang;
        self.save();
    }
}

fn dirs_config() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."))
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                std::env::var("HOME")
                    .map(|h| PathBuf::from(h).join(".config"))
                    .unwrap_or_else(|_| PathBuf::from("."))
            })
    }
}
