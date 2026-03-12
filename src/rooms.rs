use std::sync::OnceLock;
use std::collections::HashMap;
use colored::Colorize;
use serde::Deserialize;
use crate::state::GameState;

const ROOMS_JSON: &str = include_str!("data/rooms.json");

static ROOMS: OnceLock<Vec<Room>> = OnceLock::new();

#[derive(Deserialize,Debug)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub description: String,
    pub vdescription: String, // When the player has already visited the room
    pub exits: HashMap<String, String>,
}

pub fn init_rooms() {
    ROOMS.set(serde_json::from_str(ROOMS_JSON).unwrap()).unwrap();
}

pub fn get_room_by_id(id: &str) -> Option<&Room> {
    ROOMS.get().unwrap().iter().find(|r| r.id == id)
}

pub fn describe_room(state: &GameState) {
    let room = get_room_by_id(state.current_room.as_str()).unwrap();
    // if visited before, show short description, otherwise show long description
    if state.visited_rooms.contains(&state.current_room) {
        println!("{}", room.vdescription.yellow());
    } else {
        println!("{}", room.description.yellow());
    }
}