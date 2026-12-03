use std::{
    collections::HashMap,
    iter::{self},
};

use adventofcode26::get_day_input;
use itertools::Itertools;

const PATTERN: &str = "roygbv";

fn get_step_distance(a: char, b: char) -> i8 {
    let enumerated: Vec<(char, isize)> = PATTERN.chars().zip(0..).collect();

    let index_a = enumerated.iter().find(|x| x.0 == a).unwrap().1;
    let index_b = enumerated.iter().find(|x| x.0 == b).unwrap().1;

    match (index_a, index_b) {
        (a, b) if a < b => (b - a) as i8,
        (a, b) if a > b => (b - a + 6) as i8,
        (_, _) => 6,
    }
}

fn compute_distance(input: &str) -> i32 {
    let initial_char: char = input.chars().nth(0).unwrap();

    let pairs: Vec<(char, char)> = format!("{initial_char}{input}")
        .chars()
        .into_iter()
        .tuple_windows::<(_, _)>()
        .collect();

    let result = pairs
        .iter()
        .map(|(a, b)| get_step_distance(*a, *b) as i32)
        .sum::<i32>();

    result
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let day = get_day_input(2)?;
    let input: String = day
        .input
        .chars()
        .filter(|&c| c != '\n' && c != '\r')
        .collect();

    let result = compute_distance(&input);

    println!("Part 1: {:?}", result);

    // ------------ part 2 ---------------- //

    let zip_unique: Vec<(char, i32)> = input.chars().unique().zip(iter::repeat(0)).collect();

    let mut hash_count: HashMap<char, i32> = zip_unique.into_iter().collect();

    for elem in input.chars() {
        if let Some(value) = hash_count.get_mut(&elem) {
            *value += 1;
        }
    }

    let mut reordered = String::new();

    for c in "rvbgyo".chars() {
        let n: usize = hash_count.get(&c).copied().unwrap_or(0) as usize;
        let repeated: String = iter::repeat(c).take(n).collect();
        reordered = format!("{}{}", reordered, repeated);
    }

    let result = compute_distance(&reordered);

    println!("Part 2: {result}");

    Ok(())
}
