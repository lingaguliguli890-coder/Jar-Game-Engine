#include "../src/c_runtime/include/script_engine.h"
#include <stdio.h>

// Example game script
GameObject* player;

void on_init(void) {
    log_info("Game initialized");
    player = create_game_object("Player");
    set_position(player, 0.0f, 0.0f, 0.0f);
    add_rigidbody(player, 1.0f);
    add_collider(player, "box");
}

void on_update(void) {
    // Update game logic
}

void on_input(void) {
    log_info("Processing input");
}

void on_cleanup(void) {
    log_info("Game cleanup");
    destroy_game_object(player);
}
