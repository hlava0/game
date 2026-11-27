use std::sync::Arc;
use std::time::Instant;

use engine_core::{Engine, FramePacer, create_demo_scene};
use engine_rhi::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

const DEFAULT_WIDTH: u32 = 1280;
const DEFAULT_HEIGHT: u32 = 720;

struct GameApp {
    window: Option<Arc<Window>>,
    engine: Option<Engine>,
    pacer: FramePacer,
    last_frame: Instant,
}

impl GameApp {
    fn new() -> Self {
        Self {
            window: None,
            engine: None,
            pacer: FramePacer::new(1.0 / 60.0, 0.1, 120),
            last_frame: Instant::now(),
        }
    }
}

impl ApplicationHandler for GameApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Game")
            .with_inner_size(LogicalSize::new(DEFAULT_WIDTH, DEFAULT_HEIGHT));
        let window = Arc::new(event_loop.create_window(attrs).expect("create_window"));
        let size = window.inner_size();
        let w = size.width.max(1);
        let h = size.height.max(1);

        let world = create_demo_scene(w, h);
        let display_handle = window.display_handle().expect("display_handle").as_raw();
        let window_handle = window.window_handle().expect("window_handle").as_raw();
        let engine = Engine::new_with_window(world, w, h, false, display_handle, window_handle)
            .expect("Engine::new_with_window");

        self.window = Some(window);
        self.engine = Some(engine);
        self.last_frame = Instant::now();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(new_size) => {
                if let Some(engine) = self.engine.as_mut() {
                    let _ = engine.resize_swapchain(new_size.width, new_size.height);
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - self.last_frame).as_secs_f32().clamp(0.0001, 0.1);
                self.last_frame = now;
                let _ = self.pacer.begin_frame(dt as f64);

                if let Some(engine) = self.engine.as_mut() {
                    match engine.render_frame_to_swapchain(dt) {
                        Ok((_, true)) => {
                            if let Some(win) = self.window.as_ref() {
                                let sz = win.inner_size();
                                let _ = engine.resize_swapchain(sz.width, sz.height);
                            }
                        }
                        Ok(_) => {}
                        Err(err) => {
                            eprintln!("Frame error: {err}");
                        }
                    }
                }
                if let Some(win) = self.window.as_ref() {
                    win.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().expect("EventLoop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = GameApp::new();
    event_loop.run_app(&mut app).expect("run_app");
}
