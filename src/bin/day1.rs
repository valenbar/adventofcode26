use itertools::Itertools;
use std::{collections::HashMap, iter};

use adventofcode26::get_day_input;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let day = get_day_input(1)?;

    let input = day.input;

    let input_list = input
        .lines()
        .map(|line| line.parse::<i16>().unwrap())
        .collect::<Vec<i16>>();

    let zip_unique: Vec<(i16, i32)> = input_list
        .iter()
        .copied()
        .unique()
        .zip(iter::repeat(0))
        .collect();

    let mut hash_count: HashMap<i16, i32> = zip_unique.into_iter().collect();

    for elem in &input_list {
        if let Some(value) = hash_count.get_mut(&elem) {
            *value += 1;
        }
    }

    let sorted: Vec<(&i16, &i32)> = hash_count
        .iter()
        .sorted_by(|a, b| Ord::cmp(&a.1, &b.1).reverse())
        .collect();

    let result_pt1 = sorted
        .iter()
        .take(3)
        .map(|item| i32::from(*item.0))
        .product::<i32>();

    println!("pt1: {:?}", result_pt1);

    let result_pt2 = sorted
        .iter()
        .rev()
        .take(3)
        .map(|item| i32::from(*item.0))
        .product::<i32>();
    println!("pt2: {:?}", result_pt2);

    Ok(())
}
