use std::fs;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/08/input.txt");

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");

    // We know that there are always 3 lines, each of them "Label: value".
    let lines: Vec<&str> = input.lines().collect();
    let seed = lines[0].rsplit_once(": ").unwrap().1.to_string();
    let start: usize = lines[1].rsplit_once(": ").unwrap().1.parse().unwrap();
    let length: usize = lines[2].rsplit_once(": ").unwrap().1.parse().unwrap();

    println!("Part 1: {}", part1(seed, start, length));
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
