//! Математические утилиты и векторные операции (использует glam).

pub use glam::{Vec2, Vec3, Vec4, Mat3, Mat4, Quat, EulerRot, Deg, Rad};

pub const PI: f32 = std::f32::consts::PI;
pub const TAU: f32 = std::f32::consts::TAU;
pub const DEG2RAD: f32 = std::f32::consts::PI / 180.0;
pub const RAD2DEG: f32 = 180.0 / std::f32::consts::PI;

/// Линейная интерполяция
#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Клэмп
#[inline]
pub fn clamp(x: f32, min: f32, max: f32) -> f32 {
    if x < min { min } else if x > max { max } else { x }
}

/// Сглаживание (damp) — кадронезависимое
#[inline]
pub fn damp(a: f32, b: f32, lambda: f32, dt: f32) -> f32 {
    lerp(a, b, 1.0 - (-lambda * dt).exp())
}

/// Случайное число 0..1
pub fn frand() -> f32 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    (h.finish() % 1000000) as f32 / 1000000.0
}

/// Псевдослучайный генератор (детерминированный, для воспроизводимости)
pub struct Random {
    seed: u64,
}

impl Random {
    pub fn new(seed: u64) -> Self {
        Self { seed: seed.max(1) }
    }

    pub fn next_u32(&mut self) -> u32 {
        // xorshift32
        let mut x = self.seed as u32;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x as u64;
        x
    }

    pub fn next_f32(&mut self) -> f32 {
        self.next_u32() as f32 / u32::MAX as f32
    }

    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_f32()
    }
}

/// 3D точка / вектор с удобными методами
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn to_vec3(self) -> Vec3 { Vec3::new(self.x, self.y, self.z) }
    pub fn distance(&self, other: &Point3) -> f32 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2) + (self.z - other.z).powi(2)).sqrt()
    }
}

/// Углы Эйлера (pitch / yaw / roll) в градусах
#[derive(Debug, Clone, Copy, Default)]
pub struct Angles {
    pub pitch: f32,
    pub yaw: f32,
    pub roll: f32,
}

impl Angles {
    pub const fn new(pitch: f32, yaw: f32, roll: f32) -> Self { Self { pitch, yaw, roll } }

    pub fn normalize(&mut self) {
        // yaw в диапазоне -180..180
        self.yaw = ((self.yaw + 180.0) % 360.0 + 360.0) % 360.0 - 180.0;
        // pitch в диапазоне -90..90
        self.pitch = clamp(self.pitch, -89.9, 89.9);
        // roll в диапазоне -180..180
        self.roll = ((self.roll + 180.0) % 360.0 + 360.0) % 360.0 - 180.0;
    }

    pub fn forward(&self) -> Vec3 {
        let (p, y) = (self.pitch * DEG2RAD, self.yaw * DEG2RAD);
        Vec3::new(
            -y.sin() * p.cos(),
            p.sin(),
            -y.cos() * p.cos(),
        ).normalize()
    }

    pub fn right(&self) -> Vec3 {
        let y = self.yaw * DEG2RAD;
        Vec3::new(y.cos(), 0.0, -y.sin()).normalize()
    }
}
