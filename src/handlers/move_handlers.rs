use crate::rooms::get_room_by_id;
use crate::state::GameState;
use crate::utils;

pub fn handle_move(state: &GameState, direction: &str) -> GameState {
    let room = get_room_by_id(state.current_room.as_str()).unwrap();
    let mut new_visited_rooms = state.visited_rooms.clone();
    // adds current room to visited rooms if not already there
    if !state.visited_rooms.contains(&state.current_room) {
        new_visited_rooms.push(state.current_room.clone());
    }

    // make sure the flashlight is on when going up or down the stairs in the main entrance, otherwise you fall down and die
    if state.current_room == "main_entrance"
        && (direction == "up" || direction == "south")
        && state.flags.flashlight_on == false
    {
        let message = if direction == "up" {
            "You start up the stairs in the dark. This turns out to be a mistake.\nThe Rijksmuseum's main staircase was designed in 1885 by Pierre Cuypers, who was apparently more concerned with architectural grandeur than with the practical needs of people climbing it without a light source at 3 at night. There are seventeen steps. You find most of them with your feet. The last one finds you.\nYou are found the next morning by a very surprised cleaning lady named Mrs. Koopman, who will tell this story at every birthday party for the rest of her life.\nYour career, and this investigation, end here.\nTurn on your flashlight before attempting the stairs."
        } else {
            "You walk towards the ticket desk. This turned out to be a mistake. There are just three steps. You find two of them with your feet. The last one finds you. You trip. The next morning you are found by Fatima, the cleaning lady."
        };
        utils::error(message);
        return GameState {
            is_running: false,
            ..state.clone()
        };
    }

    let exit = room.exits.get(direction);
    match exit {
        Some(next_room_id) => {
            let next_room = get_room_by_id(next_room_id).unwrap();
            utils::info(format!("You go {} and enter {}", direction, next_room.name).as_str());
            utils::newline();
            GameState {
                current_room: next_room_id.clone(),
                visited_rooms: new_visited_rooms,
                ..state.clone()
            }
        }
        None => {
            let error = format!("There is no exit to the {} from here.", direction);
            utils::error(error.as_str());
            state.clone()
        }
    }
}
