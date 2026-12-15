use std::{
    collections::{HashSet, VecDeque},
    fs,
};

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/10/input.txt");
const ROW_OFFSETS: [isize; 4] = [-1, 0, 1, 0]; // up, right, down, left
const COL_OFFSETS: [isize; 4] = [0, 1, 0, -1];

#[derive(Default, Debug)]
struct Region {
    grid: Vec<Vec<char>>,
    crystals: Vec<(usize, usize)>, // Coordinates of where stuff is basically.
    shelters: Vec<(usize, usize)>,
    robots: Vec<(usize, usize)>,
}

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");

    let mut regions: Vec<Region> = Vec::new();
    let mut parsing_region = Region::default();
    for split_region in input.split("\n\n") {
        if split_region.trim().is_empty() {
            continue;
        }
        for line in split_region.lines() {
            let y = parsing_region.grid.len();
            for (x, ch) in line.chars().enumerate() {
                match ch {
                    '#' => parsing_region.crystals.push((x, y)),
                    '@' => parsing_region.robots.push((x, y)),
                    'S' => parsing_region.shelters.push((x, y)),
                    _ => {}
                }
            }
            parsing_region.grid.push(line.chars().collect());
        }
        regions.push(parsing_region);
        parsing_region = Region::default();
    }

    println!("Part 1: {}", part1(&regions));
}

// Again, BFS and super easy part1 so I'm already trembling about what part2 holds for me lol.
fn part1(regions: &Vec<Region>) -> usize {
    let mut result: usize = 1; // Each region's step count gets multiplied into this.

    for region in regions {
        let height = region.grid.len();
        let width = region.grid[0].len();
        let mut region_steps: usize = 0;

        // Each robot has its own isolated area with one shelter, so we can BFS each
        // robot independently and add up the shortest path lengths.
        for &(start_x, start_y) in &region.robots {
            let mut visited: HashSet<(usize, usize)> = HashSet::new();
            visited.insert((start_x, start_y));

            // Coordinates and then the steps to get to that coordinate basically.
            let mut queue: VecDeque<((usize, usize), usize)> = VecDeque::new();
            queue.push_back(((start_x, start_y), 0));

            while let Some(((x, y), steps)) = queue.pop_front() {
                // First shelter reached by BFS is the closest one.
                if region.grid[y][x] == 'S' {
                    region_steps += steps;
                    break;
                }

                // Try all four neighbours. Same as day 9 basically.
                for dir in 0..4 {
                    let neighbour_y = y as isize + ROW_OFFSETS[dir];
                    let neighbour_x = x as isize + COL_OFFSETS[dir];

                    // Out of bounds means there is no neighbour in this direction.
                    if neighbour_y < 0
                        || neighbour_y >= height as isize
                        || neighbour_x < 0
                        || neighbour_x >= width as isize
                    {
                        continue;
                    }

                    let neighbour_y = neighbour_y as usize;
                    let neighbour_x = neighbour_x as usize;

                    // Crystals cannot be walked on.
                    if region.grid[neighbour_y][neighbour_x] == '#' {
                        continue;
                    }

                    // Only enqueue each tile once, at the shortest distance.
                    if visited.insert((neighbour_x, neighbour_y)) {
                        queue.push_back(((neighbour_x, neighbour_y), steps + 1));
                    }
                }
            }
        }

        // Multiply each region's minimum instructions together.
        result *= region_steps;
    }

    return result;
}
