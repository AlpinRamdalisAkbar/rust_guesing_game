# 🎯 Number Guessing Game

A simple command-line number guessing game built with **Rust**. Test your ability to guess randomly generated numbers using hints about their properties, including parity (even or odd), primality (prime or not prime), and numerical range.

## ✨ Features

- **Four Difficulty Levels** – Choose between Easy, Medium, Hard, and Insane.
- **Random Number Generation** – Each round generates a random number within the selected difficulty's range.
- **Hint System** – Receive three hints before making your guess:
  - Whether the number is even or odd.
  - Whether the number is prime or not prime.
  - Whether the number is in the lower or upper half of the range.
- **Scoring System** – Earn one point for every correct guess.
- **Multiple Games** – Play multiple sessions without restarting the application.
- **Colored Terminal Output** – Different colors make game information easier to distinguish.

## 🎮 Difficulty Levels

| Difficulty | Rounds | Number Range |
|:---|:---:|:---:|
| 🟢 Easy | 5 | 1–100 |
| 🟡 Medium | 10 | 1–200 |
| 🔵 Hard | 15 | 1–300 |
| 🔴 Insane | 20 | 1–400 |

## 🛠️ Requirements

- [Rust](https://www.rust-lang.org/tools/install) (latest stable version recommended)
- Cargo (included with Rust)

## 📦 Installation

**1. Clone the repository**

```bash
git clone https://github.com/AlpinRamdalisAkbar/rust_guesing_game.git
```

**2. Navigate to the project directory**

```bash
cd YOUR_REPOSITORY
```

**3. Build and run the project**

```bash
cargo run
```

Alternatively, build an optimized executable:

```bash
cargo build --release
```

## 🕹️ How to Play

**1. Enter your name**

The game will first ask you to enter your name.

**2. Choose a difficulty**

Select one of the four available difficulty levels:

```text
Easy / Medium / Hard / Insane
```

**3. Guess the number**

The game generates a random number and provides three hints.

For example:

```text
HINT!: The number is odd, prime, and in the lower half of 100!

Enter your guess: 37
Correct!
```

**4. Earn points**

You receive one point for every correct guess. At the end of each game session, your current score will be displayed.

**5. Play again**

Choose whether to continue playing or finish the game.

Your scores from multiple sessions will accumulate into your final score.

## 📚 Dependencies

This project uses the following Rust crates:

- [colored](https://crates.io/crates/colored) – Adds colored output to the terminal.
- [rand](https://crates.io/crates/rand) – Generates random numbers.

## 🧠 What I Learned

This project was built as a Rust learning exercise and helped me practise:

- Enums and pattern matching (`match`).
- Structs and methods.
- Ownership and borrowing.
- Mutable references (`&mut`).
- Option types (`Option<T>`).
- Loops and conditional statements.
- Random number generation.
- User input handling.
- Basic mathematical algorithms, including prime number checking.

## 📄 License

This project is open-source and available under the [MIT License](LICENSE), if a LICENSE file is included in the repository.
