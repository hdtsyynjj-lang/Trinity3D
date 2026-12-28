//! Многопоточный пул потоков.
//! Используется для параллельной обработки:
//! - чанков мира (BSP)
//! - частиц
//! - освещения
//! - AI монстров
//! - сетевых пакетов

use std::sync::Arc;
use rayon::ThreadPoolBuilder;
use log::info;

pub struct ThreadPool {
    pool: rayon::ThreadPool,
    worker_count: usize,
}

impl ThreadPool {
    pub fn new(worker_count: usize) -> Self {
        let count = if worker_count == 0 {
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(4)
        } else {
            worker_count
        };

        let pool = ThreadPoolBuilder::new()
            .num_threads(count)
            .thread_name(|i| format!("trinity-worker-{}", i))
            .build()
            .expect("Не удалось создать пул потоков");

        info!("Создан пул потоков: {} воркеров", count);

        Self {
            pool,
            worker_count: count,
        }
    }

    pub fn worker_count(&self) -> usize {
        self.worker_count
    }

    /// Выполнить задачу в пуле
    pub fn spawn<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.pool.spawn(f);
    }

    /// Параллельная итерация (rayon)
    pub fn par_iter<T, F>(&self, data: &[T], f: F)
    where
        T: Sync,
        F: Fn(&T) + Sync + Send,
    {
        use rayon::prelude::*;
        data.par_iter().for_each(f);
    }

    /// Параллельная мутабельная итерация
    pub fn par_iter_mut<T, F>(&self, data: &mut [T], f: F)
    where
        T: Send,
        F: Fn(&mut T) + Sync + Send,
    {
        use rayon::prelude::*;
        data.par_iter_mut().for_each(f);
    }

    /// Параллельный сбор результатов
    pub fn par_map<T, U, F>(&self, data: &[T], f: F) -> Vec<U>
    where
        T: Sync,
        U: Send,
        F: Fn(&T) -> U + Sync + Send,
    {
        use rayon::prelude::*;
        data.par_iter().map(f).collect()
    }

    /// Параллельная редукция
    pub fn par_reduce<T, F, R>(&self, data: &[T], identity: T, fold_fn: F, reduce_fn: R) -> T
    where
        T: Send + Sync + Clone,
        F: Fn(T, &T) -> T + Sync + Send,
        R: Fn(T, T) -> T + Sync + Send,
    {
        use rayon::prelude::*;
        data.par_iter()
            .fold(|| identity.clone(), |acc, x| fold_fn(acc, x))
            .reduce(|| identity.clone(), reduce_fn)
    }

    /// Доступ к внутреннему rayon пулу
    pub fn inner(&self) -> &rayon::ThreadPool {
        &self.pool
    }

    /// Выполнить в контексте пула (scope)
    pub fn scope<'env, F, R>(&self, f: F) -> R
    where
        F: FnOnce(&rayon::Scope<'env>) -> R + Send,
        R: Send,
    {
        self.pool.scope(f)
    }
}

/// Многопоточный рендер-воркер для обработки чанков мира
pub struct RenderWorkers {
    pool: Arc<ThreadPool>,
}

impl RenderWorkers {
    pub fn new(pool: Arc<ThreadPool>) -> Self {
        Self { pool }
    }

    /// Параллельная обработка видимых чанков (frustum culling + сортировка)
    pub fn process_chunks<T: Send + Sync>(&self, chunks: &mut [T], cull_fn: impl Fn(&T) -> bool + Sync) {
        use rayon::prelude::*;
        chunks.par_iter_mut().for_each(|chunk| {
            if !cull_fn(chunk) {
                // chunk вне frustum — пометить как невидимый
            }
        });
    }

    /// Параллельное обновление частиц
    pub fn update_particles<T: Send>(&self, particles: &mut [T], dt: f32, update_fn: impl Fn(&mut T, f32) + Sync) {
        use rayon::prelude::*;
        particles.par_iter_mut().for_each(|p| update_fn(p, dt));
    }

    /// Параллельное обновление AI
    pub fn update_ai<T: Send>(&self, entities: &mut [T], dt: f32, ai_fn: impl Fn(&mut T, f32) + Sync) {
        use rayon::prelude::*;
        entities.par_iter_mut().for_each(|e| ai_fn(e, dt));
    }
}

/// Канал для межпоточной коммуникации
pub struct Channel<T> {
    sender: crossbeam_channel::Sender<T>,
    receiver: crossbeam_channel::Receiver<T>,
}

impl<T> Channel<T> {
    pub fn new() -> Self {
        let (sender, receiver) = crossbeam_channel::unbounded();
        Self { sender, receiver }
    }

    pub fn sender(&self) -> crossbeam_channel::Sender<T> {
        self.sender.clone()
    }

    pub fn receiver(&self) -> crossbeam_channel::Receiver<T> {
        self.receiver.clone()
    }

    pub fn send(&self, msg: T) -> Result<(), crossbeam_channel::SendError<T>> {
        self.sender.send(msg)
    }

    pub fn try_recv(&self) -> Result<T, crossbeam_channel::TryRecvError> {
        self.receiver.try_recv()
    }

    pub fn recv(&self) -> Result<T, crossbeam_channel::RecvError> {
        self.receiver.recv()
    }
}
