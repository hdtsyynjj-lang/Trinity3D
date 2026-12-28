//! Система консольных переменных (cvar) — как в Quake 2, но на Rust.

use std::collections::HashMap;
use std::sync::RwLock;
use std::fmt;

#[derive(Debug, Clone)]
pub enum CvarValue {
    String(String),
    Integer(i64),
    Float(f32),
    Boolean(bool),
}

impl CvarValue {
    pub fn as_string(&self) -> String {
        match self {
            CvarValue::String(s) => s.clone(),
            CvarValue::Integer(i) => i.to_string(),
            CvarValue::Float(f) => f.to_string(),
            CvarValue::Boolean(b) => b.to_string(),
        }
    }

    pub fn as_f32(&self) -> f32 {
        match self {
            CvarValue::String(s) => s.parse().unwrap_or(0.0),
            CvarValue::Integer(i) => *i as f32,
            CvarValue::Float(f) => *f,
            CvarValue::Boolean(b) => if *b { 1.0 } else { 0.0 },
        }
    }

    pub fn as_i64(&self) -> i64 {
        match self {
            CvarValue::String(s) => s.parse().unwrap_or(0),
            CvarValue::Integer(i) => *i,
            CvarValue::Float(f) => *f as i64,
            CvarValue::Boolean(b) => if *b { 1 } else { 0 },
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            CvarValue::String(s) => s == "1" || s == "true" || s == "on",
            CvarValue::Integer(i) => *i != 0,
            CvarValue::Float(f) => *f != 0.0,
            CvarValue::Boolean(b) => *b,
        }
    }
}

impl fmt::Display for CvarValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_string())
    }
}

#[derive(Debug, Clone)]
pub struct Cvar {
    pub name: String,
    pub value: CvarValue,
    pub default: CvarValue,
    pub flags: u32,
    pub modified: bool,
}

/// Коллекция cvar'ов
pub struct CvarSystem {
    cvars: RwLock<HashMap<String, Cvar>>,
}

impl CvarSystem {
    pub fn new() -> Self {
        Self { cvars: RwLock::new(HashMap::new()) }
    }

    pub fn register(&self, name: &str, default: CvarValue, flags: u32) -> CvarValue {
        let mut cvars = self.cvars.write().unwrap();
        if let Some(existing) = cvars.get(name) {
            return existing.value.clone();
        }
        let cvar = Cvar {
            name: name.to_string(),
            value: default.clone(),
            default,
            flags,
            modified: false,
        };
        cvars.insert(name.to_string(), cvar);
        cvars.get(name).unwrap().value.clone()
    }

    pub fn set(&self, name: &str, value: CvarValue) {
        let mut cvars = self.cvars.write().unwrap();
        if let Some(cvar) = cvars.get_mut(name) {
            cvar.value = value;
            cvar.modified = true;
        }
    }

    pub fn get(&self, name: &str) -> Option<CvarValue> {
        let cvars = self.cvars.read().unwrap();
        cvars.get(name).map(|c| c.value.clone())
    }

    pub fn get_float(&self, name: &str) -> f32 {
        self.get(name).map(|v| v.as_f32()).unwrap_or(0.0)
    }

    pub fn get_int(&self, name: &str) -> i64 {
        self.get(name).map(|v| v.as_i64()).unwrap_or(0)
    }

    pub fn get_string(&self, name: &str) -> String {
        self.get(name).map(|v| v.as_string()).unwrap_or_default()
    }

    pub fn get_bool(&self, name: &str) -> bool {
        self.get(name).map(|v| v.as_bool()).unwrap_or(false)
    }

    /// Вывести список (для консоли)
    pub fn list(&self) -> Vec<(String, String)> {
        let cvars = self.cvars.read().unwrap();
        cvars.iter().map(|(k, v)| (k.clone(), v.value.as_string())).collect()
    }
}

impl Default for CvarSystem {
    fn default() -> Self { Self::new() }
}
