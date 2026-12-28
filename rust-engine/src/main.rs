//! Trinity3D — современный ремейк Quake 2 на Rust.
//!
//! Многопоточная архитектура:
//! - Главный поток: оконная система (winit) + ввод
//! - Render-поток: wgpu рендер
//! - Logic-поток: игровая логика, физика, AI
//! - Audio-поток: звук (cpal)
//! - Net-поток: сеть (tokio)
//! - Worker-пул (rayon): параллельная обработка чанков мира, частиц, света

mod core;
mod renderer;
mod client;
mod server;
mod game;
mod audio;
mod net;
mod ui;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use anyhow::Result;
use log::info;

use core::config::GameConfig;
use core::threadpool::ThreadPool;
use core::events::EventBus;
use client::app::App;
use ui::i18n::Locale;

fn main() -> Result<()> {
    env_logger::init();

    info!("=== Trinity3D v1.0.0 (Rust) ===");
    info!("Запуск на {}", std::env::consts::OS);

    // Загрузка конфигурации
    let config = GameConfig::load_or_default();
    info!("Конфигурация загружена: {:?}", config);

    // Локаль
    let locale = Locale::from_config(&config);
    info!("Локаль: {}", locale.name());

    // Пул потоков для параллельных задач
    let pool = ThreadPool::new(config.thread_count);
    info!("Пул потоков: {} воркеров", pool.worker_count());

    // Шина событий (межпоточная коммуникация)
    let event_bus = Arc::new(EventBus::new());

    // Флаг завершения
    let running = Arc::new(AtomicBool::new(true));

    // Запуск приложения (winit event loop в главном потоке)
    let app = App::new(config, locale, pool, event_bus, running.clone())?;
    app.run()?;

    running.store(false, Ordering::SeqCst);
    info!("Trinity3D завершил работу");
    Ok(())
}
