//! Файловая система Quake 2 (PAK-архивы и папки).
//! Поддержка pak0.pak ... pakN.pak и распакованных папок.
//! Многопоточное чтение через атомарные Arc ссылки.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use log::info;

#[derive(Debug, Clone)]
pub struct PakHeader {
    pub magic: [u8; 4], // "PACK"
    pub dir_offset: i32,
    pub dir_length: i32,
}

#[derive(Debug, Clone)]
pub struct PakEntry {
    pub name: String,
    pub offset: i32,
    pub length: i32,
}

pub struct PakArchive {
    pub path: PathBuf,
    pub entries: HashMap<String, PakEntry>,
    data: Arc<parking_lot::Mutex<std::fs::File>>,
}

impl PakArchive {
    pub fn open(path: PathBuf) -> anyhow::Result<Self> {
        let mut file = std::fs::File::open(&path)?;
        let mut magic = [0u8; 4];
        file.read_exact(&mut magic)?;
        if &magic != b"PACK" {
            anyhow::bail!("Не PAK архив: {:?}", path);
        }
        let mut buf = [0u8; 8];
        file.read_exact(&mut buf)?;
        let dir_offset = i32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
        let dir_length = i32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]);
        let num_entries = dir_length / 64;

        file.seek(SeekFrom::Start(dir_offset as u64))?;
        let mut entries = HashMap::new();
        for _ in 0..num_entries {
            let mut name_buf = [0u8; 56];
            file.read_exact(&mut name_buf)?;
            let name = String::from_utf8_lossy(&name_buf)
                .trim_end_matches('\0')
                .to_string();
            let mut meta = [0u8; 8];
            file.read_exact(&mut meta)?;
            let offset = i32::from_le_bytes([meta[0], meta[1], meta[2], meta[3]]);
            let length = i32::from_le_bytes([meta[4], meta[5], meta[6], meta[7]]);
            entries.insert(name.clone(), PakEntry { name, offset, length });
        }

        Ok(Self {
            path,
            entries,
            data: Arc::new(parking_lot::Mutex::new(file)),
        })
    }

    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        let entry = self.entries.get(name)?;
        let mut file = self.data.lock();
        file.seek(SeekFrom::Start(entry.offset as u64)).ok()?;
        let mut buf = vec![0u8; entry.length as usize];
        file.read_exact(&mut buf).ok()?;
        Some(buf)
    }
}

/// Файловая система игры
pub struct FileSystem {
    paks: Vec<PakArchive>,
    base_dir: PathBuf,
}

impl FileSystem {
    pub fn new(base_dir: PathBuf) -> Self {
        let mut fs = Self {
            paks: Vec::new(),
            base_dir,
        };
        fs.scan_paks();
        fs
    }

    fn scan_paks(&mut self) {
        // Ищем pak файлы в baseq2
        let mut dir = self.base_dir.clone();
        dir.push("baseq2");
        if dir.exists() {
            for entry in std::fs::read_dir(&dir).unwrap_or_else(|_| std::fs::read_dir(".").unwrap()) {
                if let Ok(e) = entry {
                    let p = e.path();
                    if p.extension().map(|x| x == "pak").unwrap_or(false) {
                        if let Ok(pak) = PakArchive::open(p.clone()) {
                            info!("Открыт PAK: {:?} ({} файлов)", p, pak.entries.len());
                            self.paks.push(pak);
                        }
                    }
                }
            }
        }
    }

    /// Чтение файла: сначала из папки, потом из PAK
    pub fn read(&self, name: &str) -> Option<Vec<u8>> {
        let mut path = self.base_dir.clone();
        path.push(name);
        if path.exists() {
            if let Ok(data) = std::fs::read(&path) {
                return Some(data);
            }
        }
        for pak in &self.paks {
            if let Some(data) = pak.read(name) {
                return Some(data);
            }
        }
        None
    }

    pub fn exists(&self, name: &str) -> bool {
        let mut path = self.base_dir.clone();
        path.push(name);
        if path.exists() { return true; }
        self.paks.iter().any(|p| p.entries.contains_key(name))
    }

    pub fn list_paks(&self) -> Vec<String> {
        self.paks.iter().map(|p| p.path.to_string_lossy().to_string()).collect()
    }
}
