use std::{
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, Write},
};

use crate::data::Score;

pub fn write_file(name: &str, point: u32) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("scoreboard.txt")?;

    writeln!(file, "{name} : {point}")?;

    Ok(())
}

pub fn read_file() -> io::Result<Vec<Score>> {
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
