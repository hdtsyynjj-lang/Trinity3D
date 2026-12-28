//! Главное приложение Trinity3D (winit + wgpu + арена + оружие + враги).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use anyhow::Result;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use crate::client::input::InputState;
use crate::core::config::GameConfig;
use crate::core::events::EventBus;
use crate::core::math::Vec3;
use crate::core::pmove::Pmove;
use crate::core::threadpool::ThreadPool;
use crate::game::{GameWorld, WeaponKind};
use crate::renderer::camera::Camera;
use crate::renderer::gpu::GpuRenderer;
use crate::ui::cursor::CursorState;
use crate::ui::i18n::Locale;
use crate::ui::menu::MainMenu;

pub struct App {
    config: GameConfig,
    locale: Locale,
    _pool: ThreadPool,
    _event_bus: Arc<EventBus>,
    running: Arc<AtomicBool>,
    window: Option<Arc<Window>>,
    renderer: Option<GpuRenderer>,
    camera: Camera,
    pmove: Pmove,
    world: GameWorld,
    input: InputState,
    menu: MainMenu,
    cursor: CursorState,
    firing: bool,
    last_frame: Instant,
    title_timer: f32,
}

impl App {
    pub fn new(
        config: GameConfig,
        locale: Locale,
        pool: ThreadPool,
        event_bus: Arc<EventBus>,
        running: Arc<AtomicBool>,
    ) -> Result<Self> {
        let mut camera = Camera::default();
        camera.fov_deg = config.fov;
        camera.position = Vec3::new(0.0, 1.8, 12.0);
        let (w, h) = config.resolution.width_height();
        camera.set_resolution(w, h);

        let mut pmove = Pmove::new();
        pmove.state.origin = camera.position;
        pmove.state.on_ground = true;
        pmove.speed = 11.0;
        pmove.gravity = 24.0;
        pmove.jump_velocity = 9.5;
        pmove.friction = 7.0;

        let input = InputState::new(config.mouse_sensitivity, config.mouse_invert_y);

        Ok(Self {
            config,
            locale,
            _pool: pool,
            _event_bus: event_bus,
            running,
            window: None,
            renderer: None,
            camera,
            pmove,
            world: GameWorld::new("q2dm1_arena"),
            input,
            menu: MainMenu::default(),
            cursor: CursorState::default(),
            firing: false,
            last_frame: Instant::now(),
            title_timer: 0.0,
        })
    }

    pub fn run(mut self) -> Result<()> {
        let event_loop = EventLoop::new()?;
        event_loop.set_control_flow(ControlFlow::Poll);
        event_loop.run_app(&mut self)?;
        Ok(())
    }

    fn toggle_menu(&mut self) {
        self.menu.visible = !self.menu.visible;
        if let Some(window) = &self.window {
            if self.menu.visible {
                self.firing = false;
                self.cursor.enter_menu();
                window.set_cursor_visible(true);
                let _ = window.set_cursor_grab(CursorGrabMode::None);
            } else {
                self.cursor.enter_game();
                window.set_cursor_visible(false);
                let _ = window.set_cursor_grab(CursorGrabMode::Confined);
            }
        }
    }

    fn update_title(&self) {
        if let Some(window) = &self.window {
            let weapon = match self.world.weapon {
                WeaponKind::Blaster => "Blaster",
                WeaponKind::Shotgun => "Shotgun",
                WeaponKind::RocketLauncher => "Rocket",
            };
            let title = if self.menu.visible {
                format!(
                    "Trinity3D [{}] | Нажмите ENTER или ESC чтобы играть | WASD + Мышь + ЛКМ",
                    self.locale.name()
                )
            } else {
                format!(
                    "Trinity3D | HP: {:.0} | Armor: {:.0} | Ammo: {} | Frags: {} | [{}]",
                    self.world.health,
                    self.world.armor,
                    self.world.ammo,
                    self.world.frags,
                    weapon,
                )
            };
            window.set_title(&title);
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let (w, h) = self.config.resolution.width_height();
        let attrs = Window::default_attributes()
            .with_title(format!("Trinity3D — {} (Rust)", self.locale.name()))
            .with_inner_size(LogicalSize::new(w, h));
        let window = Arc::new(event_loop.create_window(attrs).expect("create_window"));
        let renderer = pollster::block_on(GpuRenderer::new(window.clone(), &self.camera))
            .expect("GpuRenderer::new");
        self.window = Some(window);
        self.renderer = Some(renderer);
        self.last_frame = Instant::now();
        self.update_title();
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if !self.menu.visible {
            if let DeviceEvent::MouseMotion { delta: (dx, dy) } = event {
                self.input.add_mouse_delta(dx, dy);
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.running.store(false, Ordering::SeqCst);
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                self.camera.set_resolution(size.width, size.height);
                if let Some(r) = &mut self.renderer {
                    r.resize(size.width, size.height);
                }
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                if !self.menu.visible {
                    self.firing = state == ElementState::Pressed;
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    let pressed = event.state == ElementState::Pressed;
                    if code == KeyCode::Escape && pressed {
                        self.toggle_menu();
                        self.update_title();
                    } else if self.menu.visible && pressed {
                        match code {
                            KeyCode::ArrowUp => self.menu.move_up(),
                            KeyCode::ArrowDown => self.menu.move_down(),
                            KeyCode::Enter => {
                                if self.menu.selected_id() == Some("quit") {
                                    event_loop.exit();
                                } else {
                                    self.toggle_menu();
                                    self.update_title();
                                }
                            }
                            _ => {}
                        }
                    } else {
                        if pressed {
                            match code {
                                KeyCode::Digit1 => self.world.weapon = WeaponKind::Blaster,
                                KeyCode::Digit2 => self.world.weapon = WeaponKind::Shotgun,
                                KeyCode::Digit3 => self.world.weapon = WeaponKind::RocketLauncher,
                                _ => {}
                            }
                        }
                        self.input.set_key(code, pressed);
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - self.last_frame).as_secs_f32().min(0.05);
                self.last_frame = now;

                if let Some(r) = &mut self.renderer {
                    if !self.menu.visible {
                        let (yaw, pitch) = self.input.take_look_delta();
                        self.camera.rotate(yaw, pitch);
                        self.pmove.state.angles = self.camera.angles;
                        self.pmove.cmd = self.input.build_user_cmd();
                        self.pmove.update(dt);

                        let resolved = GameWorld::resolve_player_pos(
                            self.pmove.state.origin,
                            0.65,
                            r.colliders(),
                        );
                        if (resolved.y - 1.8).abs() < 0.01 && self.pmove.state.velocity.y <= 0.0 {
                            self.pmove.state.on_ground = true;
                            self.pmove.state.velocity.y = 0.0;
                        }
                        self.pmove.state.origin = resolved;
                        self.camera.position = resolved;

                        if self.firing {
                            self.world.fire(self.camera.position, self.camera.angles.forward());
                        }

                        self.world.tick(dt, self.camera.position, r.colliders());
                    }

                    let dyn_mesh = self.world.build_dynamic_mesh();
                    if let Err(wgpu::SurfaceError::Lost) = r.render(&self.camera, &dyn_mesh) {
                        let (w, h) = self.config.resolution.width_height();
                        r.resize(w, h);
                    }
                }

                self.title_timer += dt;
                if self.title_timer > 0.15 {
                    self.title_timer = 0.0;
                    self.update_title();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }
}
