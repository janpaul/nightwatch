use std::sync::OnceLock;
use serde::Deserialize;
use crate::items;
use crate::state::GameState;

const ITEMS_JSON: &str = include_str!("data/items.json");
static ITEMS: OnceLock<Vec<Item>> = OnceLock::new();

#[derive(Deserialize,Debug)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub description: String,
    pub location: Option<String>,
    pub fixture: bool,
    pub trigger: Option<String>,
}

pub fn init_items() {
    ITEMS.set(serde_json::from_str(ITEMS_JSON).unwrap()).unwrap();
}

pub fn get_item_by_id_or_name(key: &str) -> Option<&Item> {
    ITEMS.get().unwrap().iter().find(|i| i.id == key || i.name.to_lowercase() == key.to_lowercase())
}

pub fn get_all_items() -> &'static Vec<Item> {
    ITEMS.get().unwrap()
}

pub fn get_fixtures_in_room<'a>(room_id: &str, state: &GameState) -> Vec<&'a Item> {
    ITEMS.get().unwrap().iter()
        .filter(|i| i.fixture)
        .filter(|item| state.active_items.contains(&item.id))
        .filter(|i| i.location.as_deref() == Some(room_id))
        .collect()
}

pub fn get_items_in_room<'a>(room_id: &str, state: &GameState) -> Vec<&'a Item> {
    ITEMS.get().unwrap().iter()
        .filter(|i| !i.fixture)
        .filter(|i| i.location.as_deref() == Some(room_id))
        .filter(|i| !state.inventory.contains(&i.id))
        .filter(|item| state.active_items.contains(&item.id))
        .collect()
}

pub fn is_item_in_room(item_id_or_name: &str, state: &GameState) -> bool {
    let item_in_room = state.room_items
        .get(&state.current_room)
        .map_or(false, |item_ids| {
            item_ids.iter().any(|id| {
                if let Some(room_item) = items::get_item_by_id_or_name(id) {
                    room_item.id == item_id_or_name ||
                        room_item.name.to_lowercase() == item_id_or_name.to_lowercase()
                } else {
                    false
                }
            })
        });
    item_in_room
}