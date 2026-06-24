#include "include/script_engine.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// Script cache structure
typedef struct {
    char* path;
    char* source;
} CachedScript;

static CachedScript* script_cache = NULL;
static int script_count = 0;
static int script_capacity = 10;

int32_t load_script(const char* script_path) {
    FILE* file = fopen(script_path, "r");
    if (!file) {
        fprintf(stderr, "[JarEngine ERROR] Could not open script file: %s\n", script_path);
        return -1;
    }
    
    fseek(file, 0, SEEK_END);
    long file_size = ftell(file);
    fseek(file, 0, SEEK_SET);
    
    char* source = (char*)malloc(file_size + 1);
    fread(source, 1, file_size, file);
    source[file_size] = '\0';
    fclose(file);
    
    // Expand cache if necessary
    if (script_count >= script_capacity) {
        script_capacity *= 2;
        script_cache = (CachedScript*)realloc(script_cache, sizeof(CachedScript) * script_capacity);
    }
    
    script_cache[script_count].path = (char*)malloc(strlen(script_path) + 1);
    strcpy(script_cache[script_count].path, script_path);
    script_cache[script_count].source = source;
    script_count++;
    
    printf("[JarEngine] Loaded script: %s (%ld bytes)\n", script_path, file_size);
    return 0;
}

void cleanup_scripts(void) {
    for (int i = 0; i < script_count; i++) {
        free(script_cache[i].path);
        free(script_cache[i].source);
    }
    free(script_cache);
    script_count = 0;
    script_capacity = 10;
}
