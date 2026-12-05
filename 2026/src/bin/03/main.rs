use std::{
    collections::{HashMap, HashSet},
    fs,
};

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/03/input.txt");

#[derive(Hash, PartialEq, Eq, Debug)]
struct Point {
    row: usize,
    col: usize,
}

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");
    let mut trees: HashSet<Point> = HashSet::new();
    let mut rows: HashMap<usize, Vec<usize>> = HashMap::new(); // This maps on each row in which colums there are trees.

    for (row, line) in input.lines().enumerate() {
        for (col, char) in line.chars().enumerate() {
            if char == '#' {
                trees.insert(Point { row, col });
                rows.entry(row).or_default().push(col); // We do it here to avoid iterating over the trees again, no need to.
            }
        }
    }

    println!("Part 1: {}", part1(&trees, &rows));
    println!("Part 2: {}", part2(&trees));
}

fn part1(trees: &HashSet<Point>, rows: &HashMap<usize, Vec<usize>>) -> i32 {
    let mut squares = 0;
    for (&row, cols) in rows {
        // Loops the trees in a row
        for (i, &c1) in cols.iter().enumerate() {
            // This is to avoid looping over columns after the first tree so we can avoid pairing with itself.
            for &c2 in &cols[i + 1..] {
                let distance = c2 - c1; // Calculate the distance between top left and top right vortices.
                let bottom = row + distance; // Where should the down left and down right vortices be.

                // Check if exist in our hash set of trees.
                if trees.contains(&Point {
                    row: bottom,
                    col: c1,
                }) && trees.contains(&Point {
                    row: bottom,
                    col: c2,
                }) {
                    squares += 1;
                }
            }
        }
    }
    return squares;
}

// Tried a bunch of stuff but couldn't wrap my head around this (and sadly I don't have as much time as I'd like), so
// I got how to do this part from the linked writeup, the writing there is super good:
// https://www.reddit.com/r/adventofcode/s/bpEWB6uVjM
// The idea is to rotate the vector between two trees by 90 degrees to get the other two corners.
fn part2(trees: &HashSet<Point>) -> i32 {
    let mut rotated_squares = 0;
    for top_left in trees {
        // Use top_left as the topmost-leftmost corner of the square.
        for right_corner in trees {
            let row_distance = right_corner.row as isize - top_left.row as isize; // Row distance from top_left to right_corner.
            let col_distance = right_corner.col as isize - top_left.col as isize; // Column distance from top_left to right_corner.

            // Only use right_corner if it is to the right (or down-right) of top_left, so each square is counted once.
            if row_distance < 0 || col_distance <= 0 {
                continue;
            }

            // Rotate the vector top_left -> right_corner by 90 degrees:
            // (row_distance, col_distance) becomes (col_distance, -row_distance).
            let bottom_left_row = top_left.row as isize + col_distance; // Row of the bottom-left corner.
            let bottom_left_col = top_left.col as isize - row_distance; // Column of the bottom-left corner.
            let bottom_right_row = right_corner.row as isize + col_distance; // Row of the bottom-right corner.
            let bottom_right_col = right_corner.col as isize - row_distance; // Column of the bottom-right corner.

            // If a corner is outside the grid, it cannot be a tree.
            if bottom_left_row < 0
                || bottom_left_col < 0
                || bottom_right_row < 0
                || bottom_right_col < 0
            {
                continue;
            }

            // Check if both remaining corners exist in our hash set of trees.
            if trees.contains(&Point {
                row: bottom_left_row as usize,
                col: bottom_left_col as usize,
            }) && trees.contains(&Point {
                row: bottom_right_row as usize,
                col: bottom_right_col as usize,
            }) {
                rotated_squares += 1;
            }
        }
    }

    return rotated_squares;
}
