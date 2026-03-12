use crate::items::is_item_in_room;
use crate::state::GameState;
use crate::{items, utils};
use colored::Colorize;

pub fn handle_take(state: &GameState, item_id_or_name: &str) -> GameState {
    let current_room = &state.current_room;

    let item = match items::get_item_by_id_or_name(item_id_or_name) {
        Some(item) => item,
        None => {
            utils::error("there is no such item.");
            return state.clone();
        }
    };

    // check if items is inside the current room
    let item_in_room = state
        .room_items
        .get(current_room)
        .map_or(false, |items| items.contains(&item.id));
    if !item_in_room {
        utils::error("You don't see that here!");
        return state.clone();
    }

    // When it's a fixture, you can't take it
    if item.fixture {
        utils::error("The item is fixed in place and cannot be taken.");
        return state.clone();
    }

    // remove item from room
    let mut new_room_items = state.room_items.clone();
    if let Some(items) = new_room_items.get_mut(current_room) {
        items.retain(|i| i != item_id_or_name);
    }

    // add to inventory
    let mut new_inventory = state.inventory.clone();
    new_inventory.push(item.id.to_string());

    utils::info("Taken!");
    GameState {
        inventory: new_inventory,
        room_items: new_room_items,
        ..state.clone()
    }
}

pub fn handle_drop(state: &GameState, item_id_or_name: &str) -> GameState {

    let item = match items::get_item_by_id_or_name(item_id_or_name) {
        Some(item) => item,
        None => {
            utils::error("there is no such item.");
            return state.clone();
        }
    };

    let in_inventory = state.inventory.contains(&item_id_or_name.to_string());
    if !in_inventory {
        println!("You don't have that!");
        return state.clone();
    }

    // Remove from inventory
    let mut new_inventory = state.inventory.clone();
    new_inventory.retain(|i| i != item.id.as_str());

    // Add to current room
    let mut new_room_items = state.room_items.clone();
    new_room_items
        .entry(state.current_room.clone())
        .or_insert_with(Vec::new)
        .push(item.id.to_string());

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
        let names: Vec<&str> = state
            .inventory
            .iter()
            .filter_map(|id| items::get_item_by_id_or_name(id))
            .map(|item| item.name.as_str())
            .collect();
        println!(
            "{}: {}",
            "You are carrying".bold(),
            names.join(", ").green()
        );
    }
    state.clone()
}

pub fn handle_examine(state: &GameState, item_id_or_name: &str) -> GameState {
    let item = match items::get_item_by_id_or_name(item_id_or_name) {
        Some(item) => item,
        None => {
            utils::error("there is no such item.");
            return state.clone();
        }
    };

    if !state.active_items.contains(&item.id) {
        utils::error("there is no such item.");
        return state.clone();
    }

    if item.fixture {
        if !is_item_in_room(item_id_or_name, state) {
            utils::error("You don't see that here!");
            return state.clone();
        }
    } else {
        let in_inventory = state.inventory.contains(&item.id);
        if !in_inventory {
            utils::error("You don't have that in your inventory!");
            return state.clone();
        }
    }

    let triggered: Vec<String> = items::get_all_items()
        .iter()
        .filter(|i| i.trigger.as_deref() == Some(&format!("examine:{}", item.id)))
        .map(|i| i.id.clone())
        .collect();
    let mut new_active_items = state.active_items.clone();
    new_active_items.extend(triggered);

    // utils::info(format!("You examine the {}.", item.name).as_str());
    utils::info(item.description.as_str());

    GameState {
        active_items: new_active_items,
        ..state.clone()
    }
}
