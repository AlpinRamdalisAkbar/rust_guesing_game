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
    let mut games_played: u32 = 0;
    let mut total_correct: u32 = 0;
    let mut total_guess: u32 = 0;
    let accuracy: f32;

    loop {
        let (scored, guesses) = guessed_loop(rounds, range);
        println!("The current score is {} for user {}", scored.to_string().green(), scores.name.bright_cyan());
        scores.add_count(scored);
        games_played += 1;
        total_correct += scored;
        total_guess += guesses;

        if !continue_game() {
            break;
        };
    }
    accuracy = statistic(total_guess, total_correct);
    println!("The total score is {} for user {}, games played {} times", scores.count.to_string().green(), scores.name.bright_cyan(), games_played.to_string().yellow());
    println!("Accuracy: {:.2}%", accuracy);
    println!("Thank you for playing!!");

    match write_file(&scores.name, scores.count) {
        Ok(()) => println!("Score saved successfully!"),
        Err(error) => println!("Failed to save score: {error}"),
    }
}

fn statistic(total_guess: u32, score: u32) -> f32{
    (score as f32 / total_guess as f32) * 100.0
}


pub fn guessed_loop(game_turn: u32, numb_range: u32) -> (u32, u32) {
    let mut rng = rand::rng();
    let mut scored: u32 = 0;
    let mut total_guess: u32 = 0;

    println!("You choose {} round", game_turn.to_string().bright_yellow());
    for i in 1..=game_turn {
        println!("round {}/{}", i.to_string().bright_yellow(), game_turn.to_string().bright_yellow());

        let random_number = rng.random_range(1..=numb_range);
        hint_message(random_number, numb_range);

        println!("the random number is {random_number}");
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

        total_guess += 1;

        thread::sleep(Duration::from_millis(500));
    }
    (scored, total_guess)
}
