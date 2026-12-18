use adventofcode26::get_day_input;
use std::error::Error;

#[derive(PartialEq, Eq)]
struct Position(usize, usize);

#[derive(PartialEq, Eq)]
struct Square {
    tl: Position,
    tr: Position,
    bl: Position,
    br: Position,
}

#[derive(Debug)]
struct Forest {
    pub width: usize,
    pub height: usize,
    pub trees: Vec<Vec<bool>>,
}

impl Forest {
    pub fn new(input: Vec<&str>) -> Self {
        Self {
            width: input.first().unwrap().len(),
            height: input.len(),
            trees: input
                .iter()
                .map(|line| line.chars().map(|char| char == '#').collect())
                .collect(),
        }
    }

    fn get_square_candidates(&self, x: usize, y: usize) -> &[Square] {
        todo!()
    }

    pub fn get_squares(&self, x: usize, y: usize) -> Option<&[Square]> {
        Some(todo!())
    }
}

impl std::fmt::Display for Forest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for line in &self.trees {
            let l = line
                .iter()
                .map(|x| if *x { '󰐅' } else { '' })
                .collect::<String>();
            writeln!(f, "{l}")?;
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = get_day_input(3)?;
    let forest = Forest::new(input.example.lines_vec());
    println!(
        "width: {}, height: {}\n{forest}",
        forest.width, forest.height
    );

    Ok(())
}
