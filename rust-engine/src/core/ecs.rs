//! Минимальная ECS (Entity Component System) для игровых объектов.
//! Многопоточно-дружественная: компоненты хранятся в параллельных Vec.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::RwLock;
use crate::core::math::{Vec3, Angles};
use crate::core::ecs::ComponentStorage;

/// Уникальный идентификатор сущности
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntityId(pub u64);

impl EntityId {
    pub fn as_u64(&self) -> u64 { self.0 }
}

/// Компоненты реализуют этот трейт
pub trait Component: Any + Send + Sync {}

impl<T: Any + Send + Sync> Component for T {}

/// Хранилище компонентов одного типа
pub struct ComponentStorage<T> {
    data: RwLock<HashMap<EntityId, T>>,
}

impl<T: Component + Clone> ComponentStorage<T> {
    pub fn new() -> Self {
        Self { data: RwLock::new(HashMap::new()) }
    }

    pub fn insert(&self, e: EntityId, comp: T) {
        self.data.write().unwrap().insert(e, comp);
    }

    pub fn get(&self, e: EntityId) -> Option<T> {
        self.data.read().unwrap().get(&e).cloned()
    }

    pub fn remove(&self, e: EntityId) -> Option<T> {
        self.data.write().unwrap().remove(&e)
    }

    pub fn iter(&self) -> Vec<(EntityId, T)> {
        self.data.read().unwrap().iter().map(|(k, v)| (*k, v.clone())).collect()
    }

    pub fn count(&self) -> usize {
        self.data.read().unwrap().len()
    }
}

/// Базовые трансформ-компоненты
#[derive(Debug, Clone, Copy)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Angles,
    pub scale: f32,
}

impl Component for Transform {}

#[derive(Debug, Clone, Copy)]
pub struct Velocity {
    pub linear: Vec3,
    pub angular: Angles,
}

impl Component for Velocity {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EntityKind {
    Player,
    Monster,
    Pickup,
    Projectile,
    Decor,
    Light,
}

#[derive(Debug, Clone, Copy)]
pub struct EntityInfo {
    pub kind: EntityKind,
    pub health: f32,
    pub max_health: f32,
    pub team: u8,
}

impl Component for EntityInfo {}

/// Менеджер сущностей
pub struct EntityManager {
    next_id: std::sync::atomic::AtomicU64,
    transforms: ComponentStorage<Transform>,
    velocities: ComponentStorage<Velocity>,
    infos: ComponentStorage<EntityInfo>,
}

impl EntityManager {
    pub fn new() -> Self {
        Self {
            next_id: std::sync::atomic::AtomicU64::new(1),
            transforms: ComponentStorage::new(),
            velocities: ComponentStorage::new(),
            infos: ComponentStorage::new(),
        }
    }

    pub fn spawn(&self, kind: EntityKind, pos: Vec3) -> EntityId {
        let id = EntityId(self.next_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
        self.transforms.insert(id, Transform {
            position: pos,
            rotation: Angles::default(),
            scale: 1.0,
        });
        self.infos.insert(id, EntityInfo {
            kind,
            health: 100.0,
            max_health: 100.0,
            team: 0,
        });
        id
    }

    pub fn get_transform(&self, e: EntityId) -> Option<Transform> {
        self.transforms.get(e)
    }

    pub fn set_transform(&self, e: EntityId, t: Transform) {
        self.transforms.insert(e, t);
    }

    pub fn get_info(&self, e: EntityId) -> Option<EntityInfo> {
        self.infos.get(e)
    }

    pub fn set_info(&self, e: EntityId, i: EntityInfo) {
        self.infos.insert(e, i);
    }

    pub fn destroy(&self, e: EntityId) {
        self.transforms.remove(e);
        self.velocities.remove(e);
        self.infos.remove(e);
    }
}
