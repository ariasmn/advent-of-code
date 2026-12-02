use std::fs;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/02/input.txt");

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");

    println!("Part 1: {}", part1(input));
}

fn part1(input: String) -> i32 {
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
