# Genius Square

A dependency-free Rust solver for the Genius Square puzzle. It solves supplied
boards and searches for blocker layouts with exactly one solution, either
individually or as a collection of puzzles to play.

The board is 6 x 6, with nine colored pieces. Seven single-cell blockers leave
29 cells for the pieces. All rotations and flips are allowed.

## Getting started

Install Rust and Cargo with support for the Rust 2024 edition, then run commands
from the repository root. No third-party crates are required.

```sh
cargo run --release
cargo run --release -- --seed 42 --attempts 100000
cargo run --release -- collect --seed 42 --attempts 100000
cargo run --release -- solve A3 B2 B4 C3 C5 C6 F4
cargo run --release -- --help
cargo test
```

## Modes

### Default: find a uniquely solvable puzzle

```sh
cargo run --release -- --seed 42 --attempts 100000
```

With no subcommand, the program samples seven distinct blocker positions
uniformly without replacement and displays up to two solutions for that first
board. It continues sampling layouts until it finds one with exactly one
solution or reaches the attempt limit, counting the first board toward the budget.
On success, it prints the unique layout and its solution.

The seed is printed so a search can be reproduced. A failed bounded search exits
with an error, not proof that unique layouts are impossible.

### `solve`: check a specific board

```sh
cargo run --release -- solve A3 B2 B4 C3 C5 C6 F4
```

Supply exactly seven distinct blocker coordinates. The program reports whether
the board has zero, exactly one, or multiple solutions, and displays the initial
board and up to two solutions. Rows A-F run top to bottom; columns 1-6 run left
to right. The random-search options `--seed` and `--attempts` do not apply here.

### `collect`: generate a collection of puzzles

```sh
cargo run --release -- collect --seed 42 --attempts 100000
```

The `collect` mode uses the **entire attempt budget** and prints every uniquely
solvable initial configuration it finds, along with summary counts.
Only blocker boards and their coordinates are printed, never the answers.
Each layout is canonicalized over all eight rotations/reflections of the square.
Symmetry-equivalent random samples (including exact repeats) count toward the
attempt budget but are solved only once, and only one representative is retained.
Uniqueness is still verified internally on the canonical board.
The output order is reproducible for a given seed and budget.
Zero discoveries is a successful bounded search, not proof none exist.
Save the printed collection to a file with shell redirection:

```sh
cargo run --release -- collect --seed 42 --attempts 100000 > unique-layouts.txt
```

### Options

| Option | Applies to | Meaning |
| --- | --- | --- |
| `--seed N` | Default, `collect` | Reproducible random seed; defaults to system time. |
| `--attempts N` | Default, `collect` | Positive random-sample budget; defaults to `100000`. |
| `--kitty` | All modes | Render boards as images in a compatible terminal. |
| `--help`, `-h` | All modes | Show usage and exit. |

## Display options

### Terminal text (default)

The CLI displays solutions as colored terminal cells matching the physical
pieces, with `##` for blockers and no legend. Use a terminal with
ANSI 256-color support (brown and orange use the extended palette). ANSI
sequences are retained when redirecting output to a file; use `cat` or `less -R`
to view saved collections in color. Unsolved boards still use `#` and `.`.
The library's `Board::render` retains its plain letter output;
`Board::render_colored` produces the terminal-colored version.

### Kitty graphics

Add `--kitty` to any mode to draw boards using the
[Kitty graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/):

```sh
cargo run --release -- collect --kitty --seed 42 --attempts 100000
cargo run --release -- solve --kitty A3 B2 B4 C3 C5 C6 F4
```

Images include coordinate labels, colored pieces on solved boards, and circular
blockers. **Collect still shows only initial configurations, never answers.**
The default text output is unchanged and no legend is drawn.
Use Kitty or another terminal implementing its graphics protocol; the flag
explicitly opts in, without probing terminal support or falling back to text.
Unsupported terminals may ignore the images. Terminal multiplexers may require
graphics passthrough configuration; this implementation sends the protocol
directly, without multiplexer wrapping.

The dependency-free renderer sends 224 x 224 RGB images as base64 in chunks
of at most 4096 bytes, using direct transmission (no temporary files or helper
programs). Each image reserves 32 columns and 16 rows of terminal space; use a
terminal at least that size. Redirected Kitty output contains protocol escape
sequences rather than a standalone image file.

## Puzzle rules and solver

Blockers may occupy **any seven distinct cells**; this is not a simulation of
the game's seven dice. Rows A-F run top to bottom, columns 1-6 left to right.
Uniqueness is for a fixed blocker layout and colored pieces: changing the order
of placement or rotating a symmetric piece does not create another solution.
Distinct colored tilings count separately, including board symmetries when
they produce a different tiling of the same layout.

The solver precomputes distinct orientations and placements as 36-bit masks.
It uses exact-cover backtracking, choosing the uncovered cell or unused piece
with the fewest compatible placements. Enumeration stops at two solutions
when checking uniqueness; finding only one requires exhausting the search.

Symbols: `B` blue single, `N` brown domino, `O` orange straight three,
`P` purple corner three, `I` gray straight four, `C` cyan L,
`G` green square, `Y` yellow T, `R` red zigzag, `#` blocker.

## A uniquely solvable layout

Seed 42 finds this layout on attempt 17575. Its single solution is verified
by exhaustive enumeration, including a separate first-empty-cell search in
the regression tests:

```sh
cargo run --release -- solve A3 B2 B4 C3 C5 C6 F4
```

```text
  1 2 3 4 5 6
A P P # O O O
B P # B # N N
C I Y # C # #
D I Y Y C C C
E I Y R R G G
F I R R # G G
```
