//! Chunky block letters for the signs, built from the same parts as the props.

use bevy::prelude::*;

use super::props::{block, soft_block};
use crate::models::Part;

/// Dots down each letter. They are 5 dots across.
const ROWS: usize = 7;
/// Dots from one letter, or line, to the next.
const ADVANCE: f32 = 6.0;
const LINE_ADVANCE: f32 = 9.0;

/// A panel with a border and a text, centred on the origin and facing +Z.
/// Lines are separated by `\n`; the text is as large as fits.
pub fn sign(text: &str, size: Vec2, color: Color) -> Vec<Part> {
    const BORDER: f32 = 0.08;

    let mut parts = vec![
        soft_block([size.x, size.y, 0.08], [0.0; 3], super::props::CREAM),
        block(
            [size.x - BORDER, size.y - BORDER, 0.02],
            [0.0, 0.0, 0.035],
            color,
        ),
    ];
    parts.extend(letters(
        text,
        size - Vec2::splat(BORDER * 3.0),
        0.05,
        super::props::INK,
    ));
    parts
}

fn letters(text: &str, room: Vec2, z: f32, color: Color) -> Vec<Part> {
    let lines: Vec<&str> = text.lines().collect();
    let dots = |line: &str| line.chars().count() as f32 * ADVANCE - 1.0;
    let width = lines.iter().map(|line| dots(line)).fold(1.0, f32::max);
    let height = lines.len() as f32 * LINE_ADVANCE - 2.0;
    let dot = (room.x / width).min(room.y / height);

    let mut parts = Vec::new();
    for (row, line) in lines.iter().enumerate() {
        let top = height / 2.0 - row as f32 * LINE_ADVANCE;
        for (column, letter) in line.chars().enumerate() {
            let left = column as f32 * ADVANCE - dots(line) / 2.0;
            for (y, pattern) in glyph(letter).iter().enumerate() {
                for (start, length) in runs(pattern) {
                    let center = Vec2::new(
                        left + start as f32 + length as f32 / 2.0,
                        top - y as f32 - 0.5,
                    ) * dot;
                    parts.push(block(
                        [length as f32 * dot, dot, 0.02],
                        [center.x, center.y, z],
                        color,
                    ));
                }
            }
        }
    }
    parts
}

/// The start and length of each unbroken row of dots.
fn runs(pattern: &str) -> Vec<(usize, usize)> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for (i, dot) in pattern.bytes().enumerate() {
        match runs.last_mut() {
            _ if dot != b'#' => {}
            Some((start, length)) if *start + *length == i => *length += 1,
            _ => runs.push((i, 1)),
        }
    }
    runs
}

/// Capitals only, as that is all the signs use.
fn glyph(letter: char) -> [&'static str; ROWS] {
    match letter {
        ' ' => ["     "; ROWS],
        '&' => [
            " ##  ", "#  # ", "# #  ", " #   ", "# # #", "#  # ", " ## #",
        ],
        'A' => [
            " ### ", "#   #", "#   #", "#####", "#   #", "#   #", "#   #",
        ],
        'B' => [
            "#### ", "#   #", "#   #", "#### ", "#   #", "#   #", "#### ",
        ],
        'C' => [
            " ### ", "#   #", "#    ", "#    ", "#    ", "#   #", " ### ",
        ],
        'D' => [
            "#### ", "#   #", "#   #", "#   #", "#   #", "#   #", "#### ",
        ],
        'E' => [
            "#####", "#    ", "#    ", "#### ", "#    ", "#    ", "#####",
        ],
        'F' => [
            "#####", "#    ", "#    ", "#### ", "#    ", "#    ", "#    ",
        ],
        'G' => [
            " ### ", "#   #", "#    ", "# ###", "#   #", "#   #", " ### ",
        ],
        'H' => [
            "#   #", "#   #", "#   #", "#####", "#   #", "#   #", "#   #",
        ],
        'I' => [
            " ### ", "  #  ", "  #  ", "  #  ", "  #  ", "  #  ", " ### ",
        ],
        'J' => [
            "  ###", "   # ", "   # ", "   # ", "   # ", "#  # ", " ##  ",
        ],
        'K' => [
            "#   #", "#  # ", "# #  ", "##   ", "# #  ", "#  # ", "#   #",
        ],
        'L' => [
            "#    ", "#    ", "#    ", "#    ", "#    ", "#    ", "#####",
        ],
        'M' => [
            "#   #", "## ##", "# # #", "# # #", "#   #", "#   #", "#   #",
        ],
        'N' => [
            "#   #", "##  #", "# # #", "#  ##", "#   #", "#   #", "#   #",
        ],
        'O' => [
            " ### ", "#   #", "#   #", "#   #", "#   #", "#   #", " ### ",
        ],
        'P' => [
            "#### ", "#   #", "#   #", "#### ", "#    ", "#    ", "#    ",
        ],
        'Q' => [
            " ### ", "#   #", "#   #", "#   #", "# # #", "#  # ", " ## #",
        ],
        'R' => [
            "#### ", "#   #", "#   #", "#### ", "# #  ", "#  # ", "#   #",
        ],
        'S' => [
            " ### ", "#   #", "#    ", " ### ", "    #", "#   #", " ### ",
        ],
        'T' => [
            "#####", "  #  ", "  #  ", "  #  ", "  #  ", "  #  ", "  #  ",
        ],
        'U' => [
            "#   #", "#   #", "#   #", "#   #", "#   #", "#   #", " ### ",
        ],
        'V' => [
            "#   #", "#   #", "#   #", "#   #", "#   #", " # # ", "  #  ",
        ],
        'W' => [
            "#   #", "#   #", "#   #", "# # #", "# # #", "## ##", "#   #",
        ],
        'X' => [
            "#   #", "#   #", " # # ", "  #  ", " # # ", "#   #", "#   #",
        ],
        'Y' => [
            "#   #", "#   #", " # # ", "  #  ", "  #  ", "  #  ", "  #  ",
        ],
        'Z' => [
            "#####", "    #", "   # ", "  #  ", " #   ", "#    ", "#####",
        ],
        _ => panic!("the sign letters have no {letter:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_all_the_same_size() {
        for letter in ('A'..='Z').chain([' ', '&']) {
            for row in glyph(letter) {
                assert_eq!(row.len(), 5, "{letter}");
            }
        }
    }

    #[test]
    fn a_text_stays_within_its_room() {
        let room = Vec2::new(2.0, 0.8);
        for text in ["TOYS", "BATHROOM &\nCLEANING"] {
            for part in letters(text, room, 0.0, Color::BLACK) {
                let edge = part.offset.truncate().abs() + part.size.truncate() / 2.0;
                assert!(edge.cmple(room / 2.0 + 1e-4).all(), "{text}: {edge}");
            }
        }
    }
}
