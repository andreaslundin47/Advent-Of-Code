use std::collections::HashMap;

use itertools::Itertools;

fn main() {
    let input = include_str!("../input.txt").trim();

    let ids: Vec<usize> = input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .collect();

    let mut counts: HashMap<usize, usize> = HashMap::new();

    for &id in &ids {
        *counts.entry(id).or_default() += 1;
    }

    let most_common_prod: usize = counts
        .iter()
        .sorted_by_key(|(_id, count)| **count)
        .rev()
        .take(3)
        .map(|(id, _)| id)
        .product();

    println!("Part 1. {}", most_common_prod);

    let least_common_prod: usize = counts
        .iter()
        .sorted_by_key(|(_id, count)| **count)
        .take(3)
        .map(|(id, _)| id)
        .product();

    println!("Part 2. {}", least_common_prod);
}
