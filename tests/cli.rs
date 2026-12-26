use std::process::Command;

#[test]
fn collect_finishes_the_budget_even_without_a_discovery() {
    let output = Command::new(env!("CARGO_BIN_EXE_genius_square"))
        .args(["collect", "--seed", "42", "--attempts", "1"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Processed 1 random samples: 0 uniquely solvable configurations"));
    assert!(stdout.contains("No unique layouts found within this budget"));
    assert!(!stdout.contains("Initial random blockers:"));
}

#[test]
fn collect_rejects_a_zero_budget() {
    let output = Command::new(env!("CARGO_BIN_EXE_genius_square"))
        .args(["collect", "--attempts", "0"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("--attempts must be positive")
    );
}
