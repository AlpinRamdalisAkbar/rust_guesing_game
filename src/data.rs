#[derive(Debug, PartialEq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
    Insane,
}

#[derive(Debug)]
pub struct Score {
    pub name: String,
    pub count: u32,
}

#[derive(Debug, PartialEq)]
pub enum Mode {
    Scoreboard,
    Play,
    Exit,
}


impl Difficulty {
    pub fn from_str(choice: &str) -> Option<Self> {
        match choice.trim().to_lowercase().as_str() {
            "easy" => Some(Self::Easy),
            "medium" => Some(Self::Medium),
            "hard" => Some(Self::Hard),
            "insane" => Some(Self::Insane),
            _ => None,
        }
    }

    pub fn rounds(&self) -> u32 {
        match self {
            Self::Easy => 5,
            Self::Medium => 10,
            Self::Hard => 15,
            Self::Insane => 20
        }
    }

    pub fn range(&self) -> u32 {
        match self {
            Self::Easy => 100,
            Self::Medium => 200,
            Self::Hard => 300,
            Self::Insane => 400
        }
    }
}

impl Score {
    pub fn new(names: String, count: u32) -> Self {
        Self {
            name: names,
            count: count,
        }
    }

    pub fn add_count(&mut self, count: u32) {
        self.count += count;
    }
}

impl Mode {
    pub fn from_str(choice: &str) -> Option<Self> {
        match choice.trim().to_lowercase().as_str() {
            "score" => Some(Self::Scoreboard),
            "play" => Some(Self::Play),
            "exit" => Some(Self::Exit),
            _ => None,
        }
    }
}
