use std::collections::{BTreeSet, HashSet};
use std::fmt;

mod kitty;

pub const SIDE: usize = 6;
pub const CELLS: usize = SIDE * SIDE;
pub const BLOCKERS: usize = 7;
const FULL_BOARD: u64 = (1 << CELLS) - 1;
const ALL_PIECES: u16 = (1 << 9) - 1;

#[derive(Clone, Debug)]
pub struct Piece {
    pub symbol: char,
    pub name: &'static str,
    pub cells: &'static [(i8, i8)],
    pub background: &'static str,
}

impl Piece {
    pub fn swatch(&self) -> String {
        format!("{}  \x1b[0m", self.background)
    }
}

pub const PIECES: [Piece; 9] = [
    Piece {
        symbol: 'B',
        name: "Blue (single)",
        cells: &[(0, 0)],
        background: "\x1b[44m",
    },
    Piece {
        symbol: 'N',
        name: "Brown (domino)",
        cells: &[(0, 0), (1, 0)],
        background: "\x1b[48;5;130m",
    },
    Piece {
        symbol: 'O',
        name: "Orange (straight three)",
        cells: &[(0, 0), (1, 0), (2, 0)],
        background: "\x1b[48;5;208m",
    },
    Piece {
        symbol: 'P',
        name: "Purple (corner three)",
        cells: &[(0, 0), (1, 0), (0, 1)],
        background: "\x1b[45m",
    },
    Piece {
        symbol: 'I',
        name: "Gray (straight four)",
        cells: &[(0, 0), (1, 0), (2, 0), (3, 0)],
        background: "\x1b[100m",
    },
    Piece {
        symbol: 'C',
        name: "Cyan (L)",
        cells: &[(0, 0), (1, 0), (2, 0), (2, 1)],
        background: "\x1b[46m",
    },
    Piece {
        symbol: 'G',
        name: "Green (square)",
        cells: &[(0, 0), (1, 0), (0, 1), (1, 1)],
        background: "\x1b[42m",
    },
    Piece {
        symbol: 'Y',
        name: "Yellow (T)",
        cells: &[(0, 0), (1, 0), (2, 0), (1, 1)],
        background: "\x1b[43m",
    },
    Piece {
        symbol: 'R',
        name: "Red (zigzag)",
        cells: &[(0, 0), (1, 0), (1, 1), (2, 1)],
        background: "\x1b[41m",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Board {
    blocked: u64,
}

impl Board {
    pub fn new(cells: &[usize]) -> Result<Self, String> {
        if cells.len() != BLOCKERS {
            return Err(format!("expected exactly {BLOCKERS} blocker cells"));
        }
        let mut blocked = 0;
        for &cell in cells {
            if cell >= CELLS {
                return Err(format!("cell index {cell} is outside the board"));
            }
            let bit = 1 << cell;
            if blocked & bit != 0 {
                return Err(format!("duplicate blocker: {}", coordinate(cell)));
            }
            blocked |= bit;
        }
        Ok(Self { blocked })
    }

    pub fn coordinates(self) -> Vec<String> {
        (0..CELLS)
            .filter(|&cell| self.blocked & (1 << cell) != 0)
            .map(coordinate)
            .collect()
    }

    /// The smallest blocker mask across all eight square symmetries.
    pub fn canonical(self) -> Self {
        let mut smallest = self.blocked;
        for reflected in [false, true] {
            for turns in 0..4 {
                let mut mask = 0;
                for cell in 0..CELLS {
                    if self.blocked & (1 << cell) == 0 {
                        continue;
                    }
                    let (mut row, mut column) = (cell / SIDE, cell % SIDE);
                    if reflected {
                        column = SIDE - 1 - column;
                    }
                    for _ in 0..turns {
                        (row, column) = (column, SIDE - 1 - row);
                    }
                    mask |= 1 << (row * SIDE + column);
                }
                smallest = smallest.min(mask);
            }
        }
        Self { blocked: smallest }
    }

    pub fn render(self, solution: Option<&Solution>) -> String {
        self.render_grid(solution, false)
    }

    /// ANSI background-colored cells, with a reset after each cell.
    pub fn render_colored(self, solution: &Solution) -> String {
        self.render_grid(Some(solution), true)
    }

    fn render_grid(self, solution: Option<&Solution>, colored: bool) -> String {
        let mut output = String::from(if colored {
            "  1  2  3  4  5  6\n"
        } else {
            "  1 2 3 4 5 6\n"
        });
        for row in 0..SIDE {
            output.push((b'A' + row as u8) as char);
            for column in 0..SIDE {
                let bit = 1 << (row * SIDE + column);
                let piece =
                    solution.and_then(|s| s.placements.iter().position(|mask| mask & bit != 0));
                output.push(' ');
                if colored {
                    if self.blocked & bit != 0 {
                        output.push_str("\x1b[40;97m##\x1b[0m");
                    } else if let Some(piece) = piece {
                        output.push_str(&PIECES[piece].swatch());
                    } else {
                        output.push_str("..");
                    }
                    continue;
                }
                let symbol = if self.blocked & bit != 0 {
                    '#'
                } else {
                    piece.map_or('.', |piece| PIECES[piece].symbol)
                };
                output.push(symbol);
            }
            output.push('\n');
        }
        output
    }
}

pub fn coordinate(cell: usize) -> String {
    format!(
        "{}{}",
        (b'A' + (cell / SIDE) as u8) as char,
        cell % SIDE + 1
    )
}

pub fn parse_coordinate(text: &str) -> Result<usize, String> {
    let bytes = text.as_bytes();
    if bytes.len() == 2 {
        let row = bytes[0].to_ascii_uppercase();
        if (b'A'..=b'F').contains(&row) && (b'1'..=b'6').contains(&bytes[1]) {
            return Ok((row - b'A') as usize * SIDE + (bytes[1] - b'1') as usize);
        }
    }
    Err(format!("invalid coordinate {text:?}; use A1 through F6"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solution {
    pub placements: [u64; 9],
}

#[derive(Debug)]
pub struct SolveResult {
    pub solutions: Vec<Solution>,
    /// False when the limit stopped enumeration; the count is then a lower bound.
    pub exhaustive: bool,
}

#[derive(Debug, Default)]
pub struct CollectionResult {
    pub unique: Vec<(Board, Solution)>,
    pub unsolvable: usize,
    pub multiple: usize,
    pub duplicates: usize,
}

impl fmt::Display for SolveResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.exhaustive {
            write!(f, "{} solution(s)", self.solutions.len())
        } else {
            write!(f, "at least {} solutions", self.solutions.len())
        }
    }
}

#[derive(Clone, Copy)]
struct Placement {
    piece: usize,
    mask: u64,
}

pub struct Solver {
    placements: Vec<Placement>,
    by_cell: [Vec<usize>; CELLS],
    by_piece: [Vec<usize>; 9],
}

fn orientations(cells: &[(i8, i8)]) -> BTreeSet<Vec<(i8, i8)>> {
    let mut result = BTreeSet::new();
    for reflected in [false, true] {
        for turns in 0..4 {
            let mut shape: Vec<_> = cells
                .iter()
                .map(|&(mut x, mut y)| {
                    if reflected {
                        x = -x;
                    }
                    for _ in 0..turns {
                        (x, y) = (-y, x);
                    }
                    (x, y)
                })
                .collect();
            let min_x = shape.iter().map(|&(x, _)| x).min().unwrap();
            let min_y = shape.iter().map(|&(_, y)| y).min().unwrap();
            for (x, y) in &mut shape {
                *x -= min_x;
                *y -= min_y;
            }
            shape.sort_unstable();
            result.insert(shape);
        }
    }
    result
}

impl Default for Solver {
    fn default() -> Self {
        Self::new()
    }
}

impl Solver {
    pub fn new() -> Self {
        let mut solver = Self {
            placements: Vec::new(),
            by_cell: std::array::from_fn(|_| Vec::new()),
            by_piece: std::array::from_fn(|_| Vec::new()),
        };
        for (piece, definition) in PIECES.iter().enumerate() {
            for shape in orientations(definition.cells) {
                let width = shape.iter().map(|&(x, _)| x as usize).max().unwrap() + 1;
                let height = shape.iter().map(|&(_, y)| y as usize).max().unwrap() + 1;
                for row in 0..=SIDE - height {
                    for column in 0..=SIDE - width {
                        let mask = shape.iter().fold(0, |mask, &(x, y)| {
                            mask | (1 << ((row + y as usize) * SIDE + column + x as usize))
                        });
                        let index = solver.placements.len();
                        solver.placements.push(Placement { piece, mask });
                        solver.by_piece[piece].push(index);
                        for (cell, indices) in solver.by_cell.iter_mut().enumerate() {
                            if mask & (1 << cell) != 0 {
                                indices.push(index);
                            }
                        }
                    }
                }
            }
        }
        solver
    }

    /// Counts distinct colored tilings, not placement order or redundant orientations.
    /// A limit of two is sufficient to prove uniqueness or find a second solution.
    pub fn solve(&self, board: Board, limit: usize) -> Result<SolveResult, String> {
        if limit == 0 {
            return Err("solution limit must be positive".into());
        }
        let mut result = SolveResult {
            solutions: Vec::new(),
            exhaustive: true,
        };
        result.exhaustive = self.visit(board.blocked, 0, &mut [0; 9], limit, &mut result.solutions);
        Ok(result)
    }

    /// Processes every random sample in the budget, solving each symmetry class once.
    pub fn collect_unique(
        &self,
        random: &mut Random,
        attempts: usize,
    ) -> Result<CollectionResult, String> {
        if attempts == 0 {
            return Err("attempt count must be positive".into());
        }
        self.collect_boards((0..attempts).map(|_| random.board()))
    }

    fn collect_boards(
        &self,
        boards: impl IntoIterator<Item = Board>,
    ) -> Result<CollectionResult, String> {
        let mut seen = HashSet::new();
        let mut collection = CollectionResult::default();
        for board in boards {
            let board = board.canonical();
            if !seen.insert(board) {
                collection.duplicates += 1;
                continue;
            }
            let result = self.solve(board, 2)?;
            if result.exhaustive && result.solutions.len() == 1 {
                collection
                    .unique
                    .push((board, result.solutions.into_iter().next().unwrap()));
            } else if result.solutions.is_empty() {
                collection.unsolvable += 1;
            } else {
                collection.multiple += 1;
            }
        }
        Ok(collection)
    }

    fn visit(
        &self,
        occupied: u64,
        used: u16,
        chosen: &mut [u64; 9],
        limit: usize,
        solutions: &mut Vec<Solution>,
    ) -> bool {
        if used == ALL_PIECES {
            debug_assert_eq!(occupied, FULL_BOARD);
            solutions.push(Solution {
                placements: *chosen,
            });
            return solutions.len() < limit;
        }
        let compatible = |index: usize| {
            let p = self.placements[index];
            used & (1 << p.piece) == 0 && occupied & p.mask == 0
        };
        // Exact cover: choose the uncovered cell or unused piece with fewest options.
        let constraints = self
            .by_cell
            .iter()
            .enumerate()
            .filter(|(cell, _)| occupied & (1 << cell) == 0)
            .map(|(_, indices)| indices)
            .chain(
                self.by_piece
                    .iter()
                    .enumerate()
                    .filter(|(piece, _)| used & (1 << piece) == 0)
                    .map(|(_, indices)| indices),
            );
        let mut best: &[usize] = &[];
        let mut best_count = usize::MAX;
        for indices in constraints {
            let count = indices.iter().filter(|&&index| compatible(index)).count();
            if count == 0 {
                return true;
            }
            if count < best_count {
                best = indices;
                best_count = count;
                if count == 1 {
                    break;
                }
            }
        }
        for &index in best {
            if compatible(index) {
                let p = self.placements[index];
                chosen[p.piece] = p.mask;
                if !self.visit(
                    occupied | p.mask,
                    used | (1 << p.piece),
                    chosen,
                    limit,
                    solutions,
                ) {
                    return false;
                }
            }
        }
        true
    }
}

/// Seeded SplitMix64 generator; samples seven distinct cells without replacement.
pub struct Random {
    state: u64,
}

impl Random {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: u64) -> usize {
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let value = self.next();
            if value >= threshold {
                return (value % bound) as usize;
            }
        }
    }

    pub fn board(&mut self) -> Board {
        let mut cells: [usize; CELLS] = std::array::from_fn(|i| i);
        for i in 0..BLOCKERS {
            let other = i + self.below((CELLS - i) as u64);
            cells.swap(i, other);
        }
        Board::new(&cells[..BLOCKERS]).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board_from_coordinates(text: &str) -> Board {
        Board::new(
            &text
                .split_whitespace()
                .map(|s| parse_coordinate(s).unwrap())
                .collect::<Vec<_>>(),
        )
        .unwrap()
    }

    fn symmetry_variants(board: Board) -> [Board; 8] {
        std::array::from_fn(|symmetry| {
            let cells: Vec<_> = (0..CELLS)
                .filter(|&cell| board.blocked & (1 << cell) != 0)
                .map(|cell| {
                    let (r, c) = (cell / SIDE, cell % SIDE);
                    let last = SIDE - 1;
                    let (r, c) = [
                        (r, c),
                        (c, last - r),
                        (last - r, last - c),
                        (last - c, r),
                        (r, last - c),
                        (last - c, last - r),
                        (last - r, c),
                        (c, r),
                    ][symmetry];
                    r * SIDE + c
                })
                .collect();
            Board::new(&cells).unwrap()
        })
    }

    #[test]
    fn canonicalization_identifies_all_eight_symmetries() {
        let board = board_from_coordinates("A3 B2 B4 C3 C5 C6 F4");
        let variants = symmetry_variants(board);
        assert_eq!(variants.into_iter().collect::<HashSet<_>>().len(), 8);
        let canonical = board.canonical();
        for variant in variants {
            assert_eq!(variant.canonical(), canonical);
        }
        assert_eq!(canonical.canonical(), canonical);
        assert_eq!(canonical.blocked.count_ones(), BLOCKERS as u32);
        let different = board_from_coordinates("A2 B3 C4 D5 E2 E4 F2");
        assert_ne!(different.canonical(), canonical);
    }

    #[test]
    fn collection_keeps_one_valid_solution_per_symmetry_class() {
        let solver = Solver::new();
        let unique = board_from_coordinates("A3 B2 B4 C3 C5 C6 F4");
        let second_unique = board_from_coordinates("A1 A3 C4 C6 D5 E1 F2");
        let multiple = board_from_coordinates("A2 B3 C4 D5 E2 E4 F2");
        let unsolvable = Board::new(&[1, 6, 29, 34, 7, 14, 21]).unwrap();
        let boards = symmetry_variants(unique).into_iter().chain([
            multiple,
            second_unique,
            unique,
            unsolvable,
            multiple,
        ]);
        let result = solver.collect_boards(boards).unwrap();
        assert_eq!(result.unique.len(), 2);
        assert_eq!(result.multiple, 1);
        assert_eq!(result.unsolvable, 1);
        assert_eq!(result.duplicates, 9);
        assert_eq!(result.unique[0].0, unique.canonical());
        assert_eq!(result.unique[1].0, second_unique.canonical());
        for (board, solution) in &result.unique {
            assert_valid_solution(&solver, *board, solution);
            assert_eq!(reference_count(&solver, board.blocked, 0), 1);
        }
    }

    #[test]
    fn collection_uses_the_full_budget_and_is_reproducible() {
        let solver = Solver::new();
        let mut random = Random::new(42);
        assert!(solver.collect_unique(&mut random, 0).is_err());
        let a = solver.collect_unique(&mut random, 32).unwrap();
        let b = solver.collect_unique(&mut Random::new(42), 32).unwrap();
        assert_eq!(
            a.unique.len() + a.unsolvable + a.multiple + a.duplicates,
            32
        );
        assert_eq!(a.unique, b.unique);
        assert_eq!(a.unsolvable, b.unsolvable);
        assert_eq!(a.multiple, b.multiple);
        assert_eq!(a.duplicates, b.duplicates);
        let mut expected = Random::new(42);
        for _ in 0..32 {
            expected.board();
        }
        assert_eq!(random.board(), expected.board());
    }

    fn assert_valid_solution(solver: &Solver, board: Board, solution: &Solution) {
        let mut occupied = board.blocked;
        for (piece, &mask) in solution.placements.iter().enumerate() {
            assert_eq!(occupied & mask, 0);
            assert_eq!(mask.count_ones() as usize, PIECES[piece].cells.len());
            assert!(
                solver.by_piece[piece]
                    .iter()
                    .any(|&index| solver.placements[index].mask == mask)
            );
            occupied |= mask;
        }
        assert_eq!(occupied, FULL_BOARD);
    }

    // Independent branching strategy: always cover the first empty cell.
    fn reference_count(solver: &Solver, occupied: u64, used: u16) -> usize {
        if occupied == FULL_BOARD {
            return usize::from(used == ALL_PIECES);
        }
        let cell = (FULL_BOARD & !occupied).trailing_zeros() as usize;
        let mut count = 0;
        for &index in &solver.by_cell[cell] {
            let p = solver.placements[index];
            if used & (1 << p.piece) == 0 && occupied & p.mask == 0 {
                count += reference_count(solver, occupied | p.mask, used | (1 << p.piece));
            }
        }
        count
    }

    #[test]
    fn unique_layout_is_exhaustively_verified() {
        let solver = Solver::new();
        let board = board_from_coordinates("A3 B2 B4 C3 C5 C6 F4");
        let result = solver.solve(board, 2).unwrap();
        assert!(result.exhaustive);
        assert_eq!(result.solutions.len(), 1);
        assert_valid_solution(&solver, board, &result.solutions[0]);
        assert_eq!(reference_count(&solver, board.blocked, 0), 1);
        assert_eq!(
            board.render(Some(&result.solutions[0])),
            "  1 2 3 4 5 6\n\
A P P # O O O\n\
B P # B # N N\n\
C I Y # C # #\n\
D I Y Y C C C\n\
E I Y R R G G\n\
F I R R # G G\n"
        );
        let limited = solver.solve(board, 1).unwrap();
        assert!(!limited.exhaustive);
        assert_eq!(limited.solutions.len(), 1);
    }

    #[test]
    fn multiple_solutions_are_distinct_and_limit_is_a_lower_bound() {
        let solver = Solver::new();
        let board = board_from_coordinates("A2 B3 C4 D5 E2 E4 F2");
        let limited = solver.solve(board, 2).unwrap();
        assert_eq!(limited.solutions.len(), 2);
        assert!(!limited.exhaustive);
        assert_ne!(limited.solutions[0], limited.solutions[1]);
        for solution in &limited.solutions {
            assert_valid_solution(&solver, board, solution);
        }
        let exact_count = reference_count(&solver, board.blocked, 0);
        assert!(exact_count > 2);
        let complete = solver.solve(board, exact_count + 1).unwrap();
        assert!(complete.exhaustive);
        assert_eq!(complete.solutions.len(), exact_count);
        let distinct: BTreeSet<_> = complete.solutions.iter().map(|s| s.placements).collect();
        assert_eq!(distinct.len(), exact_count);
    }

    #[test]
    fn shapes_match_photo_and_have_no_duplicate_orientations() {
        assert_eq!(PIECES.iter().map(|p| p.cells.len()).sum::<usize>(), 29);
        assert_eq!(
            PIECES
                .iter()
                .map(|p| orientations(p.cells).len())
                .collect::<Vec<_>>(),
            [1, 2, 2, 4, 2, 8, 1, 4, 4]
        );
        let solver = Solver::new();
        for indices in &solver.by_piece {
            let masks: BTreeSet<_> = indices.iter().map(|&i| solver.placements[i].mask).collect();
            assert_eq!(masks.len(), indices.len());
        }
    }

    #[test]
    fn rejects_invalid_blockers_and_coordinates() {
        assert!(Board::new(&[0; 7]).is_err());
        assert!(Board::new(&[0, 1, 2, 3, 4, 5, 36]).is_err());
        assert!(Board::new(&[0, 1]).is_err());
        assert_eq!(parse_coordinate("f6").unwrap(), 35);
        for invalid in ["A0", "G1", "A7", "A11", "", "é"] {
            assert!(parse_coordinate(invalid).is_err());
        }
    }

    #[test]
    fn two_isolated_cells_cannot_share_the_single_piece() {
        let board = Board::new(&[1, 6, 29, 34, 7, 14, 21]).unwrap();
        let solver = Solver::new();
        let result = solver.solve(board, 2).unwrap();
        assert!(result.exhaustive);
        assert!(result.solutions.is_empty());
        assert!(solver.solve(board, 0).is_err());
    }

    #[test]
    fn random_boards_are_reproducible_and_have_seven_distinct_blockers() {
        let mut a = Random::new(42);
        let mut b = Random::new(42);
        for _ in 0..100 {
            let board = a.board();
            assert_eq!(board, b.board());
            assert_eq!(board.blocked.count_ones(), 7);
        }
    }
}
