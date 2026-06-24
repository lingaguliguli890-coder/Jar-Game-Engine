use std::collections::HashSet;
use winit::event::VirtualKeyCode;
use log::info;

pub struct InputManager {
    keys_pressed: HashSet<VirtualKeyCode>,
    keys_released: HashSet<VirtualKeyCode>,
}

impl InputManager {
    pub fn new() -> Self {
        info!("Initializing input manager");
        InputManager {
            keys_pressed: HashSet::new(),
            keys_released: HashSet::new(),
        }
    }
    
    pub fn is_key_pressed(&self, key: VirtualKeyCode) -> bool {
        self.keys_pressed.contains(&key)
    }
    
    pub fn update(&mut self) {
        self.keys_released.clear();
    }
}
