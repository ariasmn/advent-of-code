use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/06/input.txt");

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");
    let mut lights: HashMap<i64, Vec<i64>> = HashMap::new(); // This is a map of each light and its connected lights.

    for line in input.lines() {
        let (id_string, rest) = line.split_once('-').expect("non valid line format");
        let id: i64 = id_string.parse().expect("non valid integer");
        for conn in rest.split(',') {
            let light_conn: i64 = conn.parse().expect("non valid integer");
            // Looking at the input, the connections are not indicated in both ways so we need to add it.
            lights.entry(id).or_default().push(light_conn);
            lights.entry(light_conn).or_default().push(id);
        }
    }

    println!("Part 1: {}", part1(&lights));
}

// The lights are a square grid (side = sqrt of the light count), but tangled into
// wires so we don't know where anything is. Corners are easy though: only they have
// 2 wires.
//
// The trick: BFS from a corner counts wire-hops, and in a grid that's just the
// Manhattan distance (https://www.geeksforgeeks.org/data-science/manhattan-distance/),
// i.e. "steps down + steps right". The example grid with the hop counts from each
// corner looks like this:
//
//   grid:      from 4:   from 3:   from 2:
//   4--9--2    0 1 2     2 3 4     2 1 0
//   1--6--5    1 2 3     1 2 3     3 2 1
//   3--8--7    2 3 4     0 1 2     4 3 2
//
// If we subtract one corner's counts from the origin's, the part both share cancels
// out and only one axis is left:
//
//   from4 - from3:   from4 - from2:
//   -2 -2 -2         -2  0  2
//    0  0  0         -2  0  2
//    2  2  2         -2  0  2
//
// The first only changes top-to-bottom (the row), the second only left-to-right
// (the col), so every light gets its (row, col). The middle light is the one at
// row = col = (N-1)/2.
fn part1(lights: &HashMap<i64, Vec<i64>>) -> i64 {
    // Step 1: grid size from the number of lights.
    let n = (lights.len() as f64).sqrt() as i64;

    // Step 2: corners are the lights with exactly 2 connections.
    let mut corners: Vec<i64> = Vec::new();
    for (&id, conns) in lights {
        if conns.len() == 2 {
            corners.push(id);
        }
    }

    // Step 3: BFS from the origin corner.
    let origin_corner = corners[0];
    let dist_from_origin = bfs(lights, origin_corner);

    // Step 4: the adjacent corners are the ones at distance N-1 from the origin
    // (the opposite corner is at 2*(N-1)).
    let mut adjacent_corners: Vec<i64> = Vec::new();
    for &corner in &corners {
        if corner != origin_corner && dist_from_origin[&corner] == n - 1 {
            adjacent_corners.push(corner);
        }
    }

    let row_axis_corner = adjacent_corners[0]; // at (N-1, 0), isolates the row
    let col_axis_corner = adjacent_corners[1]; // at (0, N-1), isolates the col
    let dist_from_row_axis = bfs(lights, row_axis_corner);
    let dist_from_col_axis = bfs(lights, col_axis_corner);

    // Step 5: reconstruct (row, col) of every light and find the middle one.
    let mid = (n - 1) / 2;
    for (&id, _) in lights {
        let row = (dist_from_origin[&id] - dist_from_row_axis[&id] + n - 1) / 2;
        let col = (dist_from_origin[&id] - dist_from_col_axis[&id] + n - 1) / 2;
        if row == mid && col == mid {
            return id;
        }
    }

    panic!("no light found in the middle of the grid");
}

fn bfs(lights: &HashMap<i64, Vec<i64>>, start: i64) -> HashMap<i64, i64> {
    let mut visited: HashSet<i64> = HashSet::new();
    visited.insert(start);

    let mut distances: HashMap<i64, i64> = HashMap::new();
    distances.insert(start, 0);

    let mut queue: VecDeque<(i64, i64)> = VecDeque::new(); // The BFS queue
    queue.push_back((start, 0));

    while let Some((current, distance)) = queue.pop_front() {
        for &neighbor in &lights[&current] {
            if visited.insert(neighbor) {
                distances.insert(neighbor, distance + 1);
                queue.push_back((neighbor, distance + 1)); // We append new lights to the queue
            }
        }
    }

    return distances;
}
