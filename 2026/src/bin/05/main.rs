use std::{
    collections::{HashSet, VecDeque},
    fs,
};

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/05/input.txt");

#[derive(Debug)]
enum Button {
    Append(u64),       // [A]
    Multiply(u64),     // [*A]
    Divide(u64),       // [/A]
    Replace(u64, u64), // [A->B]
    Octal,             // [oct]
    Backspace,         // [bksp]
}

// `impl` does not declare a new type, it opens the one declared above and files
// what's inside under `Button::`.
impl Button {
    fn apply(&self, value: u64) -> u64 {
        match self {
            Button::Append(digit) => {
                if value == 0 {
                    *digit
                } else {
                    value * 10 + digit // At least on my input we only have single digit numbers so this should work.
                }
            }
            Button::Multiply(factor) => value * factor,
            Button::Divide(divisor) => value / divisor,
            // A bit of a trick here but feels like it should always work.
            Button::Replace(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .expect("replacement digits are a number"),
            Button::Octal => format!("{value:o}")
                .parse()
                .expect("octal digits are a number"),
            Button::Backspace => value / 10,
        }
    }
}

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");
    let mut buttons: Vec<Button> = Vec::new();
    for token in input.split_whitespace() {
        let inner = token.trim_start_matches('[').trim_end_matches(']');
        let button = match inner {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            _ => {
                if let Some(rest) = inner.strip_prefix('*') {
                    Button::Multiply(rest.parse().expect("multiplier is a number"))
                } else if let Some(rest) = inner.strip_prefix('/') {
                    Button::Divide(rest.parse().expect("divisor is a number"))
                } else if let Some((from, to)) = inner.split_once("->") {
                    Button::Replace(
                        from.parse().expect("replaced number is a number"),
                        to.parse().expect("replacement is a number"),
                    )
                } else {
                    Button::Append(inner.parse().expect("appended number is a number"))
                }
            }
        };
        buttons.push(button);
    }

    println!("Part 1: {}", part1(&buttons));
    println!("Part 2: {}", part2(&buttons));
}

// Good old BFS!
fn part1(buttons: &[Button]) -> u64 {
    let mut visited: HashSet<u64> = HashSet::new();
    visited.insert(0);

    let mut queue: VecDeque<(u64, u32)> = VecDeque::new(); // The BFS queue
    queue.push_back((0, 0)); // Start at 0 having pressed nothing

    while let Some((current_value, presses)) = queue.pop_front() {
        if presses == 3 {
            continue; // No presses left, so this value has nothing new to give
        }

        for button in buttons {
            let next_value = button.apply(current_value);
            if visited.insert(next_value) {
                queue.push_back((next_value, presses + 1)); // We append new values to the queue
            }
        }
    }

    visited.iter().sum()
}

// Same BFS, but without the press limit. The four digit screen makes the state
// space finite (0..=9999), so the search always ends. Presses that would go over
// four digits do nothing, so we simply don't enqueue them.
fn part2(buttons: &[Button]) -> u64 {
    let mut visited: HashSet<u64> = HashSet::new();
    visited.insert(0);

    let mut queue: VecDeque<u64> = VecDeque::new();
    queue.push_back(0);

    while let Some(current_value) = queue.pop_front() {
        for button in buttons {
            let next_value = button.apply(current_value);
            if next_value <= 9999 && visited.insert(next_value) {
                queue.push_back(next_value);
            }
        }
    }

    visited.iter().sum()
}
