# Genius Square

A dependency-free Rust solver for the 6 x 6 board and nine colored pieces in
the supplied photo. Seven single-cell blockers leave 29 cells for the pieces.
All rotations and flips are allowed.

```sh
cargo run --release
cargo run --release -- --seed 42 --attempts 100000
cargo run --release -- solve A1 B2 C3 D4 E5 F6 A6
cargo test
```

The default command first samples seven distinct blocker positions uniformly
without replacement and displays up to two solutions. It then samples layouts
until it finds one with exactly one solution or reaches the attempt limit.
The seed is printed so a search can be reproduced. A failed bounded search
reports failure, not proof that unique layouts are impossible.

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
