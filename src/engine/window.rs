use winit::window::{Window, WindowBuilder};
use winit::event_loop::EventLoop;
use log::info;

pub struct GameWindow {
    pub window: Window,
}

impl GameWindow {
    pub fn new(event_loop: &EventLoop<()>) -> Self {
        info!("Creating game window");
        let window = WindowBuilder::new()
            .with_title("JarEngine - 3D Game Engine")
            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0))
            .build(event_loop)
            .expect("Failed to create window");
        
        GameWindow { window }
    }
}
