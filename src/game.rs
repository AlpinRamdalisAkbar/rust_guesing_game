use std::{thread, time::Duration};

use colored::Colorize;
use rand::RngExt;

use crate::data::{Difficulty, Score};
use crate::ui_handler::{show_prompt, take_input_text, take_input_num, continue_game, hint_message};
use crate::file_handler::{write_file};

pub fn play_game() {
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

    loop {
        let scored = guessed_loop(rounds, range);
        println!("The current score is {} for user {}", scored.to_string().green(), scores.name.bright_cyan());
        scores.add_count(scored);
        if !continue_game() {
            break;
        };
    }

    println!("The total score is {} for user {}", scores.count.to_string().green(), scores.name.bright_cyan());
    println!("Thank you for playing!!");

    match write_file(&scores.name, scores.count) {
        Ok(()) => println!("Score saved successfully!"),
        Err(error) => println!("Failed to save score: {error}"),
    }
}


pub fn guessed_loop(game_turn: u32, numb_range: u32) -> u32 {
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
