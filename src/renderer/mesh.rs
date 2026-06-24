use glam::Vec3;
use log::info;

#[derive(Clone, Debug)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: [f32; 2],
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub name: String,
}

impl Mesh {
    pub fn new(name: &str) -> Self {
        info!("Creating mesh: {}", name);
        Mesh {
            vertices: Vec::new(),
            indices: Vec::new(),
            name: name.to_string(),
        }
    }
    
    pub fn cube() -> Self {
        info!("Creating cube mesh");
        let mut mesh = Mesh::new("Cube");
        
        // Define cube vertices
        mesh.vertices = vec![
            Vertex { position: Vec3::new(-0.5, -0.5, -0.5), normal: Vec3::NEG_Z, uv: [0.0, 0.0] },
            Vertex { position: Vec3::new(0.5, -0.5, -0.5), normal: Vec3::NEG_Z, uv: [1.0, 0.0] },
            Vertex { position: Vec3::new(0.5, 0.5, -0.5), normal: Vec3::NEG_Z, uv: [1.0, 1.0] },
            Vertex { position: Vec3::new(-0.5, 0.5, -0.5), normal: Vec3::NEG_Z, uv: [0.0, 1.0] },
        ];
        
        mesh.indices = vec![0, 1, 2, 0, 2, 3];
        mesh
    }
}
