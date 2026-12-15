use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fs,
};

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/12/input.txt");
const ROW_OFFSETS: [isize; 4] = [-1, 0, 1, 0]; // up, right, down, left
const COL_OFFSETS: [isize; 4] = [0, 1, 0, -1];

struct Room {
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<char>>,
}

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");

    let mut rooms: HashMap<char, Room> = HashMap::new();

    // Rooms are separated by two blank lines ("\n\n\n").
    // Inside each room, the header, recursive diagram and mundane diagram are
    // separated by one blank line ("\n\n").
    for room_block in input.trim().split("\n\n\n") {
        let (header, rest) = room_block.split_once("\n\n").expect("invalid room block");
        let (recursive_text, mundane_text) = rest.split_once("\n\n").expect("invalid room block");

        // Header looks like: Room "T":
        let (_, rest) = header.trim().split_once('"').expect("invalid room header");
        let (name_string, _) = rest.split_once('"').expect("invalid room header");
        let name = name_string.chars().next().expect("empty room name");

        let mut recursive: Vec<Vec<char>> = Vec::new();
        for line in recursive_text.lines() {
            recursive.push(line.chars().collect());
        }

        let mut mundane: Vec<Vec<char>> = Vec::new();
        for line in mundane_text.lines() {
            mundane.push(line.chars().collect());
        }

        rooms.insert(
            name,
            Room {
                recursive: recursive,
                mundane: mundane,
            },
        );
    }

    // dists[room][(a, b)] = fewest steps between doorway a and doorway b.
    // A missing key means the two doorways are not connected.
    // Doorway order is: 0 up, 1 right, 2 down, 3 left.
    // We only store pairs with a < b instead of storing both directions.
    let mut dists: HashMap<char, HashMap<(usize, usize), u64>> = HashMap::new();

    // Level 0: mundane floor plans.
    // Each doorway is in the middle of one outer wall, so BFS through '.'
    // tiles from one doorway to the other gives the number of steps.
    for (&name, room) in &rooms {
        let height = room.mundane.len();
        let width = room.mundane[0].len();

        // Positions of the up, right, down and left doorways.
        let starts = [
            (width / 2, 0),
            (width - 1, height / 2),
            (width / 2, height - 1),
            (0, height / 2),
        ];

        let mut room_dists: HashMap<(usize, usize), u64> = HashMap::new();

        // Try every pair of doorways. Starting b at a + 1 means each pair is
        // checked only once: (0,1), (0,2), (0,3), (1,2), (1,3), (2,3).
        // The opposite (b, a) would be the same path backwards.
        for a in 0..4 {
            for b in (a + 1)..4 {
                let mut seen: HashSet<(usize, usize)> = HashSet::new();
                let mut queue: VecDeque<((usize, usize), u64)> = VecDeque::new();
                seen.insert(starts[a]);
                queue.push_back((starts[a], 0));
                let mut found: Option<u64> = None;

                while let Some(((x, y), steps)) = queue.pop_front() {
                    if (x, y) == starts[b] {
                        found = Some(steps);
                        break;
                    }

                    // Try all four neighbours, same as the other grid days.
                    for dir in 0..4 {
                        let next_x = x as isize + COL_OFFSETS[dir];
                        let next_y = y as isize + ROW_OFFSETS[dir];
                        if next_x < 0
                            || next_y < 0
                            || next_x >= width as isize
                            || next_y >= height as isize
                        {
                            continue;
                        }

                        let next_x = next_x as usize;
                        let next_y = next_y as usize;

                        // Walls cannot be walked on.
                        if room.mundane[next_y][next_x] != '.' {
                            continue;
                        }

                        if seen.insert((next_x, next_y)) {
                            // Moving to a neighbour tile is one more step.
                            queue.push_back(((next_x, next_y), steps + 1));
                        }
                    }
                }

                if let Some(steps) = found {
                    room_dists.insert((a, b), steps);
                }
            }
        }

        dists.insert(name, room_dists);
    }

    // Build the room levels one by one. The first pass replaces every name in
    // T's recursive diagram with mundane rooms (0 expansions), and every next
    // pass adds one expansion. Starting diagram + 8 expansions = 9 passes.
    for _level in 0..9 {
        let mut next_dists: HashMap<char, HashMap<(usize, usize), u64>> = HashMap::new();

        for (&name, room) in &rooms {
            let recursive = &room.recursive;
            let height = recursive.len();
            let width = recursive[0].len();

            // Each cell has 4 nodes, one per doorway. To flatten the grid:
            //   cell_index = y * width + x
            //   node_index = cell_index * 4 + doorway
            // Multiplying by 4 leaves 4 consecutive slots for the cell's
            // doorways (0 up, 1 right, 2 down, 3 left).
            let node_count = width * height * 4;
            let mut graph: Vec<Vec<(u64, usize)>> = vec![Vec::new(); node_count];

            for y in 0..height {
                for x in 0..width {
                    let cell_room = recursive[y][x];

                    // Move inside this sub-room from one doorway to another.
                    // The cost comes from the distances of the previous level.
                    // Again b starts at a + 1 so each doorway pair is added once.
                    for a in 0..4 {
                        for b in (a + 1)..4 {
                            if let Some(&cost) = dists[&cell_room].get(&(a, b)) {
                                // Same flattening formula for both doorways of
                                // this cell: cell_index * 4 + doorway.
                                let node_a = ((y * width + x) * 4) + a;
                                let node_b = ((y * width + x) * 4) + b;
                                graph[node_a].push((cost, node_b));
                                graph[node_b].push((cost, node_a));
                            }
                        }
                    }

                    // Step through the door into the room to the east.
                    // x + 1 < width checks that a room to the right exists.
                    if x + 1 < width {
                        // East doorway (1) of this cell -> west doorway (3) of
                        // the cell at x + 1. The cell to the right has index
                        // y * width + (x + 1), which is why it has x + 1 in it.
                        let east = ((y * width + x) * 4) + 1;
                        let west = ((y * width + x + 1) * 4) + 3;
                        graph[east].push((1, west));
                        graph[west].push((1, east));
                    }

                    // Step through the door into the room to the south.
                    // y + 1 < height checks that a room below exists.
                    if y + 1 < height {
                        // South doorway (2) of this cell -> north doorway (0) of
                        // the cell below. The cell below has index
                        // (y + 1) * width + x, which is why the y has + 1.
                        let south = ((y * width + x) * 4) + 2;
                        let north = (((y + 1) * width + x) * 4) + 0;
                        graph[south].push((1, north));
                        graph[north].push((1, south));
                    }
                }
            }

            // The outer doorways of this whole room are the middle doorways
            // of each outer wall. Each line converts a cell + doorway pair into
            // the same flattened node index used above:
            //   cell_index * 4 + doorway.
            let starts = [
                // Top middle cell (width/2, 0), then its up doorway (0).
                ((width / 2) * 4) + 0,
                // Right middle cell (width-1, height/2), then right doorway (1).
                ((height / 2 * width + width - 1) * 4) + 1,
                // Bottom middle cell (width/2, height-1), then down doorway (2).
                (((height - 1) * width + width / 2) * 4) + 2,
                // Left middle cell (0, height/2), then left doorway (3).
                ((height / 2 * width) * 4) + 3,
            ];

            let mut room_dists: HashMap<(usize, usize), u64> = HashMap::new();

            // Run Dijkstra between each pair of outer doorways.
            // Dijkstra is needed instead of BFS because this graph becomes weighted:
            // moving inside a sub-room costs the distance we found in the
            // previous level (it can be 40, 1240, etc.), while stepping through
            // a doorway between rooms costs 1. BFS would treat both as one
            // edge/hop and would not find the real fewest number of tile steps.
            // Dijkstra always picks the total with the smallest sum of weights.
            //
            // Starting b at a + 1 again avoids checking each pair twice.
            for a in 0..4 {
                for b in (a + 1)..4 {
                    let start = starts[a];
                    let end = starts[b];
                    let mut best: Vec<Option<u64>> = vec![None; node_count];
                    let mut queue: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
                    best[start] = Some(0);
                    queue.push(Reverse((0, start)));

                    while let Some(Reverse((cost, node))) = queue.pop() {
                        // Skip stale entries, same as in day 10.
                        if cost > best[node].unwrap() {
                            continue;
                        }
                        if node == end {
                            break;
                        }

                        for &(weight, neighbor) in &graph[node] {
                            // Walking this edge adds its weight to the total.
                            let next_cost = cost + weight;
                            let mut is_better = true;
                            if let Some(old) = best[neighbor] {
                                if next_cost >= old {
                                    is_better = false;
                                }
                            }
                            if is_better {
                                best[neighbor] = Some(next_cost);
                                queue.push(Reverse((next_cost, neighbor)));
                            }
                        }
                    }

                    if let Some(cost) = best[end] {
                        room_dists.insert((a, b), cost);
                    }
                }
            }

            next_dists.insert(name, room_dists);
        }

        dists = next_dists;
    }

    // Day 12 has only one part. Cross room T from its left doorway (3) to its
    // right doorway (1). Since we only store pairs with a < b, it is (1, 3).
    let t_dists = dists.get(&'T').unwrap();
    let answer = t_dists.get(&(1, 3)).unwrap();

    println!("Part 1: {}", answer);
}
