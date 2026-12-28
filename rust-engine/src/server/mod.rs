//! Игровой сервер Trinity3D.

pub struct GameServer {
    pub port: u16,
    pub max_clients: u8,
    pub running: bool,
}

impl GameServer {
    pub fn new(port: u16, max_clients: u8) -> Self {
        Self { port, max_clients, running: false }
    }

    pub fn start(&mut self) {
        self.running = true;
        log::info!("Сервер запущен на порту {} (макс. игроков: {})", self.port, self.max_clients);
    }

    pub fn stop(&mut self) {
        self.running = false;
        log::info!("Сервер остановлен");
    }
}
