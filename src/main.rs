mod engine;
mod renderer;
mod math;
mod input;
mod scene;
mod c_script;

use engine::Engine;
use log::info;

#[tokio::main]
async fn main() {
    env_logger::init();
    info!("Initializing JarEngine 3D Game Engine");
    
    let mut engine = Engine::new().await;
    engine.run().await;
}
