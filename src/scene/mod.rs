use crate::renderer::mesh::Mesh;
use log::info;

pub struct GameObject {
    pub name: String,
    pub mesh: Option<Mesh>,
    pub active: bool,
}

pub struct Scene {
    pub game_objects: Vec<GameObject>,
}

impl Scene {
    pub fn new() -> Self {
        info!("Creating new scene");
        Scene {
            game_objects: Vec::new(),
        }
    }
    
    pub fn add_game_object(&mut self, name: &str, mesh: Mesh) {
        info!("Adding game object to scene: {}", name);
        self.game_objects.push(GameObject {
            name: name.to_string(),
            mesh: Some(mesh),
            active: true,
        });
    }
    
    pub fn update(&mut self) {
        for obj in &mut self.game_objects {
            if obj.active {
                // Update game object logic
            }
        }
    }
}
