use genius_square::{Board, Random, Solution, Solver, parse_coordinate};
use std::time::{SystemTime, UNIX_EPOCH};

const HELP: &str = "\
Genius Square solver

Usage:
  genius_square [--kitty] [--seed N] [--attempts N]
  genius_square collect [--kitty] [--seed N] [--attempts N]
  genius_square solve [--kitty] A1 B2 C3 D4 E5 F6 A6

Default: check a random layout, then search for exactly one solution.
--seed N       Reproduce the random sequence (default: system time)
--attempts N   Maximum layouts to check (default: 100000)
--kitty        Draw boards as images using the Kitty graphics protocol.
               Requires a compatible terminal; no automatic fallback.
solve          Check seven supplied blockers and display up to two solutions
collect        Use the entire budget and print all uniquely solvable layouts,
               de-duplicated under rotations and reflections. Duplicate random
               samples count toward --attempts but are not solved again.
               Only initial blocker boards are printed, never their solutions.

Rows A-F run top to bottom; columns 1-6 run left to right.
Solutions use ANSI terminal background colors; ## marks a blocker.
Rotations and flips are allowed. Blockers are unrestricted distinct cells,
not restricted by the game's dice. Uniqueness means one colored tiling
on the fixed board; different placement orders do not count.";

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let kitty = args.iter().any(|arg| arg == "--kitty");
    args.retain(|arg| arg != "--kitty");
    let solver = Solver::new();
    if args.first().is_some_and(|arg| arg == "solve") {
        let cells = args[1..]
            .iter()
            .map(|s| parse_coordinate(s))
            .collect::<Result<Vec<_>, _>>()?;
        let board = Board::new(&cells)?;
        let result = solver.solve(board, 2)?;
        println!("Blockers: {}\n{result}", board.coordinates().join(" "));
        println!("{}", render_board(board, None, kitty));
        for (i, solution) in result.solutions.iter().enumerate() {
            println!(
                "Solution {}:\n{}",
                i + 1,
                render_board(board, Some(solution), kitty)
            );
        }
        return Ok(());
    }
    let mut seed = None;
    let mut attempts = 100_000usize;
    let collect = args.first().is_some_and(|arg| arg == "collect");
    let mut arguments = args[usize::from(collect)..].iter();
    while let Some(arg) = arguments.next() {
        match arg.as_str() {
            "--seed" => {
                seed = Some(
                    arguments
                        .next()
                        .ok_or("--seed requires a number")?
                        .parse::<u64>()
                        .map_err(|e| format!("invalid seed: {e}"))?,
                );
            }
            "--attempts" => {
                attempts = arguments
                    .next()
                    .ok_or("--attempts requires a number")?
                    .parse::<usize>()
                    .map_err(|e| format!("invalid attempt count: {e}"))?;
            }
            _ => return Err(format!("unknown argument {arg:?}; use --help")),
        }
    }
    if attempts == 0 {
        return Err("--attempts must be positive".into());
    }
    let seed = match seed {
        Some(seed) => seed,
        None => {
            let time = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| format!("cannot determine random seed: {e}"))?;
            time.as_secs() ^ u64::from(time.subsec_nanos()).rotate_left(32)
        }
    };
    println!("Seed: {seed}");
    let mut random = Random::new(seed);
    if collect {
        let collection = solver.collect_unique(&mut random, attempts)?;
        println!(
            "Processed {attempts} random samples: {} uniquely solvable configurations, \
             {} unsolvable, {} with multiple solutions, {} symmetry-equivalent duplicates.",
            collection.unique.len(),
            collection.unsolvable,
            collection.multiple,
            collection.duplicates,
        );
        for (i, (board, _)) in collection.unique.iter().enumerate() {
            println!("Unique configuration {}:", i + 1);
            println!("Blockers: {}", board.coordinates().join(" "));
            println!("{}", render_board(*board, None, kitty));
        }
        if collection.unique.is_empty() {
            println!("No unique layouts found within this budget; this does not prove none exist.");
        }
        return Ok(());
    }
    let mut unsolvable = 0;
    let mut multiple = 0;
    for attempt in 1..=attempts {
        let board = random.board();
        let result = solver.solve(board, 2)?;
        if attempt == 1 {
            println!("Initial random blockers: {}", board.coordinates().join(" "));
            println!("{result}\n{}", render_board(board, None, kitty));
            for (i, solution) in result.solutions.iter().enumerate() {
                println!(
                    "Initial solution {}:\n{}",
                    i + 1,
                    render_board(board, Some(solution), kitty)
                );
            }
        }
        if result.exhaustive && result.solutions.len() == 1 {
            println!("Unique layout found after {attempt} attempt(s).");
            println!("Blockers: {}", board.coordinates().join(" "));
            println!(
                "Exactly one solution (exhaustive search):\n{}",
                render_board(board, Some(&result.solutions[0]), kitty)
            );
            println!(
                "Earlier layouts: {unsolvable} unsolvable, {multiple} with multiple solutions."
            );
            return Ok(());
        }

        if result.solutions.is_empty() {
            unsolvable += 1;
        } else {
            multiple += 1;
        }
    }
    Err(format!(
        "no unique layout found in {attempts} attempts ({unsolvable} unsolvable, \
         {multiple} with multiple solutions); this does not prove none exist"
    ))
}

fn render_board(board: Board, solution: Option<&Solution>, kitty: bool) -> String {
    if kitty {
        board.render_kitty(solution)
    } else if let Some(solution) = solution {
        board.render_colored(solution)
    } else {
        board.render(None)
    }
}
