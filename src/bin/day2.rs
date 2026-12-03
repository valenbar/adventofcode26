use adventofcode26::get_day_input;
use itertools::Itertools;

fn get_distance(a: char, b: char) -> i8 {
    let pattern = "roygbv";
    let enumerated: Vec<(char, isize)> = pattern.chars().zip(0..).collect();

    let index_a = enumerated.iter().find(|x| x.0 == a).unwrap().1;
    let index_b = enumerated.iter().find(|x| x.0 == b).unwrap().1;

    match (index_a, index_b) {
        (a, b) if a < b => (b - a) as i8,
        (a, b) if a > b => (b - a + 6) as i8,
        (_, _) => 6,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let day = get_day_input(2)?;
    let input: String = day
        .input
        .chars()
        .filter(|&c| c != '\n' && c != '\r')
        .collect();

    let initial_char: char = input.chars().nth(0).unwrap();

    let pairs: Vec<(char, char)> = format!("{initial_char}{input}")
        .chars()
        .into_iter()
        .tuple_windows::<(_, _)>()
        .collect();

    println!("pairs: {:?}", pairs);

    let result = pairs
        .iter()
        .map(|(a, b)| get_distance(*a, *b) as i32)
        .sum::<i32>();

    println!("{:?}", result);

    Ok(())
}
