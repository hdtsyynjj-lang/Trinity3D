//! Сетевая подсистема Trinity3D (tokio UDP).

pub struct NetChannel {
    pub port: u16,
    pub connected: bool,
}

impl NetChannel {
    pub fn new(port: u16) -> Self {
        Self { port, connected: false }
    }
}
