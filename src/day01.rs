use std::collections::HashMap;

use crate::util;

fn get_sorted_counts(text: &str) -> Vec<(u32, u32)> {
    let tmp: Vec<u32> = util::parse_from_text_lines(text).unwrap();
    let mut counts: HashMap<u32, u32> = HashMap::new();
    tmp.iter().for_each(|n| {
        *counts.entry(*n).or_default() += 1;
    });
    let mut counts: Vec<(u32, u32)> = counts.into_iter().collect();
    counts.sort_by_key(|(_, c)| *c);
    counts
}

fn part1(text: &str) {
    let counts = get_sorted_counts(text);
    let res: u32 = get_sorted_counts(text)
        .iter()
        .skip(counts.len() - 3)
        .map(|(a, _)| *a)
        .reduce(|a, b| a * b)
        .unwrap();
    println!("day 1 part 1: {res}");
}

fn part2(text: &str) {
    let counts = get_sorted_counts(text);
    let res: u32 = counts
        .iter()
        .take(3)
        .map(|(a, _)| *a)
        .reduce(|a, b| a * b)
        .unwrap();
    println!("day 1 part 2: {res}");
}

pub fn compute() {
    let text = util::read_input_file(1).unwrap().trim().to_owned();
    part1(&text);
    part2(&text);
}
