use std::fs;

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/09/input.txt");
const TRACES: [char; 6] = ['|', '-', 'F', '7', 'L', 'J'];
const ROW_OFFSETS: [isize; 4] = [-1, 0, 1, 0]; // up, right, down, left
const COL_OFFSETS: [isize; 4] = [0, 1, 0, -1];

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");
    let mut grid: Vec<Vec<char>> = Vec::new();
    for line in input.lines() {
        grid.push(line.chars().collect());
    }

    println!("Part 1: {}", part1(grid));
}

fn part1(mut grid: Vec<Vec<char>>) -> i64 {
    // We can do a foreach but we need the size anyway to check the out of bounds so this is cleaner.
    let height = grid.len();
    let width = grid[0].len();

    // The idea here is to keep on looping until there are no new changes.
    // This is because a broken trace can't be fixed until another one gets fixed.
    // A bit naive and won't probably work for part 2 but let's see.
    loop {
        let mut changed = false;
        for row in 0..height {
            for col in 0..width {
                // We only need to fix the dots which are the damaged traces
                if grid[row][col] != '.' {
                    continue;
                }

                // Shapes that agree with all known neighbours.
                let mut remaining: Vec<char> = Vec::new();

                for &shape in &TRACES {
                    let mut valid_shape = true;

                    for dir in 0..4 {
                        // Neighbour coordinates in this direction.
                        // We use signed so a negative number do not crash and we check out of bounds.
                        let neighbour_row = row as isize + ROW_OFFSETS[dir];
                        let neighbour_col = col as isize + COL_OFFSETS[dir];

                        // Out of bounds behaves like an obstruction: it cannot connect.
                        if neighbour_row < 0
                            || neighbour_row >= height as isize
                            || neighbour_col < 0
                            || neighbour_col >= width as isize
                        {
                            if connects(shape, dir) {
                                valid_shape = false;
                                break;
                            }
                            continue;
                        }

                        // If the neighbour is a valid coordinate, we check what can we do given
                        // the neighbour.
                        let neighbour = grid[neighbour_row as usize][neighbour_col as usize];

                        // Unknown neighbour: imposes no restriction yet.
                        if neighbour == '.' {
                            continue;
                        }

                        // The neighbour is in direction `dir` from us. From the
                        // neighbour's point of view we are in the opposite direction:
                        // up <-> down (0 <-> 2), right <-> left (1 <-> 3).
                        let back = (dir + 2) % 4;

                        // Both sides must agree: both connect or neither connects.
                        if connects(shape, dir) != connects(neighbour, back) {
                            valid_shape = false;
                            break;
                        }
                    }
                    // If it's a valid shape, we store in the possible shapes vec.
                    if valid_shape {
                        remaining.push(shape);
                    }
                }
                // We only change the shape if there's only a single possible shape.
                // If we have more than one, we ignore and maybe in the next grid iteration it will be just one.
                if remaining.len() == 1 {
                    grid[row][col] = remaining[0];
                    changed = true;
                }
            }
        }
        // The moment the iteration makes no changes to the grid, we can calculate based on it.
        if !changed {
            break;
        }
    }

    let mut total_microseconds: usize = 0;
    // Now that the grid has all the traces deduced, we can calculate.
    for row in 0..height {
        for col in 0..width {
            let base_time: usize = match grid[row][col] {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => continue,
            };
            total_microseconds += base_time * (1 + row + 1000 * col);
        }
    }

    return total_microseconds as i64;
}

// Does this tile connect in that direction?
// Directions are 0 = up, 1 = right, 2 = down, 3 = left.
fn connects(tile: char, dir: usize) -> bool {
    match tile {
        '|' => dir == 0 || dir == 2,
        '-' => dir == 1 || dir == 3,
        'F' => dir == 1 || dir == 2,
        '7' => dir == 2 || dir == 3,
        'L' => dir == 0 || dir == 1,
        'J' => dir == 0 || dir == 3,
        _ => false,
    }
}
