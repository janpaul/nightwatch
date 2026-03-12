use colored::Colorize;
use crate::items::{get_fixtures_in_room,get_items_in_room,Item};
use crate::rooms::{get_room_by_id,describe_room};
use crate::state::GameState;

fn dump_items(items: &[&Item], prefix: &str) {
    if !items.is_empty() {
        let names: Vec<&str> = items.iter()
            .map(|item| item.name.as_str())
            .collect();
        println!("{}: {}", prefix.bold(), names.join(", ").green());
    }
}

pub fn handle_look(state: &GameState) -> GameState {
    let room = get_room_by_id(state.current_room.as_str()).unwrap();

    // if visited before, show short description, otherwise show long description
    describe_room(state);

    let exits: Vec<&str> = room.exits.keys().map(String::as_str).collect();
    println!("{}: {}", "Exits".bold(), exits.join(", ").green());

    let items = get_items_in_room(room.id.as_str(), state);
    dump_items(&items, "You see");

    let fixtures = get_fixtures_in_room(room.id.as_str(), state);
    dump_items(&fixtures, "The room contains");

    GameState {
        ..state.clone()
    }

}
