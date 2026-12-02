use std::fs;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/02/input.txt");
const ORDER: &str = "rvbgyo"; // This is how to order to maximize the steps.

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");

    let mut ordered = String::with_capacity(input.len());
    for line in input.lines() {
        // Create a vector of chars of each line so we can iterate and order.
        let mut chars: Vec<char> = line.chars().collect();
        chars.sort_unstable_by_key(|&c| match ORDER.find(c) {
            Some(rank) => rank,
            None => panic!("unexpected {c:?}"), // This should never happen anyway
        });
        ordered.extend(chars); // Push to the string basically
        ordered.push('\n');
    }

    println!("Part 1: {}", total_distance(&input));
    println!("Part 2: {}", total_distance(&ordered));
}

fn total_distance(input: &str) -> i32 {
    let mut dist = 0;
    let mut current_pos = 0;

    for line in input.lines() {
        for c in line.chars() {
            let value: i32 = match c {
                'r' => 0,
                'o' => 1,
                'y' => 2,
                'g' => 3,
                'b' => 4,
                'v' => 5,
                _ => panic!("unexpected {c:?}"),
            };
            // Typical modular arithmetic problem
            let step = (value - current_pos + 6) % 6;
            dist += if step == 0 { 6 } else { step };
            current_pos = value;
        }
    }
    return dist;
}
