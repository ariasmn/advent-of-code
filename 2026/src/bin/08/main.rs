use std::fs;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/08/input.txt");

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");

    // We know that there are always 3 lines, each of them "Label: value".
    let lines: Vec<&str> = input.lines().collect();
    let seed = lines[0].rsplit_once(": ").unwrap().1.to_string();
    let start: usize = lines[1].rsplit_once(": ").unwrap().1.parse().unwrap();
    let length: usize = lines[2].rsplit_once(": ").unwrap().1.parse().unwrap();

    println!("Part 1: {}", part1(seed.clone(), start, length));
    println!("Part 2: {}", part2(seed, start, length));
}

fn part1(seed: String, start: usize, length: usize) -> String {
    // I think it's pretty clear what we need to do: iterate until we have a string lengthy enough so we can get the password.
    // I didn't know how this thing was called but yet again math people already solved this for me.
    // This is called a Triangular Number (https://en.wikipedia.org/wiki/Triangular_number)
    // and you can already see the formula we need to apply to get the value.

    // Why we compute this: the password sits at the 1-indexed positions
    // start..start+length-1 of the generated string, so the seed must be grown
    // until the string is at least this long:
    let needed_len = start + length - 1;

    // Step 1 appends 1 letter, step 2 appends 2 letters, and so on. So after
    // `steps` steps the string has grown by 1 + 2 + ... + steps, which is the
    // triangular number steps*(steps+1)/2:
    // https://en.wikipedia.org/wiki/Triangular_number
    //
    // left_chars = how many characters the string still has to grow to reach needed_len.
    let left_chars = needed_len - seed.len();

    // So we need the smallest `steps` whose triangular number is >= left_chars,
    // i.e. solve steps*(steps+1)/2 = left_chars for `steps` (the "triangular root"):
    // https://en.wikipedia.org/wiki/Triangular_number#Triangular_roots_and_tests_for_triangular_numbers
    //   steps = (sqrt(8*left_chars + 1) - 1) / 2
    // Round up with ceil() since we can't fall short and needs to be a whole number.
    let root = ((8 * left_chars + 1) as f64).sqrt();
    let steps = ((root - 1.0) / 2.0).ceil() as usize;

    // Grow the seed one step at a time, spelled out:
    let mut current = seed;
    for i in 0..steps {
        let step = i + 1; // step number: 1, 2, 3, ...
        let chars_to_append = &current[i..(i + step)]; // I just hate this syntax lol.
        let reversed: String = chars_to_append.chars().rev().collect();
        current.push_str(&reversed); // append the reversed letters to the string
    }

    // Using parentheses even though these are not needed but seems clear.
    // Start is 1-indexed, so subtract 1 to get the 0-based index
    return current[(start - 1)..(start + length - 1)].to_string();
}

// I did part1 using triangular numbers without knowing that it was the "correct" approach
// for part2. Still, this part2 took more time than it should.
// I knew I did some similar stuff earlier (2025 day 2), yet I couldn't think of an approach...
// Taking paper and pen and using a small seed like "abc" and doing 3 steps and trying to understand
// how to guess know a exact position without calculating is what helped me, but honestly it took way
// too much time knowing that I already understood and grasped the concept of triangular numbers...
fn part2(seed: String, start: usize, length: usize) -> String {
    // The puzzle moves the password 100_000_000_000_000 positions further down the string.
    let start = start + 100_000_000_000_000;

    // Same as part1.
    let needed_len = start + length - 1;
    let left_chars = needed_len - seed.len();
    let root = ((8 * left_chars + 1) as f64).sqrt();
    let total_steps = ((root - 1.0) / 2.0).ceil() as usize;

    // The idea here: go backwards from the final position of each password letter.
    // Step t appends the reversed slice [t-1 .. 2*t-1) of the string it had before,
    // and before step t the string length is seed.len() + (t-1)*t/2 (triangular number
    // of the previous steps). So at every step there are only two cases:
    //   - pos < len_before_step: the letter already existed before step t, so pos stays put.
    //   - pos >= len_before_step: the letter is inside the block step t appended, so we
    //     just undo the reversal and map pos back into the previous string.
    // After undoing all steps, pos is guaranteed to point into the original seed.
    let mut password = String::new();

    for letter_index in 0..length {
        // 0-based position of this password letter in the final string.
        let mut pos = start - 1 + letter_index;
        let mut step = total_steps;

        while step > 0 {
            // Length of the string before this step ran (triangular number again).
            let len_before_step = seed.len() + (step - 1) * step / 2;

            if pos >= len_before_step {
                // The letter is inside the block appended by this step. That block is
                // current[step-1 .. 2*step-1] reversed, so its offset comes from
                // position 2*step - 2 - offset in the previous string.
                let offset_in_block = pos - len_before_step;
                pos = 2 * step - 2 - offset_in_block;
            }
            // Else the letter was already there before this step, so pos doesn't change.
            step -= 1;
        }

        // All steps undone, so pos is inside the seed and the letter is just seed[pos].
        password.push(seed.as_bytes()[pos] as char);
    }

    return password;
}
