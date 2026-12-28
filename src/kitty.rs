use crate::{Board, SIDE, Solution};
use std::fmt::Write;

const CELL: usize = 32;
const MARGIN: usize = 24;
const SIZE: usize = MARGIN + SIDE * CELL + 8;
const DISPLAY_ROWS: usize = 16;
const BACKGROUND: [u8; 3] = [24, 28, 34];
const EMPTY: [u8; 3] = [52, 59, 68];
const BLOCKER: [u8; 3] = [8, 10, 12];
const LABEL: [u8; 3] = [220, 225, 232];
const COLORS: [[u8; 3]; 9] = [
    [40, 90, 220],
    [150, 90, 45],
    [245, 135, 35],
    [180, 65, 180],
    [140, 145, 150],
    [30, 190, 210],
    [45, 175, 85],
    [245, 215, 40],
    [225, 50, 55],
];

impl Board {
    /// Direct RGB Kitty graphics transmission. Requires a compatible terminal.
    /// With no solution, the image contains only blockers and empty cells.
    pub fn render_kitty(self, solution: Option<&Solution>) -> String {
        let encoded = base64(&self.kitty_pixels(solution));
        // Reserve screen rows before drawing so following output cannot overlap the image.
        let mut output = "\n".repeat(DISPLAY_ROWS);
        write!(output, "\r\x1b[{DISPLAY_ROWS}A").unwrap();
        let chunks = encoded.as_bytes().chunks(4096);
        let count = chunks.len();
        for (index, chunk) in chunks.enumerate() {
            output.push_str("\x1b_G");
            if index == 0 {
                write!(
                    output,
                    "a=T,t=d,f=24,s={SIZE},v={SIZE},c=32,r={DISPLAY_ROWS},C=1,q=2,"
                )
                .unwrap();
            }
            write!(output, "m={};", usize::from(index + 1 < count)).unwrap();
            output.push_str(std::str::from_utf8(chunk).unwrap());
            output.push_str("\x1b\\");
        }
        write!(output, "\x1b[{DISPLAY_ROWS}B\r").unwrap();
        output
    }

    fn kitty_pixels(self, solution: Option<&Solution>) -> Vec<u8> {
        let mut pixels = BACKGROUND.repeat(SIZE * SIZE);
        for row in 0..SIDE {
            for column in 0..SIDE {
                let bit = 1 << (row * SIDE + column);
                let blocked = self.blocked & bit != 0;
                let color = if blocked {
                    EMPTY
                } else {
                    solution
                        .and_then(|s| s.placements.iter().position(|mask| mask & bit != 0))
                        .map_or(EMPTY, |piece| COLORS[piece])
                };
                let left = MARGIN + column * CELL;
                let top = MARGIN + row * CELL;
                for y in 1..CELL - 1 {
                    for x in 1..CELL - 1 {
                        let dx = x as i32 - (CELL / 2) as i32;
                        let dy = y as i32 - (CELL / 2) as i32;
                        let color = if blocked && dx * dx + dy * dy <= 100 {
                            BLOCKER
                        } else {
                            color
                        };
                        set_pixel(&mut pixels, left + x, top + y, color);
                    }
                }
            }
        }
        for index in 0..SIDE {
            draw_label(
                &mut pixels,
                MARGIN + index * CELL + CELL / 2 - 3,
                7,
                DIGITS[index],
            );
            draw_label(
                &mut pixels,
                8,
                MARGIN + index * CELL + CELL / 2 - 5,
                LETTERS[index],
            );
        }
        pixels
    }
}

fn set_pixel(pixels: &mut [u8], x: usize, y: usize, color: [u8; 3]) {
    let offset = (y * SIZE + x) * 3;
    pixels[offset..offset + 3].copy_from_slice(&color);
}

const DIGITS: [[u8; 5]; 6] = [
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
];
const LETTERS: [[u8; 5]; 6] = [
    [2, 5, 7, 5, 5],
    [6, 5, 6, 5, 6],
    [3, 4, 4, 4, 3],
    [6, 5, 5, 5, 6],
    [7, 4, 6, 4, 7],
    [7, 4, 6, 4, 4],
];

fn draw_label(pixels: &mut [u8], x: usize, y: usize, glyph: [u8; 5]) {
    for (row, bits) in glyph.into_iter().enumerate() {
        for column in 0..3 {
            if bits & (1 << (2 - column)) != 0 {
                for dy in 0..2 {
                    for dx in 0..2 {
                        set_pixel(pixels, x + column * 2 + dx, y + row * 2 + dy, LABEL);
                    }
                }
            }
        }
    }
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let value = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        output.push(ALPHABET[((value >> 18) & 63) as usize] as char);
        output.push(ALPHABET[((value >> 12) & 63) as usize] as char);
        output.push(if chunk.len() > 1 {
            ALPHABET[((value >> 6) & 63) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            ALPHABET[(value & 63) as usize] as char
        } else {
            '='
        });
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Solver, parse_coordinate};

    #[test]
    fn base64_matches_standard_vectors() {
        for (input, expected) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(input.as_bytes()), expected);
        }
        assert_eq!(base64(&[255, 255, 255]), "////");
    }

    #[test]
    fn raster_matches_blockers_and_solution_without_leaking_answers() {
        let board = Board::new(
            &"A3 B2 B4 C3 C5 C6 F4"
                .split_whitespace()
                .map(|s| parse_coordinate(s).unwrap())
                .collect::<Vec<_>>(),
        )
        .unwrap();
        let solution = Solver::new().solve(board, 2).unwrap().solutions.remove(0);
        let initial = board.kitty_pixels(None);
        let solved = board.kitty_pixels(Some(&solution));
        assert_eq!(initial.len(), SIZE * SIZE * 3);
        for cell in 0..SIDE * SIDE {
            let x = MARGIN + cell % SIDE * CELL + CELL / 2;
            let y = MARGIN + cell / SIDE * CELL + CELL / 2;
            let offset = (y * SIZE + x) * 3;
            let blocked = board.blocked & (1 << cell) != 0;
            assert_eq!(
                &initial[offset..offset + 3],
                if blocked { &BLOCKER } else { &EMPTY }
            );
            let expected = if blocked {
                BLOCKER
            } else {
                COLORS[solution
                    .placements
                    .iter()
                    .position(|mask| mask & (1 << cell) != 0)
                    .unwrap()]
            };
            assert_eq!(&solved[offset..offset + 3], &expected);
        }
        assert!(initial.as_chunks::<3>().0.contains(&LABEL));
    }
}
