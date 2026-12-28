use std::process::Command;

fn kitty_images(stdout: &str) -> Vec<Vec<u8>> {
    let mut images = Vec::new();
    let mut encoded = String::new();
    for command in stdout.split("\x1b_G").skip(1) {
        let (command, _) = command.split_once("\x1b\\").unwrap();
        let (control, payload) = command.split_once(';').unwrap();
        assert!(payload.len() <= 4096);
        assert_eq!(payload.len() % 4, 0);
        if encoded.is_empty() {
            assert!(control.starts_with("a=T,t=d,f=24,s=224,v=224,c=32,r=16,C=1,q=2,"));
        } else {
            assert!(control == "m=0" || control == "m=1");
        }
        encoded.push_str(payload);
        if control.ends_with("m=0") {
            let mut pixels = Vec::new();
            for quartet in encoded.as_bytes().as_chunks::<4>().0 {
                let mut value = 0u32;
                for &ch in quartet {
                    let digit = match ch {
                        b'A'..=b'Z' => ch - b'A',
                        b'a'..=b'z' => ch - b'a' + 26,
                        b'0'..=b'9' => ch - b'0' + 52,
                        b'+' => 62,
                        b'/' => 63,
                        b'=' => 0,
                        _ => panic!("invalid base64 byte"),
                    };
                    value = (value << 6) | u32::from(digit);
                }
                pixels.push((value >> 16) as u8);
                if quartet[2] != b'=' {
                    pixels.push((value >> 8) as u8);
                }
                if quartet[3] != b'=' {
                    pixels.push(value as u8);
                }
            }
            assert_eq!(pixels.len(), 224 * 224 * 3);
            images.push(pixels);
            encoded.clear();
        } else {
            assert!(control.ends_with("m=1"));
        }
    }
    assert!(encoded.is_empty(), "unterminated image transmission");
    assert_eq!(stdout.matches("\r\x1b[16A").count(), images.len());
    assert_eq!(stdout.matches("\x1b[16B\r").count(), images.len());
    images
}

#[test]
fn kitty_collect_prints_one_initial_image_without_answer_colors() {
    let output = Command::new(env!("CARGO_BIN_EXE_genius_square"))
        .args([
            "--kitty",
            "collect",
            "--seed",
            "5630463437731414908",
            "--attempts",
            "1",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("Solution"));
    assert!(stdout.contains("Blockers: A3 B3 C2 C6 D1 D3 E2"));
    let images = kitty_images(&stdout);
    assert_eq!(images.len(), 1);
    let mut blockers = 0;
    for cell in 0..36 {
        let offset = ((24 + cell / 6 * 32 + 16) * 224 + 24 + cell % 6 * 32 + 16) * 3;
        let pixel = &images[0][offset..offset + 3];
        if pixel == [8, 10, 12] {
            blockers += 1;
        } else {
            assert_eq!(pixel, [52, 59, 68]);
        }
    }
    assert_eq!(blockers, 7);
}

#[test]
fn kitty_solve_transmits_initial_and_solved_images() {
    let output = Command::new(env!("CARGO_BIN_EXE_genius_square"))
        .args(["solve", "A3", "B2", "B4", "C3", "C5", "C6", "F4", "--kitty"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let images = kitty_images(&stdout);
    assert_eq!(images.len(), 2);
    assert_ne!(images[0], images[1]);
    let top_left = ((24 + 16) * 224 + 24 + 16) * 3;
    assert_eq!(&images[0][top_left..top_left + 3], &[52, 59, 68]);
    assert_eq!(&images[1][top_left..top_left + 3], &[180, 65, 180]);
}

#[test]
fn solve_prints_colored_cells_without_a_legend() {
    let output = Command::new(env!("CARGO_BIN_EXE_genius_square"))
        .args(["solve", "A3", "B2", "B4", "C3", "C5", "C6", "F4"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let solution = stdout.split("Solution 1:\n").nth(1).unwrap();
    assert!(solution.contains("\x1b[45m  \x1b[0m"));
    assert_eq!(solution.matches("\x1b[40;97m##\x1b[0m").count(), 7);
    assert_eq!(solution.matches("\x1b[0m").count(), 36);
    for (color, cells) in [
        ("\x1b[44m", 1),
        ("\x1b[48;5;130m", 2),
        ("\x1b[48;5;208m", 3),
        ("\x1b[45m", 3),
        ("\x1b[100m", 4),
        ("\x1b[46m", 4),
        ("\x1b[42m", 4),
        ("\x1b[43m", 4),
        ("\x1b[41m", 4),
    ] {
        assert_eq!(solution.matches(color).count(), cells);
    }
    assert!(!stdout.contains("## = blocker"));
    assert!(!stdout.contains("Blue (single)"));
    assert!(!solution.contains("P P"));
}

#[test]
fn collect_prints_only_initial_blocker_boards() {
    // Seed 42 advanced past the 17574 samples preceding its first unique layout.
    let output = Command::new(env!("CARGO_BIN_EXE_genius_square"))
        .args([
            "collect",
            "--seed",
            "5630463437731414908",
            "--attempts",
            "1",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Processed 1 random samples: 1 uniquely solvable configurations"));
    assert!(stdout.contains("Unique configuration 1:"));
    assert!(stdout.contains("Blockers: A3 B3 C2 C6 D1 D3 E2"));
    assert!(stdout.contains(
        "  1 2 3 4 5 6\n\
A . . # . . .\n\
B . . # . . .\n\
C . # . . . #\n\
D # . # . . .\n\
E . # . . . .\n\
F . . . . . .\n"
    ));
    assert!(!stdout.contains('\x1b'));
    assert!(!stdout.contains("Solution"));
    assert_eq!(stdout.matches('#').count(), 7);
}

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
    assert!(!stdout.contains("## = blocker"));
    assert!(!stdout.contains("Blue (single)"));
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
