# Advent of Code 2026 in Rust

## Setup & Running

1. Add your input data:
   - Place an `input.txt` file in the folder of the day you want to solve (`src/bin/NN/input.txt`).

2. Run the solutions for a day:
   ```bash
   cargo run --bin 01
   ```

   Day 07 is the exception: it needs the optional `z3` feature (see below):

## Special Requirements

Day 7 part 2 uses the Z3 theorem prover/solver via the Rust `z3` crate, which links
against the system Z3 library (it does not build Z3 itself).

The `z3` dependency is optional (`optional = true` in `Cargo.toml`) and bin `07` declares
`required-features = ["z3"]`. That way Cargo does not compile `z3-sys` at all for the
other days — you only pay the build cost when actually running day 07. Running
`cargo run --bin 07` without the feature just errors and tells you the `z3` feature is
required.

1. Install Z3 (Fedora example):
   ```bash
   sudo dnf install z3 z3-devel
   ```

2. Build and run day 07 with the feature enabled (`z3-sys` runs bindgen on the system
   header; on Fedora it lives in `/usr/include/z3/`, so point it there explicitly):
   ```bash
   Z3_SYS_Z3_HEADER=/usr/include/z3/z3.h cargo run --bin 07 --features z3
   ```
