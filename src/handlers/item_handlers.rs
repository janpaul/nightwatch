use colored::Colorize;
use crate::state::GameState;
use crate::{items, utils};

pub fn handle_take(state: &GameState, item_id: &str) -> GameState {
    let current_room = &state.current_room;

    // check if items is inside the current room
    let item_in_room = state.room_items
        .get(current_room)
        .map_or(false, |items| items.contains(&item_id.to_string()));
    if !item_in_room {
        utils::error("You don't see that here!");
        return state.clone();
    }

    // When it's a fixture, you can't take it
    let item = items::get_item_by_id(item_id).unwrap();
    if item.fixture {
        utils::error("The item is fixed in place and cannot be taken.");
        return state.clone();
    }

    // remove item from room
    let mut new_room_items = state.room_items.clone();
    if let Some(items) = new_room_items.get_mut(current_room) {
        items.retain(|i| i != item_id);
    }

    // add to inventory
    let mut new_inventory = state.inventory.clone();
    new_inventory.push(item_id.to_string());

    utils::info("Taken!");
    GameState {
        inventory: new_inventory,
        room_items: new_room_items,
        ..state.clone()
    }
}

pub fn handle_drop(state: &GameState, item_id: &str ) -> GameState {
    let in_inventory = state.inventory.contains(&item_id.to_string());
    if !in_inventory {
        println!("You don't have that!");
        return state.clone();
    }

    // Remove from inventory
    let mut new_inventory = state.inventory.clone();
    new_inventory.retain(|i| i != item_id);

    // Add to current room
    let mut new_room_items = state.room_items.clone();
    new_room_items
        .entry(state.current_room.clone())
        .or_insert_with(Vec::new)
        .push(item_id.to_string());

    utils::info("Dropped!");

    GameState {
        inventory: new_inventory,
        room_items: new_room_items,
        ..state.clone()
    }
}

pub fn handle_inventory(state: &GameState) -> GameState {
    if state.inventory.is_empty() {
        println!("Your inventory is empty.");
    } else {
        let names: Vec<&str> = state.inventory.iter()
            .filter_map(|id| items::get_item_by_id(id))
            .map(|item| item.name.as_str())
            .collect();
        println!("{}: {}", "You are carrying".bold(), names.join(", ").green());
    }
    state.clone()
}

pub fn handle_examine(state: &GameState, item_id: &str ) -> GameState {

    let item = items::get_item_by_id(item_id).unwrap();

    if !item.fixture {
        let in_inventory = state.inventory.contains(&item_id.to_string());
        if !in_inventory {
            utils::error("You don't have that in your inventory!");
            return state.clone();
        }
    }
    else {
        let item_in_room = state.room_items
            .get(&state.current_room)
            .map_or(false, |items| items.contains(&item_id.to_string()));
        if !item_in_room {
            utils::error("You don't see that here!");
            return state.clone();
        }
    }

    utils::info(format!("You examine {}.", item.name).as_str());
    utils::info(item.description.as_str());

    state.clone()
}