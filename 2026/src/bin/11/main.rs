use std::fs;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/11/input.txt");

#[derive(Debug, PartialEq)]
enum Operation {
    Addition,
    Substration,
}

#[derive(Debug)]
enum Inequality {
    GreaterThan,
    LessThan,
}

#[derive(Debug)]
struct Condition {
    inequality: Inequality,
    value: i64,
}

#[derive(Debug)]
struct Instruction {
    first_operand: String,
    second_operand: String,
    operation: Operation,
    condition: Option<Condition>,
}

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");

    let mut instructions: Vec<Instruction> = Vec::new();
    for line in input.lines() {
        // Remove the `acc = ` because it's redundant.
        // After that, we split by space and parse that knowing that:
        // 0 is the first operand
        // 1 is the operation
        // 2 is the second operand
        // 3 if exists, starts the condition.
        // 4 is always acc (maybe I did cheat by looking at the input?)
        // 5 is the inequality
        // 6 is the value
        // Split by whitespaces and have this inside a vec of strings.
        let ins: Vec<&str> = line.split_once("acc = ").unwrap().1.split(" ").collect();
        // Get the operation and possible condition
        let op: Operation = match ins[1] {
            "+" => Operation::Addition,
            _ => Operation::Substration,
        };
        let mut cond: Option<Condition> = None;
        if ins.len() > 3 {
            let ineq: Inequality = match ins[5] {
                "<" => Inequality::LessThan,
                _ => Inequality::GreaterThan,
            };
            cond = Some(Condition {
                inequality: ineq,
                value: ins[6].parse().unwrap(),
            })
        }

        instructions.push(Instruction {
            first_operand: ins[0].to_string(),
            second_operand: ins[2].to_string(),
            operation: op,
            condition: cond,
        });
    }

    println!("Part 1: {}", part1(&instructions));
    println!("Part 2: {}", part2(&instructions));
}

fn part1(instructions: &Vec<Instruction>) -> i64 {
    let mut acc = 2026;
    for ins in instructions {
        let first_op: i64;
        let second_op: i64;

        // First we check if the condition matches even before calculating.
        // The none evaluates to false if no condition straight away.
        // If cond exists, we check like that.
        // match is probably my favourite Rust thing lol.
        if match &ins.condition {
            None => false,
            Some(cond) => match cond.inequality {
                Inequality::LessThan => acc >= cond.value as i64,
                Inequality::GreaterThan => acc <= cond.value as i64,
            },
        } {
            continue;
        }

        // If an operand is acc, the other will be a number from what I can see in the input.
        if ins.first_operand == "acc" {
            first_op = acc;
            second_op = ins.second_operand.parse().unwrap();
        } else {
            first_op = ins.first_operand.parse().unwrap();
            second_op = acc;
        }

        // Now we do the operation itself.
        if ins.operation == Operation::Addition {
            acc = first_op + second_op;
        } else {
            acc = first_op - second_op;
        }
    }

    return acc;
}

// So obviously I tried what a burnt out person would do: reverse the instructions list and BFS baby!
// It worked for the test input but not for the real input obviously.
// Then I remembered that I already did something similar at some point in other years,
// which is working with ranges. Each condition can be met for a range of numbers.
// If we have to evaluate each number inside all the ranges (like I did with BFS) then this can carry on forever.
// So the idea is to work on sets on ranges to evaluate each condition.
fn part2(instructions: &Vec<Instruction>) -> i64 {
    // This will hold the ranges each reversed instruction can be evaluated to, and at the end,
    // will hold the ranges that produces item number 2026.
    let mut ranges: Vec<(i64, i64)> = vec![(2026, 2026)];

    for ins in instructions.iter().rev() {
        // Values before the instruction we're currently reversing.
        let mut before_ranges = Vec::new();

        for &(low, high) in &ranges {
            // Undo the arithmetic for the whole range. For example, if the
            // current range is (10, 20):
            //   acc + 5  -> (5, 15)
            //   acc - 5  -> (15, 25)
            //   50 - acc -> (30, 40)
            let before_range = if ins.operation == Operation::Addition {
                let value: i64 = if ins.first_operand == "acc" {
                    ins.second_operand.parse().unwrap()
                } else {
                    ins.first_operand.parse().unwrap()
                };
                (low - value, high - value)
            } else if ins.first_operand == "acc" {
                let value: i64 = ins.second_operand.parse().unwrap();
                (low + value, high + value)
            } else {
                let value: i64 = ins.first_operand.parse().unwrap();
                (value - high, value - low)
            };

            // We need both skipped and applied because we're collecting every
            // starting value that can produce 2026, not reversing one known
            // execution. For the same current value, one starting value may have
            // satisfied the condition and run the instruction, while another may
            // have failed it and skipped it, but both are valid paths.
            //   acc = acc + 10 if acc < 100
            //   95  -> condition true  -> ran     -> 105
            //   105 -> condition false -> skipped -> 105
            let (applied, skipped) = match &ins.condition {
                // No condition: it always ran, so there is no skipped case.
                None => (before_range, None),
                Some(cond) => match cond.inequality {
                    // acc < value:
                    //   ran:     before_range must be below value
                    //   skipped: value stays the same and must be >= value
                    Inequality::LessThan => (
                        (before_range.0, before_range.1.min(cond.value - 1)),
                        Some((low.max(cond.value), high)),
                    ),
                    // acc > value:
                    //   ran:     before_range must be above value
                    //   skipped: value stays the same and must be <= value
                    Inequality::GreaterThan => (
                        (before_range.0.max(cond.value + 1), before_range.1),
                        Some((low, high.min(cond.value))),
                    ),
                },
            };

            // Keep the applied range only if it contains values.
            if applied.0 <= applied.1 {
                before_ranges.push(applied);
            }

            // Keep the skipped range only if it exists and contains values.
            if let Some(skipped) = skipped {
                if skipped.0 <= skipped.1 {
                    before_ranges.push(skipped);
                }
            }
        }

        // Merge overlapping or touching ranges so the list doesn't grow forever.
        // Sort first so ranges that can be merged are next to each other.
        before_ranges.sort_unstable();
        let mut merged: Vec<(i64, i64)> = Vec::new();
        for (low, high) in before_ranges {
            // This works because we're iterating over a sorted before_ranges.
            if let Some(last) = merged.last_mut() {
                // They overlap or touch: (445, 459) + (460, 470) -> (445, 470).
                if low <= last.1 + 1 {
                    last.1 = last.1.max(high);
                    continue;
                }
            }

            // No overlap with the last merged range, so start a new one.
            merged.push((low, high));
        }

        ranges = merged; // Starting point for the next instruction!
    }

    let mut count = 0;
    for &(low, high) in &ranges {
        count += high - low + 1;
        // Seems stupid but the +1 because the ranges are inclusive. Maybe I'm just tired at this point
        // but took some time until I found lol.
    }

    return count;
}
