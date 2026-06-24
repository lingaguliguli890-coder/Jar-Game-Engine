extern "C" {
    fn init_script_engine() -> i32;
    fn load_script(script_path: *const u8) -> i32;
    fn call_script_function(func_name: *const u8) -> i32;
    fn cleanup_script_engine();
}

use log::info;
use std::ffi::CString;

pub struct ScriptEngine {
    initialized: bool,
}

impl ScriptEngine {
    pub fn new() -> Self {
        info!("Initializing C script engine");
        let initialized = unsafe { init_script_engine() == 0 };
        ScriptEngine { initialized }
    }
    
    pub fn load_script(&self, path: &str) -> bool {
        if !self.initialized {
            return false;
        }
        
        info!("Loading C script: {}", path);
        let c_path = CString::new(path).unwrap();
        let result = unsafe { load_script(c_path.as_ptr() as *const u8) };
        result == 0
    }
    
    pub fn call_function(&self, func_name: &str) -> bool {
        if !self.initialized {
            return false;
        }
        
        let c_func_name = CString::new(func_name).unwrap();
        let result = unsafe { call_script_function(c_func_name.as_ptr() as *const u8) };
        result == 0
    }
}

impl Drop for ScriptEngine {
    fn drop(&mut self) {
        if self.initialized {
            info!("Cleaning up C script engine");
            unsafe { cleanup_script_engine() };
        }
    }
}
