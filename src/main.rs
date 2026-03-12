mod rooms;
mod state;
mod parser;
mod utils;
mod items;
mod handlers;
mod script;

use rustyline::DefaultEditor;
use state::GameState;
use crate::rooms::{describe_room};


fn give_intro() {
    utils::info("3:47 at night. Your phone drags you out of a dreamless sleep.");
    utils::info("\"This is Dekker. Night security, Rijksmuseum.\" The voice is tight. Wrong. \"I know how this sounds, but — the Nachtwacht. The captain. His eyes... they moved. I swear to God they—\"");
    utils::newline();
    utils::info("Static. Then nothing.");
    utils::newline();
    utils::info("You stare at the ceiling for a moment. You've been on the force for sixteen years. You've heard a lot of things at 3. None of them were good.");
    utils::info("Twenty minutes later you're standing in the rain on the Museumplein, collar up, coffee-less, looking at the dark windows of the Rijksmuseum. The officer who called it in is shifting his weight nervously by the side entrance.");
    utils::info("\"Detective,\" he says. \"Thanks for coming.\"");
    utils::info("You look at him. Then at the building.");
    utils::info("\"Dekker called it in,\" you say. \"Where is he?\"");
    utils::info("The officer doesn't answer right away.");
    utils::info("That's never good.");
    utils::info("You enter the Rijksmuseum.");
    utils::newline();
}

fn main() {
    rooms::init_rooms();
    items::init_items();
    let mut state = GameState::new();

    let mut rl = DefaultEditor::new().unwrap();

    give_intro();

    let script = script::get_script();
    for line in script {
        println!("> {}", line);
        describe_room(&state);
        state = parser::parse(&line, &state);
    }

    while state.is_running {
        let room = rooms::get_room_by_id(state.current_room.as_str()).unwrap();
        println!();
        println!("You are in {}", room.name);
        describe_room(&state);
        let line = rl.readline("> ");

        match line {
            Ok(line) => {
                rl.add_history_entry(line.as_str()).ok();
                state = parser::parse(&line, &state);
            },
            Err(_) => {
                utils::error("Error reading input");
                break;
            }
        }
    }

}
