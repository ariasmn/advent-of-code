use std::{cmp::Reverse, collections::HashMap, fs};

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/01/input.txt");

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        let n: u64 = line.parse().expect("input should only contain integers");
        *counts.entry(n).or_default() += 1;
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|x| Reverse(x.1));

    let part1: u64 = ranked.iter().take(3).map(|&(key, _)| key).product();
    let part2: u64 = ranked.iter().rev().take(3).map(|&(key, _)| key).product();

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
