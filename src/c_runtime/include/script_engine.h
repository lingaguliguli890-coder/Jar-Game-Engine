#ifndef SCRIPT_ENGINE_H
#define SCRIPT_ENGINE_H

#include <stdint.h>

typedef struct {
    float x, y, z;
} Vec3;

typedef struct {
    char* name;
    Vec3 position;
    Vec3 rotation;
    Vec3 scale;
} GameObject;

// Script engine initialization and cleanup
int32_t init_script_engine(void);
void cleanup_script_engine(void);

// Script loading and execution
int32_t load_script(const char* script_path);
int32_t call_script_function(const char* func_name);

// Game object management
GameObject* create_game_object(const char* name);
void destroy_game_object(GameObject* obj);
void set_position(GameObject* obj, float x, float y, float z);
void set_rotation(GameObject* obj, float x, float y, float z);
void set_scale(GameObject* obj, float x, float y, float z);

// Physics and collision
int32_t add_rigidbody(GameObject* obj, float mass);
int32_t add_collider(GameObject* obj, const char* collider_type);

// Logging
void log_info(const char* message);
void log_warning(const char* message);
void log_error(const char* message);

#endif // SCRIPT_ENGINE_H
