//! Современное главное меню Trinity3D с поддержкой мыши, клавиатуры и локализации.

use crate::ui::i18n::Locale;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuPage {
    Main,
    Settings,
    Multiplayer,
    Paused,
}

#[derive(Debug, Clone)]
pub struct MenuItem {
    pub id: &'static str,
    pub label_key: &'static str,
}

pub struct MainMenu {
    pub visible: bool,
    pub page: MenuPage,
    pub selected: usize,
}

impl Default for MainMenu {
    fn default() -> Self {
        Self {
            visible: true,
            page: MenuPage::Main,
            selected: 0,
        }
    }
}

impl MainMenu {
    pub fn items(&self) -> Vec<MenuItem> {
        match self.page {
            MenuPage::Main => vec![
                MenuItem { id: "new_game", label_key: "menu.new_game" },
                MenuItem { id: "multiplayer", label_key: "menu.multiplayer" },
                MenuItem { id: "settings", label_key: "menu.settings" },
                MenuItem { id: "quit", label_key: "menu.quit" },
            ],
            MenuPage::Paused => vec![
                MenuItem { id: "continue", label_key: "menu.continue" },
                MenuItem { id: "settings", label_key: "menu.settings" },
                MenuItem { id: "quit", label_key: "menu.quit" },
            ],
            MenuPage::Settings => vec![
                MenuItem { id: "video", label_key: "settings.video" },
                MenuItem { id: "audio", label_key: "settings.audio" },
                MenuItem { id: "controls", label_key: "settings.controls" },
                MenuItem { id: "language", label_key: "settings.language" },
                MenuItem { id: "back", label_key: "settings.back" },
            ],
            MenuPage::Multiplayer => vec![
                MenuItem { id: "back", label_key: "settings.back" },
            ],
        }
    }

    pub fn move_up(&mut self) {
        let len = self.items().len();
        if len > 0 {
            self.selected = (self.selected + len - 1) % len;
        }
    }

    pub fn move_down(&mut self) {
        let len = self.items().len();
        if len > 0 {
            self.selected = (self.selected + 1) % len;
        }
    }

    pub fn selected_id(&self) -> Option<&'static str> {
        self.items().get(self.selected).map(|i| i.id)
    }

    pub fn title(&self, locale: Locale) -> &'static str {
        locale.t("menu.title")
    }
}
