use crate::handlers::item_handlers::{handle_drop, handle_examine, handle_inventory, handle_take};
use crate::handlers::look_handler::handle_look;
use crate::handlers::move_handlers::handle_move;
use crate::handlers::other_handlers::{handle_debug, handle_quit};
use crate::handlers::use_handler::handle_use;
use crate::state::GameState;

enum Command {
    Go(String),                  // "go north"
    Take(String),                // "take key"
    Drop(String),                // "drop sword"
    Use(String, Option<String>), // "use flashlight", "use key on door"
    Examine(String),             // "examine flashlight"
    Look,
    Inventory,
    Quit,
    Debug,
    Unknown(String),
}

fn parse_command(line: &str) -> Command {
    let stop_words = [
        "please", "kindly", "could", "would", "can", "you", "the", "a", "an", "some", "any", "my",
        "your", "this", "that", "those", "these", "now", "just", "really", "quickly", "slowly",
    ];
    let lowercase = line.trim().to_lowercase();
    let parts: Vec<&str> = lowercase
        .split_whitespace()
        .filter(|w| !stop_words.contains(w))
        .collect();

    match parts.as_slice() {
        ["go", ..] | ["move", ..] | ["walk", ..] => Command::Go(parts[1..].join(" ")),
        ["north"] | ["n"] => Command::Go("north".to_string()),
        ["south"] | ["s"] => Command::Go("south".to_string()),
        ["east"] | ["e"] => Command::Go("east".to_string()),
        ["west"] | ["w"] => Command::Go("west".to_string()),
        ["up"] | ["u"] => Command::Go("up".to_string()),
        ["down"] | ["d"] => Command::Go("down".to_string()),
        ["take", ..] | ["get", ..] | ["grab", ..] => Command::Take(parts[1..].join(" ")),
        ["drop", ..] | ["dump", ..] => Command::Drop(parts[1..].join(" ")),
        ["examine", ..] | ["x", ..]  => Command::Examine(parts[1..].join(" ")),
        ["look"] => Command::Look,
        ["inventory"] | ["inv"] | ["i"] => Command::Inventory,
        ["use", ..] | ["unlock", ..] | ["talk",..] | ["speak",..] => parse_use(&parts[1..]),
        ["quit"] | ["exit"] => Command::Quit,
        ["debug"] => Command::Debug,
        _ => Command::Unknown(line.to_string()),
    }
}

fn parse_use(parts: &[&str]) -> Command {
    let prepositions = ["on", "in", "with"];

    if let Some(pos) = parts.iter().position(|w| prepositions.contains(w)) {
        let item = parts[..pos].join(" ");
        let target = parts[pos + 1..].join(" ");
        Command::Use(item, Some(target))
    } else {
        Command::Use(parts.join(" "), None)
    }
}

pub fn parse(line: &str, state: &GameState) -> GameState {
    let command = parse_command(line);
    // when performing any action, mark the room as visited if it wasn't already
    let mut new_visited_rooms = state.visited_rooms.clone();
    if !state.visited_rooms.contains(&state.current_room) {
        new_visited_rooms.push(state.current_room.clone());
    }
    let new_state = GameState {
        visited_rooms: new_visited_rooms,
        ..state.clone()
    };

    match command {
        Command::Go(direction) => handle_move(&new_state, &direction),
        Command::Look => handle_look(&new_state),
        Command::Quit => handle_quit(&new_state),
        Command::Debug => handle_debug(&new_state),
        Command::Take(item) => handle_take(&new_state, &item),
        Command::Drop(item) => handle_drop(&new_state, &item),
        Command::Inventory => handle_inventory(&new_state),
        Command::Use(item, target) => handle_use(&new_state, &item, target.as_deref()),
        Command::Examine(item) => handle_examine(&new_state, &item),
        Command::Unknown(_line) => {
            println!("Unknown command: {}", _line);
            new_state
        } // _ => game_state.clone(),
    }
}
