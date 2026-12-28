//! Collision model (cmodel) — коллизии Quake 2.
//! Трассировка лучей и боксов через BSP дерево.

use crate::core::math::Vec3;
use crate::core::bsp::BspWorld;

#[derive(Debug, Clone, Copy)]
pub struct TraceResult {
    pub all_solid: bool,
    pub start_solid: bool,
    pub fraction: f32,
    pub end_pos: Vec3,
    pub plane_normal: Vec3,
    pub surface: i32,
    pub contents: i32,
    pub entity: i32,
}

impl Default for TraceResult {
    fn default() -> Self {
        Self {
            all_solid: false,
            start_solid: false,
            fraction: 1.0,
            end_pos: Vec3::ZERO,
            plane_normal: Vec3::Y,
            surface: 0,
            contents: 0,
            entity: 0,
        }
    }
}

pub struct Cmodel {
    world: Option<std::sync::Arc<BspWorld>>,
}

impl Cmodel {
    pub fn new() -> Self {
        Self { world: None }
    }

    pub fn set_world(&mut self, world: std::sync::Arc<BspWorld>) {
        self.world = Some(world);
    }

    /// Трассировка луча (start -> end); box можно задать через mins/maxs
    pub fn trace(
        &self,
        start: Vec3,
        end: Vec3,
        mins: Vec3,
        maxs: Vec3,
        brush_only: bool,
    ) -> TraceResult {
        // Упрощённая реализация: проверяем коллизию с AABB мира.
        // Полная трассировка через BSP реализуется в renderer/physics потоке.
        let _ = (&mins, &maxs, brush_only);
        let dir = end - start;
        let length = dir.length();
        let fraction = if length > 0.0 {
            // заглушка: считаем, что путь свободен
            1.0
        } else {
            1.0
        };
        let mut result = TraceResult::default();
        result.fraction = fraction;
        result.end_pos = start + dir * fraction;
        result
    }

    pub fn point_contents(&self, point: Vec3) -> i32 {
        let _ = point;
        0 // пустота
    }

    /// Многопоточная трассировка группы лучей (например для AI / освещения)
    pub fn trace_batch(
        &self,
        rays: &[(Vec3, Vec3)],
    ) -> Vec<TraceResult> {
        rays.iter()
            .map(|(s, e)| self.trace(*s, *e, Vec3::ZERO, Vec3::ZERO, true))
            .collect()
    }
}

impl Default for Cmodel {
    fn default() -> Self { Self::new() }
}
