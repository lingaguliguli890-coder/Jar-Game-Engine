#include "include/script_engine.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int engine_initialized = 0;

int32_t init_script_engine(void) {
    printf("[JarEngine] Initializing C Script Engine\n");
    engine_initialized = 1;
    return 0;
}

void cleanup_script_engine(void) {
    printf("[JarEngine] Cleaning up C Script Engine\n");
    engine_initialized = 0;
}

int32_t load_script(const char* script_path) {
    if (!engine_initialized) {
        fprintf(stderr, "[JarEngine ERROR] Script engine not initialized\n");
        return -1;
    }
    printf("[JarEngine] Loading script: %s\n", script_path);
    return 0;
}

int32_t call_script_function(const char* func_name) {
    if (!engine_initialized) {
        fprintf(stderr, "[JarEngine ERROR] Script engine not initialized\n");
        return -1;
    }
    printf("[JarEngine] Calling function: %s\n", func_name);
    return 0;
}

GameObject* create_game_object(const char* name) {
    GameObject* obj = (GameObject*)malloc(sizeof(GameObject));
    obj->name = (char*)malloc(strlen(name) + 1);
    strcpy(obj->name, name);
    obj->position = (Vec3){0.0f, 0.0f, 0.0f};
    obj->rotation = (Vec3){0.0f, 0.0f, 0.0f};
    obj->scale = (Vec3){1.0f, 1.0f, 1.0f};
    printf("[JarEngine] Created game object: %s\n", name);
    return obj;
}

void destroy_game_object(GameObject* obj) {
    if (obj) {
        printf("[JarEngine] Destroying game object: %s\n", obj->name);
        free(obj->name);
        free(obj);
    }
}

void set_position(GameObject* obj, float x, float y, float z) {
    if (obj) {
        obj->position = (Vec3){x, y, z};
        printf("[JarEngine] Set position for %s: (%.2f, %.2f, %.2f)\n", obj->name, x, y, z);
    }
}

void set_rotation(GameObject* obj, float x, float y, float z) {
    if (obj) {
        obj->rotation = (Vec3){x, y, z};
        printf("[JarEngine] Set rotation for %s: (%.2f, %.2f, %.2f)\n", obj->name, x, y, z);
    }
}

void set_scale(GameObject* obj, float x, float y, float z) {
    if (obj) {
        obj->scale = (Vec3){x, y, z};
        printf("[JarEngine] Set scale for %s: (%.2f, %.2f, %.2f)\n", obj->name, x, y, z);
    }
}

int32_t add_rigidbody(GameObject* obj, float mass) {
    if (!obj) return -1;
    printf("[JarEngine] Added rigidbody to %s with mass %.2f\n", obj->name, mass);
    return 0;
}

int32_t add_collider(GameObject* obj, const char* collider_type) {
    if (!obj) return -1;
    printf("[JarEngine] Added %s collider to %s\n", collider_type, obj->name);
    return 0;
}

void log_info(const char* message) {
    printf("[INFO] %s\n", message);
}

void log_warning(const char* message) {
    fprintf(stderr, "[WARNING] %s\n", message);
}

void log_error(const char* message) {
    fprintf(stderr, "[ERROR] %s\n", message);
}
