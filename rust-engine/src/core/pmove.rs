//! Player Move (pmove) — физика движения игрока как в Quake 2,
//! но улучшенная: плавный бег, прыжки, двойной прыжок опционально.

use crate::core::math::{Vec3, Angles, clamp};
use glam::Vec3Swizzles;

/// Состояние ввода от игрока (удобное управление)
#[derive(Debug, Clone, Copy, Default)]
pub struct UserCmd {
    pub forward: f32,   // -1..1
    pub side: f32,      // -1..1
    pub up: f32,        // -1..1
    pub pitch: f32,     // обзор
    pub yaw: f32,       // обзор
    pub buttons: u32,   // биты кнопок
    pub impulse: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PmType {
    Normal,
    Spectator,
    Dead,
    Freeze,
    Noclip,
}

/// Состояние физики игрока
#[derive(Debug, Clone, Copy)]
pub struct PmState {
    pub ptype: PmType,
    pub origin: Vec3,
    pub velocity: Vec3,
    pub angles: Angles,
    pub old_origin: Vec3,
    pub ground_entity: i32,
    pub water_level: i32,
    pub on_ground: bool,
    pub step_left: bool,
    pub jump_held: bool,
    pub double_jump_available: bool,
}

impl Default for PmState {
    fn default() -> Self {
        Self {
            ptype: PmType::Normal,
            origin: Vec3::ZERO,
            velocity: Vec3::ZERO,
            angles: Angles::default(),
            old_origin: Vec3::ZERO,
            ground_entity: 0,
            water_level: 0,
            on_ground: false,
            step_left: false,
            jump_held: false,
            double_jump_available: false,
        }
    }
}

pub struct Pmove {
    pub state: PmState,
    pub cmd: UserCmd,
    pub speed: f32,
    pub gravity: f32,
    pub friction: f32,
    pub accel: f32,
    pub jump_velocity: f32,
    pub allow_double_jump: bool,
}

impl Pmove {
    pub fn new() -> Self {
        Self {
            state: PmState::default(),
            cmd: UserCmd::default(),
            speed: 320.0,
            gravity: 800.0,
            friction: 6.0,
            accel: 10.0,
            jump_velocity: 270.0,
            allow_double_jump: false,
        }
    }

    /// Обновление физики на один тик
    pub fn update(&mut self, dt: f32) {
        match self.state.ptype {
            PmType::Noclip => self.noclip_move(dt),
            PmType::Spectator => self.spectator_move(dt),
            PmType::Dead => self.dead_move(dt),
            _ => self.normal_move(dt),
        }
    }

    fn normal_move(&mut self, dt: f32) {
        // Вычисляем желаемое направление
        let forward = Vec3::new(
            -self.state.angles.yaw.to_radians().sin(),
            0.0,
            -self.state.angles.yaw.to_radians().cos(),
        ).normalize();
        let right = Vec3::new(
            self.state.angles.yaw.to_radians().cos(),
            0.0,
            -self.state.angles.yaw.to_radians().sin(),
        ).normalize();

        let mut wish_dir = Vec3::ZERO;
        wish_dir += forward * self.cmd.forward;
        wish_dir += right * self.cmd.side;
        if wish_dir.length_squared() > 0.0 {
            wish_dir = wish_dir.normalize();
        }

        // Горизонтальное трение
        if self.state.on_ground {
            let speed = self.state.velocity.xz().length();
            if speed > 0.0 {
                let drop = speed * self.friction * dt;
                let new_speed = (speed - drop).max(0.0);
                if new_speed > 0.0 {
                    self.state.velocity.x *= new_speed / speed;
                    self.state.velocity.z *= new_speed / speed;
                }
            }
        }

        // Ускорение
        let mut wish_speed = self.cmd.forward.abs() + self.cmd.side.abs();
        wish_speed = clamp(wish_speed, 0.0, 1.0) * self.speed;
        self.accelerate(wish_dir, wish_speed, self.accel, dt);

        // Прыжок
        if self.cmd.buttons & 1 != 0 {
            if self.state.on_ground {
                self.state.velocity.y = self.jump_velocity;
                self.state.on_ground = false;
                self.state.double_jump_available = self.allow_double_jump;
                self.state.jump_held = true;
            } else if self.state.double_jump_available && self.cmd.buttons & 1 != 0 {
                self.state.velocity.y = self.jump_velocity;
                self.state.double_jump_available = false;
                self.state.jump_held = true;
            }
        } else {
            self.state.jump_held = false;
        }

        // Гравитация
        if !self.state.on_ground {
            self.state.velocity.y -= self.gravity * dt;
        }

        // Интеграция
        self.state.old_origin = self.state.origin;
        self.state.origin += self.state.velocity * dt;
    }

    fn accelerate(&mut self, wish_dir: Vec3, wish_speed: f32, accel: f32, dt: f32) {
        let current_speed = self.state.velocity.dot(wish_dir);
        let add_speed = wish_speed - current_speed;
        if add_speed <= 0.0 { return; }
        let accel_speed = accel * wish_speed * dt;
        let speed = accel_speed.min(add_speed);
        self.state.velocity += wish_dir * speed;
    }

    fn noclip_move(&mut self, dt: f32) {
        let forward = Vec3::new(
            -self.state.angles.yaw.to_radians().sin() * self.state.angles.pitch.to_radians().cos(),
            self.state.angles.pitch.to_radians().sin(),
            -self.state.angles.yaw.to_radians().cos() * self.state.angles.pitch.to_radians().cos(),
        ).normalize();
        let right = Vec3::new(
            self.state.angles.yaw.to_radians().cos(),
            0.0,
            -self.state.angles.yaw.to_radians().sin(),
        ).normalize();
        let mut vel = Vec3::ZERO;
        vel += forward * self.cmd.forward;
        vel += right * self.cmd.side;
        vel += Vec3::Y * self.cmd.up;
        if vel.length_squared() > 0.0 {
            vel = vel.normalize() * self.speed * 2.0;
        }
        self.state.velocity = vel;
        self.state.origin += self.state.velocity * dt;
    }

    fn spectator_move(&mut self, dt: f32) {
        self.noclip_move(dt);
    }

    fn dead_move(&mut self, dt: f32) {
        // Труп падает под гравитацией
        self.state.velocity.y -= self.gravity * dt;
        self.state.origin += self.state.velocity * dt;
        self.state.velocity *= 0.98;
    }
}
