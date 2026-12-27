use std::{fs::{File, OpenOptions}, io::{self, BufRead, BufReader, Write}, thread, time::Duration};


use colored::Colorize;
use rand::RngExt;

#[derive(Debug, PartialEq)]
enum Difficulty {
    Easy,
    Medium,
    Hard,
    Insane,
}

#[derive(Debug, PartialEq)]
enum Mode {
    Scoreboard,
    Play,
    Exit,
}

#[derive(Debug)]
struct Score {
    name: String,
    count: u32,
}

impl Score {
    fn new(names: String, count: u32) -> Self {
        Self {
            name: names,
            count: count,
        }
    }

    fn add_count(&mut self, count: u32) {
        self.count += count;
    }
}

impl Mode {
    fn from_str(choice: &str) -> Option<Self> {
        match choice.trim().to_lowercase().as_str() {
            "score" => Some(Self::Scoreboard),
            "play" => Some(Self::Play),
            "exit" => Some(Self::Exit),
            _ => None,
        }
    }
}

impl Difficulty {
    fn from_str(choice: &str) -> Option<Self> {
        match choice.trim().to_lowercase().as_str() {
            "easy" => Some(Self::Easy),
            "medium" => Some(Self::Medium),
            "hard" => Some(Self::Hard),
            "insane" => Some(Self::Insane),
            _ => None,
        }
    }

    fn rounds(&self) -> u32 {
        match self {
            Self::Easy => 5,
            Self::Medium => 10,
            Self::Hard => 15,
            Self::Insane => 20
        }
    }

    fn range(&self) -> u32 {
        match self {
            Self::Easy => 100,
            Self::Medium => 200,
            Self::Hard => 300,
            Self::Insane => 400
        }
    }
}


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
        }
    }
}

fn write_file(name: &str, point: u32) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("scoreboard.txt")?;

    writeln!(file, "{name} : {point}")?;

    Ok(())
}

fn read_file() -> io::Result<Vec<Score>> {
    let file = match File::open("scoreboard.txt") {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(Vec::new());
        }
        Err(error) => return Err(error),
    };

    let reader = BufReader::new(file);
    let scores = reader.lines()
        .filter_map(|line| line.ok())
        .filter_map(|line| {
            let (name, count) = line.split_once(" : ")?;

            Some(Score::new(
                name.to_string(),
                count.parse::<u32>().ok()?,
            ))
        })
        .collect();

    Ok(scores)
}

fn display_scoreboard() -> io::Result<()> {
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

fn take_input_text() -> String {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input.trim().to_string()
}

fn hint_message(rand: u32, numb_range: u32) {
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

fn is_prime(rand: u32) -> bool {
    if rand <= 1 {
        return false
    }

    for i in 2..=((rand as f64).sqrt() as u64) {
        if (rand as u64) % i == 0 {
            return false
        }
    }
    true
}

fn take_input_num() -> Option<u32> {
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

fn show_prompt(message: &str) {
    print!("{message}");
    io::stdout().flush().expect("faile to flush");
}
