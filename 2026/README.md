# Advent of Code 2026 in Rust

## Setup & Running

1. Add your input data:
   - Place an `input.txt` file in the folder of the day you want to solve (`src/bin/NN/input.txt`).

2. Run the solutions for a day:
   ```bash
   cargo run --bin 07
   ```

## Special Requirements

Day 7 part 2 uses the Z3 theorem prover/solver via the Rust `z3` crate, which links
against the system Z3 library (it does not build Z3 itself):

1. Install Z3 (Fedora example):
   ```bash
   sudo dnf install z3 z3-devel
   ```

2. Build and run with Z3 (`z3-sys` runs bindgen on the system header, so point it at it):
   ```bash
   Z3_SYS_Z3_HEADER=/usr/include/z3/z3.h cargo run --bin 07
   ```
