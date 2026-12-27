use std::io::{self, Write};
use crate::file_handler::read_file;

pub fn show_prompt(message: &str) {
    print!("{message}");
    io::stdout().flush().expect("faile to flush");
}

pub fn take_input_num() -> Option<u32> {
    let mut input: String = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    match input.trim().parse::<u32>() {
        Ok(num) => Some(num),
        Err(_) => {
            println!("Please enter a valid positive integer.");
            None
        }
    }
}

pub fn hint_message(rand: u32, numb_range: u32) {
    let even  =  rand % 2 == 0;
    let prime = is_prime(rand);

    let range = if rand <= numb_range / 2 {
        "in the lower half of"
    } else {
        "in the upper half of"
    };

    let parity = if even { "even" } else { "odd" };
    let prime = if prime { "prime" } else { "not prime" };

    println!("HINT!: The number is {parity}, {prime}, and {range} {numb_range}!");
}

pub fn display_scoreboard() -> io::Result<()> {
    let mut scores = read_file()?;

    if scores.is_empty() {
        println!("No scores available yet!");
        return Ok(());
    }

    scores.sort_by(|a, b| b.count.cmp(&a.count));

    println!("\n===== TOP 10 SCORES =====");

    for (index, score) in scores.iter().take(10).enumerate() {
        println!(
            "{}. {} : {}",
            index + 1,
            score.name,
            score.count
        );
    }

    Ok(())
}

pub fn continue_game() -> bool {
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

pub fn take_input_text() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input.trim().to_string()
}

fn is_prime(rand: u32) -> bool {
    if rand <= 1 {
        return false;
    }

    for i in 2.. {
        if i > rand / i {
            break;
        }

        if rand % i == 0 {
            return false;
        }
    }

    true
}
