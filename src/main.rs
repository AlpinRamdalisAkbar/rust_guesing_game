use std::{io::{self}, thread, time::Duration};


use colored::Colorize;
use rand::RngExt;

mod data;
mod file_handler;
mod ui_handler;
use data::Score;
use data::Difficulty;
use data::Mode;
use file_handler::{write_file};
use ui_handler::{
    show_prompt,
    take_input_num,
    take_input_text,
    hint_message,
    display_scoreboard,
};


fn main(){
    let mut escape_game = false;
    println!("Wellcome to guessing game");
    while !escape_game {
        show_prompt("choose mode (score/play/exit): ");
        let mode: String = take_input_text();

        let play_mode = match Mode::from_str(&mode) {
            Some(mode) => mode,
            None => {
                println!("Unknown Mode!");
                return;
            }
        };

        match play_mode {
            Mode::Exit => escape_game = true,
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

fn play_game() {
    show_prompt("Enter your name: ");
    let name: String = take_input_text();

    let mut scores = Score::new(name, 0);

    let choices = format!(
        "{}/{}/{}/{}",
        "Easy".green(),
        "Medium".yellow(),
        "Hard".cyan(),
        "Insane".red()
    );
    show_prompt(&format!("Choose your difficulty ({choices}): "));

    let diff: String = take_input_text();

    let difficulty = match Difficulty::from_str(&diff) {
        Some(difficulty) => difficulty,
        None => {
            println!("Unknown difficulty!");
            return;
        }
    };

    let rounds: u32 = difficulty.rounds();
    let range: u32 = difficulty.range();

    let mut next: bool = true;
    while next {
        let scored = guessed_loop(rounds, range);
        println!("The current score is {} for user {}", scored.to_string().green(), scores.name.bright_cyan());
        scores.add_count(scored);
        next = continue_game();
    }

    println!("The total score is {} for user {}", scores.count.to_string().green(), scores.name.bright_cyan());
    println!("Thank you for playing!!");

    match write_file(&scores.name, scores.count) {
        Ok(()) => println!("Score saved successfully!"),
        Err(error) => println!("Failed to save score: {error}"),
    }
}


fn continue_game() -> bool {
    loop {
        show_prompt("Continue? (y/n): ");

        let mut input: String = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => println!("Invalid input, please input (y/n)."),
        }
    }
}

fn guessed_loop(game_turn: u32, numb_range: u32) -> u32 {
    let mut rng = rand::rng();
    let mut scored: u32 = 0;
    println!("You choose {} round", game_turn.to_string().bright_yellow());
    for i in 1..=game_turn {
        println!("round {}/{}", i.to_string().bright_yellow(), game_turn.to_string().bright_yellow());

        let random_number = rng.random_range(1..=numb_range);
        hint_message(random_number, numb_range);

        let guess = loop {
            show_prompt("Enter your guess: ");
            if let Some(number) = take_input_num() {
                break number;
            }
        };

        if guess == random_number {
            println!("{}", "Correct!".green());
            scored += 1;
        } else {
            println!("{}, the Correct answer is {}", "Wrong".red(), random_number.to_string().green())
        }

         thread::sleep(Duration::from_millis(500));
    }
    scored
}
