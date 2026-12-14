use std::{
    collections::{HashMap, VecDeque},
    fs,
};

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/07/input.txt");

#[derive(Debug)]
enum Detail {
    At(i64, i64),                              // "A is at 10606,13707"
    Between(String, String),                   // "SHOVEL is between F and C"
    Offset { from: String, dx: i64, dy: i64 }, // "B is +17,-161 from A"
}

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");
    let mut details: HashMap<String, Detail> = HashMap::new();

    for line in input.lines() {
        let (name, rest) = line.split_once(" is ").expect("invalid line format");
        let (kind, args) = rest.split_once(' ').expect("invalid detail format");

        let detail = match kind {
            "at" => {
                let (x, y) = args.split_once(',').expect("invalid coordinates");
                Detail::At(x.parse().expect("invalid x"), y.parse().expect("invalid y"))
            }
            "between" => {
                let (a, b) = args.split_once(" and ").expect("invalid between");
                Detail::Between(a.to_string(), b.to_string())
            }
            offset => {
                // Here args is "from A"; i64's parse accepts a leading '+', so no sign handling needed.
                let from = args.strip_prefix("from ").expect("invalid offset");
                let (dx, dy) = offset.split_once(',').expect("invalid delta");
                Detail::Offset {
                    from: from.to_string(),
                    dx: dx.parse().expect("invalid dx"),
                    dy: dy.parse().expect("invalid dy"),
                }
            }
        };

        details.insert(name.to_string(), detail);
    }

    println!("Part 1: {:?}", part1(&details));
}

// BFs again lol. The idea is simple:
// Seed the queue with the absolute "at" entries, then propagate to
// dependents as their dependencies become known. Entries whose dependencies never
// resolve (like "G is +0,-0 from H", where H is never defined) are simply never
// enqueued.
fn part1(details: &HashMap<String, Detail>) -> (i64, i64) {
    // Reverse edges (name -> entries waiting on it) plus each entry's unresolved dependency count.
    let mut dependents: HashMap<String, Vec<String>> = HashMap::new();
    let mut pending: HashMap<String, usize> = HashMap::new();
    for (name, detail) in details {
        match detail {
            Detail::At(..) => {
                pending.insert(name.clone(), 0);
            }
            Detail::Between(a, b) => {
                pending.insert(name.clone(), 2);
                dependents.entry(a.clone()).or_default().push(name.clone());
                dependents.entry(b.clone()).or_default().push(name.clone());
            }
            Detail::Offset { from, .. } => {
                pending.insert(name.clone(), 1);
                dependents
                    .entry(from.clone())
                    .or_default()
                    .push(name.clone());
            }
        }
    }

    let mut positions: HashMap<String, (i64, i64)> = HashMap::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    // Start from the absolute positions and queue from each.
    for (name, detail) in details {
        if let Detail::At(x, y) = detail {
            positions.insert(name.clone(), (*x, *y));
            queue.push_back(name.clone());
        }
    }

    while let Some(name) = queue.pop_front() {
        if let Some(waiting) = dependents.get(&name) {
            for dep in waiting {
                // p just have how many dep's dependencies are unresolved.
                let p = pending.get_mut(dep).expect("dependent not tracked");
                *p -= 1; // name just got resolved and dep was waiting on it: one dependency fewer
                if *p == 0 {
                    // All of dep's dependencies are resolved, so its position can be computed now.
                    let pos = match &details[dep] {
                        Detail::At(..) => unreachable!("absolute entries are seeded, not resolved"),
                        Detail::Between(a, b) => {
                            let (ax, ay) = positions[a];
                            let (bx, by) = positions[b];
                            // "between" = midpoint; integer division truncates if a sum is odd
                            ((ax + bx) / 2, (ay + by) / 2)
                        }
                        Detail::Offset { from, dx, dy } => {
                            let (fx, fy) = positions[from];
                            (fx + dx, fy + dy)
                        }
                    };
                    positions.insert(dep.clone(), pos);
                    queue.push_back(dep.clone()); // We append resolved entries to the queue
                }
            }
        }
    }

    return positions["SHOVEL"];
}
