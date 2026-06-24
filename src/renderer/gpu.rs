use wgpu::*;
use winit::event_loop::EventLoop;
use crate::engine::window::GameWindow;
use log::info;

pub struct Renderer {
    device: Device,
    queue: Queue,
    surface: Surface,
    config: SurfaceConfiguration,
}

impl Renderer {
    pub async fn new(event_loop: &EventLoop<()>) -> Self {
        info!("Initializing GPU renderer with WGPU");
        
        let game_window = GameWindow::new(event_loop);
        let instance = Instance::new(Default::default());
        let surface = unsafe { instance.create_surface(&game_window.window) }
            .expect("Failed to create surface");
        
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback: false,
            })
            .await
            .expect("Failed to find GPU adapter");
        
        let (device, queue) = adapter
            .request_device(
                &DeviceDescriptor {
                    label: Some("JarEngine Device"),
                    required_features: Features::empty(),
                    required_limits: Limits::default(),
                },
                None,
            )
            .await
            .expect("Failed to create device");
        
        let surface_caps = surface.get_capabilities(&adapter);
        let config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: surface_caps.formats[0],
            width: 1280,
            height: 720,
            present_mode: PresentMode::Fifo,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
        };
        
        surface.configure(&device, &config);
        
        info!("GPU renderer initialized successfully");
        
        Renderer {
            device,
            queue,
            surface,
            config,
        }
    }
    
    pub fn render(&self) {
        info!("Rendering frame");
    }
}
