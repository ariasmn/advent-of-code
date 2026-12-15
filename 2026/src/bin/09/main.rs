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

    println!("Part 1: {}", part1(&mut grid));
    println!("Part 2: {}", part2(grid));
}

fn part1(grid: &mut Vec<Vec<char>>) -> i64 {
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

    return calculate(grid);
}

// Excuse the mess but obviously this was too much for me.
// I don't think part1 was super hard but this one... I couldn't even start to be honest.
// I found this comment in Reddit https://www.reddit.com/r/adventofcode/s/zQAK6JgjqN which really helped me.
// So the idea is that we start from the part1 grid, which is the deduced one with the rules we had at the moment.
// The traces left need to be resolved; the extra trick is a "lookahead".
// Other Reddit solutions mentioned the similarity to a Sudoku: sometimes you need to check "what would happen"
// if you place a number in a specific square.
// The idea here is similar: we must not close a loop while there are still traces outside it.
// We only allow closing a loop once it contains every trace on the board (nothing is left outside).
// If we close one early, we end up leaving other possible traces outside, so we only do at the end when there are no other possibilities.
// After fixing a single trace, we do part1 again and keep on repeating.
fn part2(mut grid: Vec<Vec<char>>) -> i64 {
    // Part 2 starts from the grid already deduced in part 1.
    // The new idea is to avoid closing a loop before using every trace.
    let height = grid.len();
    let width = grid[0].len();

    // Keep looping because fixing a cell can create new required/blocked sides for others.
    loop {
        let mut changed = false;

        for row in 0..height {
            for col in 0..width {
                // We only need to fix the dots which are the damaged traces
                if grid[row][col] != '.' {
                    continue;
                }

                // Sides of this dot can be:
                // - required: a known trace pointing at us (must connect)
                // - blocked: out of bounds, '#', or a known trace not pointing here (cannot connect)
                // - free: an unknown '.' neighbour (could connect either way)
                let mut required_dir = 0;
                let mut required_count = 0;
                let mut blocked_count = 0;
                let mut free_dirs = [0usize; 2];
                let mut free_count = 0;

                for dir in 0..4 {
                    let neighbour_row = row as isize + ROW_OFFSETS[dir];
                    let neighbour_col = col as isize + COL_OFFSETS[dir];

                    // Out of bounds behaves like an obstruction: it cannot connect.
                    if neighbour_row < 0
                        || neighbour_row >= height as isize
                        || neighbour_col < 0
                        || neighbour_col >= width as isize
                    {
                        blocked_count += 1;
                        continue;
                    }

                    // If the neighbour is a valid coordinate, we check what can we do given
                    // the neighbour.
                    let neighbour = grid[neighbour_row as usize][neighbour_col as usize];
                    if neighbour == '.' {
                        // Unknown neighbour: free side, remember its direction.
                        if free_count < 2 {
                            free_dirs[free_count] = dir;
                        }
                        free_count += 1;
                        continue;
                    }
                    if neighbour == '#' {
                        // Obstruction: blocked side.
                        blocked_count += 1;
                        continue;
                    }

                    // The neighbour is in direction `dir` from us. From the
                    // neighbour's point of view we are in the opposite direction:
                    // up <-> down (0 <-> 2), right <-> left (1 <-> 3).
                    let back = (dir + 2) % 4;
                    if connects(neighbour, back) {
                        // Neighbour points at us: required side.
                        required_dir = dir;
                        required_count += 1;
                    } else {
                        blocked_count += 1;
                    }
                }

                // The new part 2 rule only applies with 1 required, 1 blocked and 2 free sides.
                // In this case there are only two possible shapes: the required side
                // plus either of the two free sides. The lookahead tells us which free
                // side would close a loop early.
                if required_count != 1 || blocked_count != 1 || free_count != 2 {
                    continue;
                }

                // Follow the chain starting from the required trace, away from this cell.
                let start_row = row as isize + ROW_OFFSETS[required_dir];
                let start_col = col as isize + COL_OFFSETS[required_dir];
                let mut current_row = start_row as usize;
                let mut current_col = start_col as usize;
                let mut came_from = (required_dir + 2) % 4;
                let mut end_free = None;

                // Walk along the fixed trace chain until it ends at a free tile,
                // a wall, the edge of the board, or an invalid connection.
                loop {
                    let tile = grid[current_row][current_col];

                    // Pick the other connection of the current trace, not the side we came from.
                    let mut next_dir = 0;
                    let mut found = false;
                    for dir in 0..4 {
                        if dir != came_from && connects(tile, dir) {
                            next_dir = dir;
                            found = true;
                            break;
                        }
                    }
                    if !found {
                        break;
                    }

                    let next_row = current_row as isize + ROW_OFFSETS[next_dir];
                    let next_col = current_col as isize + COL_OFFSETS[next_dir];
                    // Out of bounds means the chain ended.
                    if next_row < 0
                        || next_row >= height as isize
                        || next_col < 0
                        || next_col >= width as isize
                    {
                        break;
                    }

                    let nr = next_row as usize;
                    let nc = next_col as usize;
                    let next_tile = grid[nr][nc];
                    if next_tile == '.' {
                        // We reached a free tile: remember where the chain ends.
                        end_free = Some((nr, nc));
                        break;
                    }
                    // Stopped at a wall or a trace that does not connect back.
                    if next_tile == '#' || !connects(next_tile, (next_dir + 2) % 4) {
                        break;
                    }

                    // Keep walking along the fixed trace.
                    current_row = nr;
                    current_col = nc;
                    came_from = (next_dir + 2) % 4;
                }

                // If the chain's other end touches one of our free neighbours,
                // connecting there would close a loop early.
                for i in 0..2 {
                    let free_dir = free_dirs[i];
                    let free_row = row as isize + ROW_OFFSETS[free_dir];
                    let free_col = col as isize + COL_OFFSETS[free_dir];
                    if end_free != Some((free_row as usize, free_col as usize)) {
                        continue;
                    }

                    // That direction is forbidden, so the shape uses the required side
                    // and the other free side.
                    let other_dir = free_dirs[1 - i];
                    let a = required_dir.min(other_dir);
                    let b = required_dir.max(other_dir);

                    // Match the pair of directions to its trace shape.
                    grid[row][col] = match (a, b) {
                        (0, 2) => '|',
                        (1, 3) => '-',
                        (1, 2) => 'F',
                        (2, 3) => '7',
                        (0, 1) => 'L',
                        (0, 3) => 'J',
                        _ => unreachable!(),
                    };
                    changed = true;
                    break;
                }
            }
        }

        if !changed {
            break;
        }

        // This does the extra calculation besides mutating the grid by deducing it but this
        // part is getting on my nerves and I couldn't care less lol.
        part1(&mut grid);
    }

    return calculate(&grid);
}

fn calculate(grid: &Vec<Vec<char>>) -> i64 {
    // We can do a foreach but we need the size anyway to check the out of bounds so this is cleaner.
    let height = grid.len();
    let width = grid[0].len();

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
