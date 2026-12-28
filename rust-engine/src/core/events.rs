//! Шина событий для межпоточной коммуникации.
//! События: ввод, рендер, сеть, аудио, логика.

use crossbeam_channel::{Sender, Receiver, unbounded};
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub enum GameEvent {
    // Ввод
    KeyPressed(String),
    KeyReleased(String),
    MouseMoved(f32, f32),
    MouseButtonPressed(u8),
    MouseButtonReleased(u8),
    MouseWheel(f32),

    // Меню / UI
    MenuOpened(String),
    MenuClosed,
    MenuItemSelected(String),
    SettingsChanged,
    LanguageChanged(String),

    // Игра
    GameStarted(String),
    GamePaused,
    GameResumed,
    GameEnded(String),
    PlayerDied,
    PlayerRespawned,
    WeaponFired(String),
    WeaponReloaded,
    ItemPickedUp(String),
    DamageDealt(f32, String),
    DamageTaken(f32),

    // Сеть
    PlayerJoined(String),
    PlayerLeft(String),
    ChatMessage(String, String),
    ServerStarted(u16),
    ServerStopped,

    // Система
    WindowResized(u32, u32),
    WindowFocused(bool),
    Shutdown,
    Error(String),
    Info(String),
}

pub struct EventBus {
    sender: Sender<GameEvent>,
    receiver: Receiver<GameEvent>,
    subscribers: Mutex<Vec<Sender<GameEvent>>>,
}

impl EventBus {
    pub fn new() -> Self {
        let (sender, receiver) = unbounded();
        Self {
            sender,
            receiver,
            subscribers: Mutex::new(Vec::new()),
        }
    }

    pub fn publish(&self, event: GameEvent) {
        let _ = self.sender.send(event.clone());
        if let Ok(subs) = self.subscribers.lock() {
            for sub in subs.iter() {
                let _ = sub.send(event.clone());
            }
        }
    }

    pub fn subscribe(&self) -> Receiver<GameEvent> {
        let (tx, rx) = unbounded();
        if let Ok(mut subs) = self.subscribers.lock() {
            subs.push(tx);
        }
        rx
    }

    pub fn poll(&self) -> Option<GameEvent> {
        self.receiver.try_recv().ok()
    }

    pub fn drain(&self) -> Vec<GameEvent> {
        let mut events = Vec::new();
        while let Ok(e) = self.receiver.try_recv() {
            events.push(e);
        }
        events
    }
}

impl Default for EventBus {
    fn default() -> Self { Self::new() }
}
