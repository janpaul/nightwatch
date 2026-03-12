use crate::items::is_item_in_room;
use crate::state::{Flags, GameState};
use crate::{items, utils};
use rustyline::DefaultEditor;
use std::io;

pub fn handle_use(state: &GameState, item_id_or_name: &str, extra: Option<&str>) -> GameState {
    // println!("You try to use the {}...", item_id);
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

    // let target_item = target_id.and_then(|tid| items::get_item_by_id_or_name(tid));

    if item.fixture {
        if !is_item_in_room(item.id.as_str(), state) {
            utils::error("You don't see that here!");
            return state.clone();
        }
    } else {
        let in_inventory = state.inventory.contains(&item.id.to_string());
        if !in_inventory {
            utils::error("You don't have that in your inventory!");
            return state.clone();
        }
    }

    match item.id.as_str() {
        "flashlight" => {
            if state.flags.flashlight_on {
                utils::info("You turn off the flashlight. The room is plunged into darkness.");
            } else {
                utils::info("You turn on the flashlight. It illuminates the room.");
            }
            return GameState {
                flags: Flags {
                    flashlight_on: !state.flags.flashlight_on,
                },
                ..state.clone()
            };
        }
        "locker" => {
            match extra {
                Some(code)  => {
                    if code.trim() == "1642" {
                        utils::info("1642.\nThe year Rembrandt painted the Night Watch. The year Captain Frans Banninck Cocq and his men were frozen mid-stride for the next four centuries.\nThe lock clicks open. Of course it does.");
                        let mut new_active_items = state.active_items.clone();
                        new_active_items.insert("restoration_notes".to_string());

                        return GameState {
                            locker_attempts: state.locker_attempts + 1,
                            active_items: new_active_items,
                            ..state.clone()
                        };
                    } else {
                        match state.locker_attempts {
                            0 => utils::error(
                                "The lock doesn't click. It just sits there, four digits staring back at you, unimpressed.\nYou've been a detective for sixteen years. You can figure this out.\nYou stare at the VOC monogram scratched into the paint.",
                            ),
                            1 => utils::error(
                                "Still no. You're starting to feel judged by a combination lock, which is a new low even for 3 at night.",
                            ),
                            _ => utils::error("The lock remains unmoved by your efforts. Somewhere in the museum, a painting of a seventeenth century militia captain is not impressed either.")
                        }
                        return GameState {
                            locker_attempts: state.locker_attempts + 1,
                            ..state.clone()
                        };
                    }
                }
                None => {
                    utils::info("The combination lock has four digits. What's the code?");
                }
            }
        }
        "phone" => {
            utils::info("You call the only contact. It rings twice.\nA voicemail. A man's voice, careful, accented — Dutch, but not Amsterdam. The message is short:\n\"Everything is ready. The gallery. Same as always. Don't use this number again.\nThe gallery. You look at the restoration notes. Late night sessions. Always the same painting.\nYou know which gallery. You know which painting.");
        }
        "glass_panel" => {
            utils::info("The glass panel slides aside more easily than you expected. Museum engineering — even the restoration equipment is overdesigned.");
            utils::info("The smell hits you first. Dust, solvent, and something older underneath. Behind the Night Watch, in a space not meant for visitors, you see something.");
            utils::info("It is security guard Dekker, tied to a pipe with his own belt, blinking in your flashlight beam with the expression of a man who has had a very bad night and knows the paperwork will be worse.");
            let mut new_active_items = state.active_items.clone();
            new_active_items.insert("dekker".to_string());
            return GameState {
                active_items: new_active_items,
                ..state.clone()
            }
        }
        "dekker" => {
            utils::info("Behind the Night Watch you find security guard Dekker, tied to a pipe with his own belt, blinking in your flashlight beam.");
            utils::info("\"She's still here,\" he whispers. \"In the dark. She has a knife.\"");
            let mut new_active_items = state.active_items.clone();
            new_active_items.insert("knife".to_string());
            new_active_items.insert("vermeulen".to_string());
            new_active_items.insert("replacement_painting".to_string());
            utils::info("\"Dr. Vermeulen,\" you say, to the darkness.");
            utils::info("A pause.");
            utils::info("\"I wondered when you'd get here.\"");
            utils::info("She steps into the light. Fifty-something, dark clothing, a rolled canvas under her arm. Not running. She knew this was coming.");
            utils::info("The knife is on the floor. She put it down already.");
            return GameState {
                active_items: new_active_items,
                ..state.clone()
            }
        }
        "vermeulen" => {
            utils::info("\"Two years ago,\" she says, without you asking. \"The board cut the restoration budget. Thirty percent. Do you know what that means? We lose people. We lose equipment. We lose techniques that took decades to develop.\"");
            utils::info("She looks at the rolled canvas under her arm.");
            utils::info("\"He came to me with an offer. V — Viktor Harman, private collector, Rotterdam. He would fund the entire restoration department for ten years. In exchange for one painting.\"");
            utils::info("\"The Night Watch,\" you say.");
            utils::info("\"A copy hangs in its place. My best work.\" She almost smiles. \"Nobody noticed. Two years, four million visitors. Nobody noticed.\"");
            utils::info("\"Dekker noticed,\" you say.");
            utils::info("She looks at the floor.");
            utils::info("\"Dekker noticed.\"");
        }
        "knife" => {
            utils::info("You use the knife to cut Dekker loose, then wrap it in your jacket. Evidence. Vermeulen watches without expression. She knows how this works.");
            utils::info("Dekker stands up slowly, rubbing his wrists.");
            utils::info("\"Thank you,\" he says.");
            utils::info("\"Don't mention it,\" you say. \"Seriously. Don't.\"");
            utils::info("");
            utils::info("You look at Vermeulen. She looks at you. Dekker looks at both of you.");
            utils::info("You take out your phone — your real phone — and make the call.");
            utils::info("\"It's me. I'm at the Rijksmuseum. I need backup, a forensics team, and someone from the art crimes unit.\" A pause. \"And call the director. He's going to have a very bad morning.\"");
            utils::info("Vermeulen sits down on the floor, back against the wall, hands in her lap. Waiting.");
            utils::info("\"The restoration budget,\" you say.");
            utils::info("\"Yes,\" she says.");
            utils::info("You almost understand.");
            utils::info("THE END.");
            return GameState {
                is_running: false,
                ..state.clone()
            }
        }
        _ => {
            utils::error("You can't use that.");
        }
    }
    state.clone()
}
