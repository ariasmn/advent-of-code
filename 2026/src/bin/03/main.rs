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

    let mut squares = 0;
    for (&row, cols) in &rows {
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

    println!("Part 1: {}", squares);
}
