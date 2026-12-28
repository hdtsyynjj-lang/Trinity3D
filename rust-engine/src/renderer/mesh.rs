//! 3D-меши и генератор арены в стиле Quake 2 для wgpu.

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
    pub uv: [f32; 2],
}

impl Vertex {
    pub const ATTRS: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
        0 => Float32x3,
        1 => Float32x3,
        2 => Float32x3,
        3 => Float32x2
    ];

    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRS,
        }
    }
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn empty() -> Self {
        Self {
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn push_quad(
        &mut self,
        p0: [f32; 3],
        p1: [f32; 3],
        p2: [f32; 3],
        p3: [f32; 3],
        normal: [f32; 3],
        color: [f32; 3],
        u_scale: f32,
        v_scale: f32,
    ) {
        let base = self.vertices.len() as u32;
        self.vertices.push(Vertex { position: p0, normal, color, uv: [0.0, 0.0] });
        self.vertices.push(Vertex { position: p1, normal, color, uv: [u_scale, 0.0] });
        self.vertices.push(Vertex { position: p2, normal, color, uv: [u_scale, v_scale] });
        self.vertices.push(Vertex { position: p3, normal, color, uv: [0.0, v_scale] });
        self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Добавить прямоугольный параллелепипед (AABB)
    pub fn push_box(&mut self, min: [f32; 3], max: [f32; 3], color: [f32; 3]) {
        let [x0, y0, z0] = min;
        let [x1, y1, z1] = max;
        let dx = (x1 - x0).max(1.0) * 0.5;
        let dy = (y1 - y0).max(1.0) * 0.5;
        let dz = (z1 - z0).max(1.0) * 0.5;

        // +Z (front)
        self.push_quad([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [0.0, 0.0, 1.0], color, dx, dy);
        // -Z (back)
        self.push_quad([x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [0.0, 0.0, -1.0], color, dx, dy);
        // +X (right)
        self.push_quad([x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [1.0, 0.0, 0.0], color, dz, dy);
        // -X (left)
        self.push_quad([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0], [-1.0, 0.0, 0.0], color, dz, dy);
        // +Y (top)
        self.push_quad([x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0], [0.0, 1.0, 0.0], color, dx, dz);
        // -Y (bottom)
        self.push_quad([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], [0.0, -1.0, 0.0], color, dx, dz);
    }

    /// Построить игровую 3D-арену в индустриальной палитре Quake 2
    pub fn quake_arena() -> (Self, Vec<([f32; 3], [f32; 3])>) {
        let mut m = Self::empty();
        let mut colliders: Vec<([f32; 3], [f32; 3])> = Vec::new();

        let s = 30.0_f32; // полуширина арены
        let h = 10.0_f32; // высота стен

        let floor_col = [0.22, 0.24, 0.26];
        let ceil_col = [0.14, 0.15, 0.17];
        let wall_col = [0.34, 0.30, 0.26];
        let pillar_col = [0.42, 0.34, 0.24];
        let crate_col = [0.55, 0.35, 0.16];

        // Пол
        m.push_quad([-s, 0.0, s], [s, 0.0, s], [s, 0.0, -s], [-s, 0.0, -s], [0.0, 1.0, 0.0], floor_col, 15.0, 15.0);
        // Потолок
        m.push_quad([-s, h, -s], [s, h, -s], [s, h, s], [-s, h, s], [0.0, -1.0, 0.0], ceil_col, 15.0, 15.0);

        // 4 внешние стены
        let walls = [
            ([-s - 1.0, 0.0, -s], [-s, h, s]),
            ([s, 0.0, -s], [s + 1.0, h, s]),
            ([-s, 0.0, -s - 1.0], [s, h, -s]),
            ([-s, 0.0, s], [s, h, s + 1.0]),
        ];
        for (min, max) in walls {
            m.push_box(min, max, wall_col);
            colliders.push((min, max));
        }

        // 4 колонны
        let pillars = [
            ([-14.0, 0.0, -14.0], [-10.0, h, -10.0]),
            ([10.0, 0.0, -14.0], [14.0, h, -10.0]),
            ([-14.0, 0.0, 10.0], [-10.0, h, 14.0]),
            ([10.0, 0.0, 10.0], [14.0, h, 14.0]),
        ];
        for (min, max) in pillars {
            m.push_box(min, max, pillar_col);
            colliders.push((min, max));
        }

        // Центральный подиум / укрытия
        let crates = [
            ([-3.0, 0.0, -3.0], [3.0, 1.5, 3.0]),
            ([-22.0, 0.0, -2.0], [-19.0, 2.2, 2.0]),
            ([19.0, 0.0, -2.0], [22.0, 2.2, 2.0]),
            ([-2.0, 0.0, -22.0], [2.0, 2.2, -19.0]),
            ([-2.0, 0.0, 19.0], [2.0, 2.2, 22.0]),
        ];
        for (min, max) in crates {
            m.push_box(min, max, crate_col);
            colliders.push((min, max));
        }

        (m, colliders)
    }
}
