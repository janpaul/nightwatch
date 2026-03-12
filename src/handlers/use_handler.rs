use crate::{items, utils};
use crate::state::{Flags, GameState};

pub fn handle_use(state: &GameState, item_id: &str, target_id: Option<&str>) -> GameState {

    println!("You try to use the {}...", item_id);
    let item = items::get_item_by_id(item_id).unwrap();
    // let targetItem = items::get_item_by_id(target_id).unwrap();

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

    match item_id {
        "flashlight" => {
            if state.flags.flashlight_on {
                utils::info("You turn off the flashlight. The room is plunged into darkness.");
            }
            else {
                utils::info("You turn on the flashlight. It illuminates the room.");
            }
            return GameState {
                flags: Flags {
                    flashlight_on: !state.flags.flashlight_on,
                },
                ..state.clone()
            }
        }

        _ => {
            utils::error("You can't use that.");
        }
    }
    state.clone()
}