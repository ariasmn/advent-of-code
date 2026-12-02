use std::{cmp::Reverse, collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("input.txt").expect("error reading input");
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        let n: u64 = line.parse().expect("input should only contains integers");
        *counts.entry(n).or_default() += 1;
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|x| Reverse(x.1));

    let part1: u64 = ranked.iter().take(3).map(|&(key, _)| key).product();

    println!("part1: {part1}")
}
