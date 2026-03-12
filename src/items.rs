use std::sync::OnceLock;
use serde::Deserialize;
use crate::state::GameState;

const ITEMS_JSON: &str = include_str!("data/items.json");
static ITEMS: OnceLock<Vec<Item>> = OnceLock::new();

#[derive(Deserialize,Debug)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub description: String,
    pub location: Option<String>,
    pub fixture: bool
}

pub fn init_items() {
    ITEMS.set(serde_json::from_str(ITEMS_JSON).unwrap()).unwrap();
}

pub fn get_item_by_id(id: &str) -> Option<&Item> {
    ITEMS.get().unwrap().iter().find(|i| i.id == id)
}

pub fn get_all_items() -> &'static Vec<Item> {
    ITEMS.get().unwrap()
}

pub fn get_fixtures_in_room(room_id: &str) -> Vec<&Item> {
    ITEMS.get().unwrap().iter()
        .filter(|i| i.fixture)
        .filter(|i| i.location.as_deref() == Some(room_id))
        .collect()
}

pub fn get_items_in_room<'a>(room_id: &str, state: &GameState) -> Vec<&'a Item> {
    ITEMS.get().unwrap().iter()
        .filter(|i| !i.fixture)
        .filter(|i| i.location.as_deref() == Some(room_id))
        .filter(|i| !state.inventory.contains(&i.id))
        .collect()
}