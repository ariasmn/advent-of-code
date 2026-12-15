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

    println!("Part 1: {}", part1(&instructions))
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
