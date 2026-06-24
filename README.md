# JarEngine - 3D Game Engine

A high-performance 3D game engine written in **Rust** with **C** as the scripting language. JarEngine provides a modern GPU-accelerated rendering pipeline and an intuitive scripting interface for game development.

## Features

- **Rust Core Engine**: High-performance, memory-safe game engine foundation
- **C Scripting**: Write game logic and scripts in C for flexibility and performance
- **GPU Acceleration**: WGPU-based rendering with Vulkan/Metal/DX12 support
- **3D Graphics**: Full 3D rendering pipeline with mesh support
- **Physics Ready**: Built-in physics framework foundation
- **Cross-Platform**: Support for Windows, macOS, and Linux
- **Scene Management**: Hierarchical scene graph and GameObject system

## Architecture

```
JarEngine
├── Rust Core (Engine, Renderer, Physics)
├── C Runtime (Script execution, game logic)
├── GPU Pipeline (WGPU)
└── Asset Pipeline (Meshes, Textures, Materials)
```

## Project Structure

```
.
├── src/
│   ├── main.rs                 # Entry point
│   ├── engine/                 # Core engine module
│   │   ├── mod.rs
│   │   ├── core.rs            # Engine core
│   │   └── window.rs          # Window management
│   ├── renderer/              # Rendering pipeline
│   │   ├── mod.rs
│   │   ├── gpu.rs             # GPU/WGPU backend
│   │   ├── pipeline.rs        # Render pipeline
│   │   └── mesh.rs            # Mesh data structures
│   ├── math/                  # Math utilities (glam)
│   ├── input/                 # Input management
│   ├── scene/                 # Scene graph
│   └── c_script/              # C scripting interface
├── src/c_runtime/             # C runtime library
│   ├── script_engine.c        # Script engine implementation
│   ├── script_loader.c        # Script loading system
│   └── include/
│       └── script_engine.h    # C API headers
├── shaders/                   # WGSL shader files
│   └── basic.wgsl
├── examples/                  # Example game scripts
│   └── example_game.c
├── Cargo.toml                 # Rust dependencies
├── build.rs                   # Build script
└── README.md
```

## Getting Started

### Prerequisites

- Rust 1.70+ (from https://rustup.rs/)
- C compiler (gcc, clang, or MSVC)
- CMake (optional, for advanced builds)

### Installation

1. Clone the repository:
```bash
git clone https://github.com/lingaguliguli890-coder/Jar-Game-Engine.git
cd Jar-Game-Engine
```

2. Build the project:
```bash
cargo build --release
```

3. Run the engine:
```bash
cargo run --release
```

## Writing Game Scripts in C

Here's a basic example of a game script:

```c
#include "script_engine.h"

GameObject* my_object;

void on_init(void) {
    // Initialize game
    my_object = create_game_object("MyObject");
    set_position(my_object, 0.0f, 0.0f, 0.0f);
    add_rigidbody(my_object, 1.0f);
}

void on_update(void) {
    // Update logic every frame
}

void on_input(void) {
    // Handle input
}

void on_cleanup(void) {
    // Cleanup resources
    destroy_game_object(my_object);
}
```

## Key Components

### Rust Engine Core
- **Engine**: Main game loop and lifecycle management
- **Renderer**: GPU-based rendering with WGPU
- **Scene**: GameObject hierarchy and management
- **Input**: Cross-platform input handling

### C Script Runtime
- **Script Engine**: Loads and executes C scripts
- **Game Object API**: Create and manipulate game objects from C
- **Physics Integration**: Add physics bodies and colliders
- **Logging**: Debug output from scripts

## API Reference

### Core Functions

```c
// Engine initialization
int32_t init_script_engine(void);
void cleanup_script_engine(void);

// Script management
int32_t load_script(const char* script_path);
int32_t call_script_function(const char* func_name);

// Game object creation
GameObject* create_game_object(const char* name);
void destroy_game_object(GameObject* obj);

// Transform manipulation
void set_position(GameObject* obj, float x, float y, float z);
void set_rotation(GameObject* obj, float x, float y, float z);
void set_scale(GameObject* obj, float x, float y, float z);

// Physics
int32_t add_rigidbody(GameObject* obj, float mass);
int32_t add_collider(GameObject* obj, const char* collider_type);

// Logging
void log_info(const char* message);
void log_warning(const char* message);
void log_error(const char* message);
```

## Dependencies

### Rust Crates
- **wgpu**: GPU abstraction and rendering
- **winit**: Window and event handling
- **glam**: Math library for 3D graphics
- **image**: Image loading and processing
- **log/env_logger**: Logging framework

## Development Roadmap

- [x] Basic engine structure
- [x] GPU renderer setup
- [x] C script engine foundation
- [ ] Physics engine integration
- [ ] Advanced rendering (PBR, shadows)
- [ ] Asset pipeline
- [ ] Editor tools
- [ ] Networking support
- [ ] Advanced scripting features
- [ ] Performance optimizations

## Building for Different Platforms

### Windows
```bash
cargo build --release --target x86_64-pc-windows-msvc
```

### macOS
```bash
cargo build --release --target x86_64-apple-darwin
```

### Linux
```bash
cargo build --release --target x86_64-unknown-linux-gnu
```

## Performance Considerations

- Rust ensures memory safety without garbage collection
- C scripts run with minimal overhead
- GPU rendering supports efficient batch processing
- Multi-threaded rendering pipeline

## License

MIT License - See LICENSE file for details

## Contributing

Contributions are welcome! Please feel free to submit pull requests or open issues.

## Community & Support

- GitHub Issues: Bug reports and feature requests
- GitHub Discussions: General questions and ideas

## Acknowledgments

- WGPU team for the excellent GPU abstraction
- Rust community for the amazing ecosystem
- Game engine pioneers for inspiration

---

**JarEngine** - Building the future of game development 🎮✨
