# 🎯 Rust Number Guessing Game

A simple command-line number guessing game built with **Rust**. Test your guessing skills across different difficulty levels, receive hints about the secret number, and compete for a place on the leaderboard!

## ✨ Features

- **Four Difficulty Levels** – Choose between Easy, Medium, Hard, and Insane.
- **Random Number Generation** – Each round generates a random number within the selected difficulty's range.
- **Number Hints** – Receive hints about whether the secret number is:
  - Even or odd.
  - Prime or not prime.
  - In the lower or upper half of the number range.
- **Score Tracking** – Earn points for every correct guess.
- **Persistent Scoreboard** – Your scores are saved in `scoreboard.txt`, so they remain available between sessions.
- **Top 10 Leaderboard** – View the ten highest scores.
- **Colored Terminal Output** – Different colors make the game more interactive and readable.

## 🎮 Difficulty Levels

| Difficulty | Number Range | Rounds |
|:---|:---:|:---:|
| 🟢 Easy | 1–100 | 5 |
| 🟡 Medium | 1–200 | 10 |
| 🔵 Hard | 1–300 | 15 |
| 🔴 Insane | 1–400 | 20 |

The higher the difficulty, the larger the number range and the more rounds you must complete.

## 🚀 Getting Started

### Prerequisites

Make sure you have installed:

- [Rust](https://www.rust-lang.org/tools/install)
- Cargo (included with Rust)

### Installation

1. Clone this repository:

   ```bash
   git clone https://github.com/AlpinRamdalisAkbar/rust_guesing_game.git
   ```

2. Navigate to the project directory:

   ```bash
   cd your-repository
   ```

3. Build and run the project:

   ```bash
   cargo run
   ```

## 🕹️ How to Play

### 1. Choose a Game Mode

When you start the application, you will see the main menu:

```text
Welcome to guessing game
choose mode (score/play/exit):
```

Available options:

- `play` – Start a new game.
- `score` – View the top 10 leaderboard.
- `exit` – Exit the application.

### 2. Enter Your Name

If you choose `play`, enter your name to register your score.

### 3. Select Your Difficulty

Choose one of the available difficulty levels:

```text
Choose your difficulty (Easy/Medium/Hard/Insane):
```

### 4. Guess the Number

The game will generate a random number and provide three hints:

- Whether the number is even or odd.
- Whether the number is prime.
- Whether the number is in the lower or upper half of the range.

For example:

```text
HINT!: The number is odd, prime, and in the lower half of 100!
Enter your guess:
```

Enter a positive integer and try to guess the correct number.

You earn **1 point for each correct guess**.

### 5. Continue Playing

After completing all rounds, you can choose whether to play another set of rounds.

```text
Continue? (y/n):
```

- `y` – Play another set of rounds using the same difficulty.
- `n` – Finish the game and save your total score.

### 6. View the Leaderboard

Choose `score` from the main menu to see the top 10 players, sorted by their total scores.

Example:

```text
===== TOP 10 SCORES =====
1. Alice : 15
2. Bob : 12
3. Charlie : 10
```

## 📁 Project Structure

```text
.
├── Cargo.toml
├── Cargo.lock
├── src/
│   └── main.rs
└── scoreboard.txt   # Generated when scores are saved
```

## 📦 Dependencies

This project uses the following external crates:

| Crate | Purpose |
|:---|:---|
| [colored](https://crates.io/crates/colored) | Adds colored terminal output. |
| [rand](https://crates.io/crates/rand) | Generates random numbers for the guessing game. |

Standard Rust libraries are also used for file handling, input/output operations, and thread sleeping.

## 🛠️ Built With

- **Language:** Rust
- **Package Manager:** Cargo
- **Interface:** Command-line interface (CLI)

## 📝 License

This project is open-source. Feel free to explore, modify, and learn from the code.

---

*Built as a Rust learning project to practice enums, structs, pattern matching, functions, random number generation, and file handling.*
