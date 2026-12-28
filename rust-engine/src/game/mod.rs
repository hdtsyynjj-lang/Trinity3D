//! Игровая логика Trinity3D: арена, оружие, снаряды, враги, ИИ и коллизии.

use crate::core::ecs::EntityManager;
use crate::core::math::Vec3;
use crate::renderer::mesh::Mesh;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponKind {
    Blaster,
    Shotgun,
    RocketLauncher,
}

impl WeaponKind {
    pub fn damage(&self) -> f32 {
        match self {
            WeaponKind::Blaster => 25.0,
            WeaponKind::Shotgun => 60.0,
            WeaponKind::RocketLauncher => 100.0,
        }
    }

    pub fn speed(&self) -> f32 {
        match self {
            WeaponKind::Blaster => 42.0,
            WeaponKind::Shotgun => 55.0,
            WeaponKind::RocketLauncher => 28.0,
        }
    }

    pub fn cooldown(&self) -> f32 {
        match self {
            WeaponKind::Blaster => 0.18,
            WeaponKind::Shotgun => 0.55,
            WeaponKind::RocketLauncher => 0.85,
        }
    }

    pub fn color(&self) -> [f32; 3] {
        match self {
            WeaponKind::Blaster => [1.0, 0.85, 0.1],
            WeaponKind::Shotgun => [0.95, 0.55, 0.15],
            WeaponKind::RocketLauncher => [1.0, 0.25, 0.1],
        }
    }
}

#[derive(Debug, Clone)]
pub struct Enemy {
    pub pos: Vec3,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub alive: bool,
    pub respawn_timer: f32,
}

#[derive(Debug, Clone)]
pub struct Projectile {
    pub pos: Vec3,
    pub vel: Vec3,
    pub damage: f32,
    pub color: [f32; 3],
    pub life: f32,
}

pub struct GameWorld {
    pub entities: EntityManager,
    pub map_name: String,
    pub time: f32,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub weapon: WeaponKind,
    pub fire_cooldown: f32,
    pub health: f32,
    pub armor: f32,
    pub ammo: i32,
    pub frags: u32,
}

impl GameWorld {
    pub fn new(map_name: impl Into<String>) -> Self {
        let spawn_points = [
            Vec3::new(-18.0, 1.0, -18.0),
            Vec3::new(18.0, 1.0, -18.0),
            Vec3::new(-18.0, 1.0, 18.0),
            Vec3::new(18.0, 1.0, 18.0),
            Vec3::new(0.0, 1.0, -24.0),
            Vec3::new(0.0, 1.0, 24.0),
        ];
        let enemies = spawn_points
            .iter()
            .map(|&pos| Enemy {
                pos,
                hp: 100.0,
                max_hp: 100.0,
                speed: 4.2,
                alive: true,
                respawn_timer: 0.0,
            })
            .collect();

        Self {
            entities: EntityManager::new(),
            map_name: map_name.into(),
            time: 0.0,
            enemies,
            projectiles: Vec::new(),
            weapon: WeaponKind::Blaster,
            fire_cooldown: 0.0,
            health: 100.0,
            armor: 50.0,
            ammo: 100,
            frags: 0,
        }
    }

    pub fn fire(&mut self, origin: Vec3, dir: Vec3) {
        if self.fire_cooldown > 0.0 || self.ammo <= 0 {
            return;
        }
        self.fire_cooldown = self.weapon.cooldown();
        self.ammo = (self.ammo - 1).max(0);
        let d = dir.normalize_or_zero();
        self.projectiles.push(Projectile {
            pos: origin + d * 1.1,
            vel: d * self.weapon.speed(),
            damage: self.weapon.damage(),
            color: self.weapon.color(),
            life: 2.5,
        });
    }

    /// Разрешение горизонтальной коллизии игрока с AABB-стенами арены
    pub fn resolve_player_pos(pos: Vec3, radius: f32, colliders: &[([f32; 3], [f32; 3])]) -> Vec3 {
        let mut p = pos;
        // Пол и потолок
        if p.y < 1.8 {
            p.y = 1.8;
        }
        if p.y > 9.0 {
            p.y = 9.0;
        }
        // Пределы арены
        p.x = p.x.clamp(-29.0, 29.0);
        p.z = p.z.clamp(-29.0, 29.0);

        // Коллизии с колоннами и ящиками
        for &(min, max) in colliders {
            if p.y - 1.6 > max[1] {
                continue;
            }
            let cx = p.x.clamp(min[0], max[0]);
            let cz = p.z.clamp(min[2], max[2]);
            let dx = p.x - cx;
            let dz = p.z - cz;
            let dist_sq = dx * dx + dz * dz;
            if dist_sq < radius * radius {
                let dist = dist_sq.sqrt().max(0.0001);
                let push = radius - dist;
                p.x += (dx / dist) * push;
                p.z += (dz / dist) * push;
            }
        }
        p
    }

    pub fn tick(&mut self, dt: f32, player_pos: Vec3, colliders: &[([f32; 3], [f32; 3])]) {
        self.time += dt;
        if self.fire_cooldown > 0.0 {
            self.fire_cooldown = (self.fire_cooldown - dt).max(0.0);
        }

        // Обновление снарядов и проверка попаданий
        let mut survivors = Vec::with_capacity(self.projectiles.len());
        for mut proj in self.projectiles.drain(..) {
            proj.pos += proj.vel * dt;
            proj.life -= dt;
            if proj.life <= 0.0 || proj.pos.y <= 0.0 || proj.pos.y >= 10.0 {
                continue;
            }

            let mut hit = false;
            // Попадание во врага
            for enemy in &mut self.enemies {
                if !enemy.alive {
                    continue;
                }
                let center = enemy.pos + Vec3::new(0.0, 1.0, 0.0);
                if proj.pos.distance(center) < 1.25 {
                    enemy.hp -= proj.damage;
                    hit = true;
                    if enemy.hp <= 0.0 {
                        enemy.alive = false;
                        enemy.respawn_timer = 4.0;
                        self.frags += 1;
                        self.ammo = (self.ammo + 15).min(200);
                    }
                    break;
                }
            }
            if hit {
                continue;
            }

            // Попадание в стену/колонну
            for &(min, max) in colliders {
                if proj.pos.x >= min[0]
                    && proj.pos.x <= max[0]
                    && proj.pos.y >= min[1]
                    && proj.pos.y <= max[1]
                    && proj.pos.z >= min[2]
                    && proj.pos.z <= max[2]
                {
                    hit = true;
                    break;
                }
            }
            if !hit {
                survivors.push(proj);
            }
        }
        self.projectiles = survivors;

        // Обновление ИИ врагов
        for enemy in &mut self.enemies {
            if !enemy.alive {
                enemy.respawn_timer -= dt;
                if enemy.respawn_timer <= 0.0 {
                    enemy.alive = true;
                    enemy.hp = enemy.max_hp;
                }
                continue;
            }
            let to_player = Vec3::new(player_pos.x - enemy.pos.x, 0.0, player_pos.z - enemy.pos.z);
            let dist = to_player.length();
            if dist > 2.2 {
                let dir = to_player / dist;
                let next = enemy.pos + dir * enemy.speed * dt;
                enemy.pos.x = next.x.clamp(-28.0, 28.0);
                enemy.pos.z = next.z.clamp(-28.0, 28.0);
            } else {
                // Враг наносит урон вблизи
                let dmg = 12.0 * dt;
                if self.armor > 0.0 {
                    self.armor = (self.armor - dmg * 0.6).max(0.0);
                    self.health = (self.health - dmg * 0.4).max(0.0);
                } else {
                    self.health = (self.health - dmg).max(0.0);
                }
            }
        }
    }

    /// Построить динамический меш для врагов и снарядов
    pub fn build_dynamic_mesh(&self) -> Mesh {
        let mut m = Mesh::empty();

        for enemy in &self.enemies {
            if !enemy.alive {
                continue;
            }
            let p = enemy.pos;
            let hp_ratio = (enemy.hp / enemy.max_hp).clamp(0.0, 1.0);
            let body_col = [0.85, 0.18 + 0.35 * (1.0 - hp_ratio), 0.18];
            let head_col = [0.95, 0.72, 0.2];
            // Туловище Strogg-бота
            m.push_box([p.x - 0.55, 0.0, p.z - 0.55], [p.x + 0.55, 1.5, p.z + 0.55], body_col);
            // Голова
            m.push_box([p.x - 0.32, 1.5, p.z - 0.32], [p.x + 0.32, 2.15, p.z + 0.32], head_col);
        }

        for proj in &self.projectiles {
            let p = proj.pos;
            m.push_box(
                [p.x - 0.18, p.y - 0.18, p.z - 0.18],
                [p.x + 0.18, p.y + 0.18, p.z + 0.18],
                proj.color,
            );
        }

        m
    }
}
