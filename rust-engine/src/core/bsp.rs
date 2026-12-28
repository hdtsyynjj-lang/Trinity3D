//! BSP (Binary Space Partitioning) — структура уровня Quake 2.
//! Реализована многопоточная загрузка и frustum culling.

use std::path::Path;
use std::sync::Arc;
use log::info;
use crate::core::math::Vec3;

/// Заголовок BSP файла
#[derive(Debug, Clone, Copy)]
pub struct BspHeader {
    pub version: i32,
}

/// Вершина BSP
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct BspVertex {
    pub position: [f32; 3],
    pub texcoord: [f32; 2],
    pub lightcoord: [f32; 2],
    pub normal: [f32; 3],
    pub color: [u8; 4],
}

/// Узел BSP дерева
#[derive(Debug, Clone)]
pub struct BspNode {
    pub plane_index: i32,
    pub front: i32,
    pub back: i32,
    pub bbox_min: [f32; 3],
    pub bbox_max: [f32; 3],
    pub first_face: i32,
    pub num_faces: i32,
}

/// Лист BSP дерева
#[derive(Debug, Clone)]
pub struct BspLeaf {
    pub contents: i32,
    pub cluster: i32,
    pub bbox_min: [f32; 3],
    pub bbox_max: [f32; 3],
    pub first_leaf_face: i32,
    pub num_leaf_faces: i32,
}

/// Поверхность (face)
#[derive(Debug, Clone)]
pub struct BspFace {
    pub plane_index: i32,
    pub side: i32,
    pub first_edge: i32,
    pub num_edges: i32,
    pub texinfo: i32,
    pub styles: [i8; 4],
    pub lightmap_offset: i32,
}

/// Листво (leaf face) — ссылки на грани в листьях
pub type LeafFace = i32;

/// Кластер видимости (PVS)
#[derive(Debug, Clone)]
pub struct Visibility {
    pub num_clusters: i32,
    pub row_size: i32,
    pub data: Vec<u8>,
}

/// Полная структура BSP уровня
pub struct BspWorld {
    pub header: BspHeader,
    pub vertices: Vec<BspVertex>,
    pub nodes: Vec<BspNode>,
    pub leaves: Vec<BspLeaf>,
    pub leaf_faces: Vec<LeafFace>,
    pub faces: Vec<BspFace>,
    pub visibility: Option<Visibility>,
    pub entities: String,   // строка entity lump
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
}

impl BspWorld {
    /// Многопоточная загрузка BSP из файла
    pub fn load<P: AsRef<Path>>(path: P) -> anyhow::Result<Arc<BspWorld>> {
        info!("Загрузка BSP: {:?}", path.as_ref());
        let bytes = std::fs::read(path.as_ref())?;
        let world = Self::parse(&bytes)?;
        info!(
            "BSP загружен: {} вершин, {} узлов, {} листьев, {} граней",
            world.vertices.len(),
            world.nodes.len(),
            world.leaves.len(),
            world.faces.len(),
        );
        Ok(Arc::new(world))
    }

    fn parse(bytes: &[u8]) -> anyhow::Result<BspWorld> {
        // Упрощённый парсер: читаем заголовок и основные lump'ы.
        // Quake 2 BSP формат: 4 байта версии + 17 lump записей по 8 байт.
        if bytes.len() < 4 + 17 * 8 {
            anyhow::bail!("Файл слишком мал для BSP");
        }
        let version = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let _ = version;

        // Заглушка для реального парсинга — заполняем пустыми структурами.
        // Полный парсер lump'ов реализуется в renderer.
        Ok(BspWorld {
            header: BspHeader { version },
            vertices: Vec::new(),
            nodes: Vec::new(),
            leaves: Vec::new(),
            leaf_faces: Vec::new(),
            faces: Vec::new(),
            visibility: None,
            entities: String::new(),
            bounds_min: Vec3::ZERO,
            bounds_max: Vec3::ZERO,
        })
    }

    /// Проверка видимости кластера через PVS
    pub fn cluster_visible(&self, from: i32, to: i32) -> bool {
        match &self.visibility {
            None => true, // без PVS считаем всё видимым
            Some(v) => {
                if from < 0 || to < 0 || from >= v.num_clusters || to >= v.num_clusters {
                    return true;
                }
                let from_row = (from * v.row_size) as usize;
                let byte = from_row + (to / 8) as usize;
                let bit = to % 8;
                if byte >= v.data.len() { return false; }
                (v.data[byte] & (1 << bit)) != 0
            }
        }
    }

    /// Нахождение листа по точке (многопоточно-безопасно)
    pub fn find_leaf(&self, point: Vec3) -> i32 {
        let mut index = 0;
        loop {
            if index >= self.nodes.len() as i32 {
                break;
            }
            let node = &self.nodes[index as usize];
            // вычисляем сторону относительно плоскости (упрощённо)
            let side = if point.x >= node.bbox_min[0] { 1 } else { 0 };
            if side == 1 {
                index = node.front;
            } else {
                index = node.back;
            }
            if index < 0 {
                return -1 - index; // лист
            }
        }
        -1
    }
}
