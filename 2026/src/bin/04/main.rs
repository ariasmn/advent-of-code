use std::fs;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/04/input.txt");

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");
    let single_barcode: String = input.lines().collect();
    let mut total = 0;

    for barcode in input.lines() {
        total += min_instructions(barcode);
    }

    println!("Part 1: {total}");
    println!("Part 2: {}", min_instructions(&single_barcode));
}

// We split the barcode into blocks of length k and try k from smallest to largest
// (brute force). With a block of length k, the modulo tells us which instruction
// prints each position: position % k. If a known color lands in a slot that already
// has a different known color, that k is impossible. A '?' is ignored because it can
// be any color and never causes a conflict. The first k that works is the minimum;
// the barcode length always works because then every position gets its own instruction.
// Again, I interpret this as modular arithmetic (maybe wrongly?).
fn min_instructions(barcode: &str) -> usize {
    let barcode_len = barcode.len(); // Every color is one byte, so this is also the number of colors.

    for index in 0..barcode_len {
        let instruction_count = index + 1;
        // This vector is the instruction list we would give the printer.
        // `None` means we haven't decided the color of that instruction yet.
        let mut instructions: Vec<Option<char>> = vec![None; instruction_count];
        let mut possible = true;

        for (position, color) in barcode.chars().enumerate() {
            // A damaged color can be anything, so it cannot conflict with anything.
            if color == '?' {
                continue;
            }
            let instruction = position % instruction_count;

            // I hate this language but this match thing is pretty awesome lol.
            match instructions[instruction] {
                None => instructions[instruction] = Some(color), // Slot is empty, can be anything so store.
                Some(chosen) if chosen != color => {
                    // The same instruction would have to print two different colors,
                    // so this instruction count cannot work.
                    possible = false;
                    break;
                }
                _ => {} // We already handled all the other cases, this is "same color" so nothing to do.
            }
        }
        if possible {
            return instruction_count; // First one that works is the cheapest.
        }
    }
    return barcode_len;
}
