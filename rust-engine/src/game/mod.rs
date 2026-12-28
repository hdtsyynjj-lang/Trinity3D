//! Игровая логика Trinity3D (сущности, оружие, монстры, правила).

use crate::core::ecs::EntityManager;

pub struct GameWorld {
    pub entities: EntityManager,
    pub map_name: String,
    pub time: f32,
}

impl GameWorld {
    pub fn new(map_name: impl Into<String>) -> Self {
        Self {
            entities: EntityManager::new(),
            map_name: map_name.into(),
            time: 0.0,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.time += dt;
    }
}
