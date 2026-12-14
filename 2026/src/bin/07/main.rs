use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};
use z3::{
    Config, Context, Solver,
    ast::{Ast, Real},
};

const INPUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/bin/07/input.txt");

#[derive(Debug, Clone)]
enum Detail {
    At(i64, i64),                              // "A is at 10606,13707"
    Between(String, String),                   // "SHOVEL is between F and C"
    Offset { from: String, dx: i64, dy: i64 }, // "B is +17,-161 from A"
}

fn main() {
    let input = fs::read_to_string(INPUT).expect("error reading input");
    let mut details: HashMap<String, Detail> = HashMap::new();
    // For part 2 we need every line, including duplicate definitions
    // so we can resolve the system of equations.
    let mut entries: Vec<(String, Detail)> = Vec::new();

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

        details.insert(name.to_string(), detail.clone());
        entries.push((name.to_string(), detail));
    }

    println!("Part 1: {:?}", part1(&details));
    println!("Part 2: {:?}", part2(&entries));
}

// BFS again lol. The idea is simple:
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

// I naively tried to change the return on part 1 to be greeted with a panic and then
// took a look at the input just to see something I didn't want to see lol.
// Still is just easy to understand from the input that we need to resolve a system of equations.
//
// I can't be bothered to implement gaussian elimination myself so as I did in 2023, let's use Z3.
// To understand how each equations needs to be built we have this:
//
//   "A is at 10606,13707"   ->  A.x = 10606, A.y = 13707
//   "B is +17,-161 from A"  ->  B.x = A.x + 17, B.y = A.y - 161
//   "S is between F and C"   ->  S.x = (F.x + C.x)/2, S.y = (F.y + C.y)/2  (midpoint)
//
// Equations have no direction, so it doesn't matter that
// some names are only ever referenced or defined twice.
// We need to have a Vec here because the "duplicate" lines are actually needed for the system of equations.
// DISCLAIMER: I'm not interested in learning Z3 so I heavily relied on AI for this.
fn part2(entries: &[(String, Detail)]) -> (i64, i64) {
    let ctx = Context::new(&Config::new());
    let solver = Solver::new(&ctx);

    // One variable pair per name mentioned anywhere, defined or just referenced.
    let mut names: HashSet<&str> = HashSet::new();
    for (name, detail) in entries {
        names.insert(name);
        match detail {
            Detail::Between(a, b) => {
                names.insert(a);
                names.insert(b);
            }
            Detail::Offset { from, .. } => {
                names.insert(from);
            }
            Detail::At(..) => {}
        }
    }
    let mut vars: HashMap<String, (Real, Real)> = HashMap::new();
    for name in names {
        vars.insert(
            name.to_string(),
            (
                Real::new_const(&ctx, format!("{name}__x")),
                Real::new_const(&ctx, format!("{name}__y")),
            ),
        );
    }

    // "between" is a midpoint: assert 2*vx = va + vb, i.e. clear the /2. `two` is just the constant 2 as a Real.
    let two = Real::from_real(&ctx, 2, 1);
    for (name, detail) in entries {
        let (vx, vy) = &vars[name];
        match detail {
            Detail::At(x, y) => {
                solver.assert(&vx._eq(&Real::from_real(&ctx, *x as i32, 1)));
                solver.assert(&vy._eq(&Real::from_real(&ctx, *y as i32, 1)));
            }
            Detail::Between(a, b) => {
                let (vax, vay) = &vars[a];
                let (vbx, vby) = &vars[b];
                solver.assert(&(&two * vx)._eq(&(vax + vbx)));
                solver.assert(&(&two * vy)._eq(&(vay + vby)));
            }
            Detail::Offset { from, dx, dy } => {
                let (vfx, vfy) = &vars[from];
                solver.assert(&vx._eq(&(vfx + &Real::from_real(&ctx, *dx as i32, 1))));
                solver.assert(&vy._eq(&(vfy + &Real::from_real(&ctx, *dy as i32, 1))));
            }
        }
    }

    solver.check();
    let model = solver.get_model().unwrap();
    let (vx, vy) = &vars["X"];
    let (xn, xd) = model.eval(vx, true).unwrap().as_real().unwrap();
    let (yn, yd) = model.eval(vy, true).unwrap().as_real().unwrap();

    return (xn / xd, yn / yd);
}
