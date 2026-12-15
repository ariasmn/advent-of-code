use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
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
    println!("Part 2: {}", part2(&regions));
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

// So yeah part2 using BFS only is impossible as expected.
// I could prefill the heuristics table during part1 but that would mean changing so I'd rather do this,
// which is using manhattan distance for the heuristics table even if this ends up being slower.
//
// DISCLAIMER: Used AI to build this part. I didn't want to reimplement A* again. Prompt was:
//
// Create a new function called `part2` that mimics what `part1` does, but knowing that the movement of the robots
// is broadcasted, meaning that all robots should move at the same time in the same direction.
// Idea remains the same: find the shortest possible path and do the same calculation.
// Do not touch `part1` at all even if code is repeated. You should use A* since BFS is slow for this.
// The heuristics table should be built in `part2` using the Manhattan distance formula.
//
// Had to iterate about stuff like a blocked robot does not invalidate the move and the implementation style.
// Also this is slow because Manhattan as the heuristic is not the best because it ignores walls, but it's what I understand.
fn part2(regions: &Vec<Region>) -> usize {
    let mut result: usize = 1;

    for region in regions {
        let height = region.grid.len();
        let width = region.grid[0].len();

        // Precompute where each tile goes for each direction. A blocked move
        // (crystal or edge) leaves the robot on the same tile.
        let mut moves: Vec<[usize; 4]> = vec![[0; 4]; width * height];
        for y in 0..height {
            for x in 0..width {
                let cell = y * width + x;
                for dir in 0..4 {
                    let next_x = x as isize + COL_OFFSETS[dir];
                    let next_y = y as isize + ROW_OFFSETS[dir];
                    if next_x >= 0
                        && next_y >= 0
                        && next_x < width as isize
                        && next_y < height as isize
                        && region.grid[next_y as usize][next_x as usize] != '#'
                    {
                        moves[cell][dir] = next_y as usize * width + next_x as usize;
                    } else {
                        moves[cell][dir] = cell;
                    }
                }
            }
        }

        // Build the taxicab (Manhattan) heuristic table for this region.
        let mut shelter_distance: Vec<usize> = vec![0; width * height];
        for &(robot_x, robot_y) in &region.robots {
            let start = robot_y * width + robot_x;
            let mut seen: Vec<bool> = vec![false; width * height];
            let mut stack: Vec<usize> = vec![start];
            seen[start] = true;
            let mut component: Vec<usize> = Vec::new();
            let mut shelter = start;

            while let Some(cell) = stack.pop() {
                component.push(cell);
                if region.grid[cell / width][cell % width] == 'S' {
                    shelter = cell;
                }
                for dir in 0..4 {
                    let next = moves[cell][dir];
                    if next != cell && !seen[next] {
                        seen[next] = true;
                        stack.push(next);
                    }
                }
            }

            let shelter_x = shelter % width;
            let shelter_y = shelter / width;
            for cell in component {
                let x = cell % width;
                let y = cell / width;
                shelter_distance[cell] = x.abs_diff(shelter_x) + y.abs_diff(shelter_y);
            }
        }
        // A* is just BFS with a priority queue: instead of always taking the
        // oldest state, it takes the state with the smallest (steps + heuristic).
        // The heuristic estimates how many more steps are needed at least.
        // Initial state: one flattened tile index per robot.
        let mut start_state: Vec<usize> = Vec::new();
        for &(x, y) in &region.robots {
            start_state.push(y * width + x);
        }

        // Best number of steps found so far for each joint robot state.
        let mut best: HashMap<Vec<usize>, usize> = HashMap::new();
        best.insert(start_state.clone(), 0);

        // A* priority: (steps + heuristic, Reverse(steps), state).
        // Reverse(steps) prefers deeper states on equal f, expanding fewer nodes.
        let mut queue: BinaryHeap<Reverse<(usize, Reverse<usize>, Vec<usize>)>> = BinaryHeap::new();

        // Heuristic of the initial state: the furthest robot's taxicab distance.
        let mut initial_h: usize = 0;
        for &cell in &start_state {
            let distance = shelter_distance[cell];
            if distance > initial_h {
                initial_h = distance;
            }
        }
        queue.push(Reverse((initial_h, Reverse(0), start_state)));

        while let Some(Reverse((_, Reverse(steps), state))) = queue.pop() {
            // Skip states we already reached with fewer steps.
            if let Some(&best_steps) = best.get(&state) {
                if steps > best_steps {
                    continue;
                }
            }

            // Every robot is on a shelter.
            let mut all_sheltered = true;
            for &cell in &state {
                if region.grid[cell / width][cell % width] != 'S' {
                    all_sheltered = false;
                    break;
                }
            }
            if all_sheltered {
                result *= steps;
                break;
            }

            for dir in 0..4 {
                // Apply this broadcast direction to every robot.
                let mut next_state: Vec<usize> = Vec::with_capacity(state.len());
                for &cell in &state {
                    next_state.push(moves[cell][dir]);
                }
                let next_steps = steps + 1;

                // Only explore this state if we reached it in fewer steps.
                let mut is_better = true;
                if let Some(&best_steps) = best.get(&next_state) {
                    is_better = next_steps < best_steps;
                }
                if !is_better {
                    continue;
                }

                // Heuristic: the slowest robot's taxicab distance to its shelter.
                let mut heuristic: usize = 0;
                for &cell in &next_state {
                    let distance = shelter_distance[cell];
                    if distance > heuristic {
                        heuristic = distance;
                    }
                }

                best.insert(next_state.clone(), next_steps);
                queue.push(Reverse((
                    next_steps + heuristic,
                    Reverse(next_steps),
                    next_state,
                )));
            }
        }
    }

    return result;
}
