use crate::state::GameState;
use crate::utils;
use colored::Colorize;

pub fn handle_quit(state: &GameState) -> GameState {
    GameState {
        is_running: false,
        ..state.clone()
    }
}

pub fn handle_debug(state: &GameState) -> GameState {
    #[cfg(debug_assertions)] {
        utils::error("Debug info:");
        println!("Current room: {}", state.current_room.as_str().red());
        println!("Inventory: {}", state.inventory.join(", ").red());
        println!(" flashlight_on={}", state.flags.flashlight_on.to_string().red());
        println!("Visited rooms: {}", state.visited_rooms.join(", ").red());
    }
    state.clone()
}