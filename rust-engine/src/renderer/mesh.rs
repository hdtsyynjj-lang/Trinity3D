//! Базовые структуры мешей и вершин для wgpu.

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub uv: [f32; 2],
}

impl Vertex {
    pub const ATTRS: [wgpu::VertexAttribute; 3] =
        wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];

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
    pub fn quad() -> Self {
        Self {
            vertices: vec![
                Vertex { position: [-0.5, -0.5, 0.0], color: [0.9, 0.3, 0.1], uv: [0.0, 1.0] },
                Vertex { position: [ 0.5, -0.5, 0.0], color: [0.9, 0.6, 0.1], uv: [1.0, 1.0] },
                Vertex { position: [ 0.5,  0.5, 0.0], color: [0.2, 0.6, 0.9], uv: [1.0, 0.0] },
                Vertex { position: [-0.5,  0.5, 0.0], color: [0.2, 0.9, 0.5], uv: [0.0, 0.0] },
            ],
            indices: vec![0, 1, 2, 2, 3, 0],
        }
    }
}
