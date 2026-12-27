mod data;
mod file_handler;
mod ui_handler;
mod game;

use data::{Score,Mode};
use ui_handler::{
    show_prompt,
    take_input_text,
    display_scoreboard,
};
use game::play_game;


fn main(){
    println!("Wellcome to guessing game");
    loop {
        show_prompt("choose mode (score/play/exit): ");
        let mode: String = take_input_text();

        let play_mode = match Mode::from_str(&mode) {
            Some(mode) => mode,
            None => {
                println!("Unknown Mode!");
                continue;
            }
        };

        match play_mode {
            Mode::Exit => break,
            Mode::Scoreboard => {
                if let Err(error) = display_scoreboard() {
                    println!("Failed to read scoreboard: {error}");
                }
            }
            Mode::Play => {
                play_game()
            }
        }
    }
}
