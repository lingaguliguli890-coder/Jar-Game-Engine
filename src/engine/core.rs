use crate::renderer::Renderer;
use crate::input::InputManager;
use crate::scene::Scene;
use crate::c_script::ScriptEngine;
use winit::event_loop::EventLoop;
use log::info;

pub struct Engine {
    renderer: Renderer,
    input_manager: InputManager,
    scene: Scene,
    script_engine: ScriptEngine,
}

impl Engine {
    pub async fn new() -> Self {
        info!("Creating engine core");
        let event_loop = EventLoop::new();
        let renderer = Renderer::new(&event_loop).await;
        let input_manager = InputManager::new();
        let scene = Scene::new();
        let script_engine = ScriptEngine::new();
        
        Engine {
            renderer,
            input_manager,
            scene,
            script_engine,
        }
    }
    
    pub async fn run(&mut self) {
        info!("Starting engine main loop");
        // Main game loop will be implemented here
    }
}
