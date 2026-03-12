use std::collections::HashMap;
use crate::items;

#[derive(Clone)]
pub struct Flags {
    pub flashlight_on: bool
}

#[derive(Clone)]
pub struct GameState {
    pub current_room: String,
    pub inventory: Vec<String>,
    pub visited_rooms: Vec<String>,
    pub is_running: bool,
    pub room_items: HashMap<String, Vec<String>>,
    pub flags: Flags
}

impl GameState {
    pub fn new() -> GameState {
        let items = items::get_all_items();
        let mut room_items = HashMap::new();
        for item in items {
            if let Some(room_id) = &item.location {
                room_items
                    .entry(room_id.clone())
                    .or_insert_with(Vec::new)
                    .push(item.id.clone());
            }
        }
        GameState {
            current_room: String::from("main_entrance"),
            inventory: Vec::new(),
            visited_rooms: Vec::new(),
            is_running: true,
            room_items,
            flags: Flags{flashlight_on: false}
        }
    }
}