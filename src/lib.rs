use std::{ops::Deref, str::FromStr};

const INPUT_DIR: &str = "./inputs";
const EXAMPLE_DIR: &str = "./examples";

#[derive(Debug, Clone)]
pub struct Text(String);

impl Text {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.0.lines()
    }

    pub fn lines_vec(&self) -> Vec<&str> {
        self.0.lines().collect()
    }

    pub fn parse_lines<T: FromStr>(&self) -> Result<Vec<T>, T::Err> {
        self.0.lines().map(str::parse).collect()
    }
}

impl Deref for Text {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

#[derive(Debug)]
pub struct DayInput {
    pub example: Text,
    pub real: Text,
}

fn read(path: String) -> Result<Text, Box<dyn std::error::Error>> {
    std::fs::read_to_string(&path)
        .map(Text)
        .map_err(|e| format!("failed to read {path}: {e}").into())
}

pub fn get_day_input(day: u8) -> Result<DayInput, Box<dyn std::error::Error>> {
    Ok(DayInput {
        example: read(format!("{EXAMPLE_DIR}/day{day}.txt"))?,
        real: read(format!("{INPUT_DIR}/day{day}.txt"))?,
    })
}
