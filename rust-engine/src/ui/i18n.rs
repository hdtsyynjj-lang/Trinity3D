//! Локализация интерфейса (Русский / English).

use crate::core::config::{GameConfig, Language};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Locale {
    Ru,
    En,
}

impl Locale {
    pub fn from_config(cfg: &GameConfig) -> Self {
        match cfg.language {
            Language::Russian => Locale::Ru,
            Language::English => Locale::En,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Locale::Ru => "Русский",
            Locale::En => "English",
        }
    }

    pub fn t(&self, key: &str) -> &'static str {
        match (self, key) {
            // Главное меню
            (Locale::Ru, "menu.title") => "TRINITY 3D",
            (Locale::En, "menu.title") => "TRINITY 3D",
            (Locale::Ru, "menu.new_game") => "Новая игра",
            (Locale::En, "menu.new_game") => "New Game",
            (Locale::Ru, "menu.continue") => "Продолжить",
            (Locale::En, "menu.continue") => "Continue",
            (Locale::Ru, "menu.multiplayer") => "Сетевая игра",
            (Locale::En, "menu.multiplayer") => "Multiplayer",
            (Locale::Ru, "menu.settings") => "Настройки",
            (Locale::En, "menu.settings") => "Settings",
            (Locale::Ru, "menu.quit") => "Выход",
            (Locale::En, "menu.quit") => "Quit",

            // Настройки
            (Locale::Ru, "settings.video") => "Видео (16:9)",
            (Locale::En, "settings.video") => "Video (16:9)",
            (Locale::Ru, "settings.audio") => "Аудио",
            (Locale::En, "settings.audio") => "Audio",
            (Locale::Ru, "settings.controls") => "Управление",
            (Locale::En, "settings.controls") => "Controls",
            (Locale::Ru, "settings.language") => "Язык: Русский",
            (Locale::En, "settings.language") => "Language: English",
            (Locale::Ru, "settings.fullscreen") => "Полный экран",
            (Locale::En, "settings.fullscreen") => "Fullscreen",
            (Locale::Ru, "settings.vsync") => "Вертикальная синхронизация",
            (Locale::En, "settings.vsync") => "VSync",
            (Locale::Ru, "settings.sensitivity") => "Чувствительность мыши",
            (Locale::En, "settings.sensitivity") => "Mouse Sensitivity",
            (Locale::Ru, "settings.fov") => "Поле зрения (FOV)",
            (Locale::En, "settings.fov") => "Field of View (FOV)",
            (Locale::Ru, "settings.back") => "Назад",
            (Locale::En, "settings.back") => "Back",
            _ => "???",
        }
    }
}
