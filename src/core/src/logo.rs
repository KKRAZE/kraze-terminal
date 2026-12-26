use std::env;
use std::io::{self, IsTerminal, Write};
use std::thread;
use std::time::Duration;

const GREEN: &str = "\x1b[38;2;118;255;3m";
const DIM: &str = "\x1b[38;2;76;150;28m";
const RESET: &str = "\x1b[0m";

// A small extruded K point-cloud, rendered locally with no external binaries.
const K: [&str; 7] = [
    "10001",
    "10010",
    "10100",
    "11000",
    "10100",
    "10010",
    "10001",
];

fn frame(angle: f32) -> Vec<String> {
    let (sin_y, cos_y) = angle.sin_cos();
    let (sin_x, cos_x) = (angle * 0.55).sin_cos();
    let mut cells = vec![vec![' '; 43]; 19];
    let mut depth = vec![vec![f32::NEG_INFINITY; 43]; 19];

    for (row, pattern) in K.iter().enumerate() {
        for (col, bit) in pattern.chars().enumerate() {
            if bit != '1' { continue; }
            for z in -3..=3 {
                let x = (col as f32 - 2.0) * 1.5;
                let y = (3.0 - row as f32) * 1.5;
                let z = z as f32 * 0.8;
                let rx = x * cos_y - z * sin_y;
                let rz = x * sin_y + z * cos_y;
                let ry = y * cos_x - rz * sin_x;
                let rz2 = y * sin_x + rz * cos_x;
                let perspective = 10.0 / (rz2 + 15.0);
                let sx = (21.0 + rx * perspective * 1.8).round() as isize;
                let sy = (9.0 - ry * perspective * 1.8).round() as isize;
                if sx < 0 || sy < 0 || sx >= 43 || sy >= 19 { continue; }
                let (sx, sy) = (sx as usize, sy as usize);
                if rz2 > depth[sy][sx] {
                    depth[sy][sx] = rz2;
                    cells[sy][sx] = if z.abs() > 1.5 { '+' } else { '#'};
                }
            }
        }
    }

    cells.into_iter().map(|row| row.into_iter().collect()).collect()
}

pub fn animate() {
    let animated = io::stdout().is_terminal()
        && env::var_os("KRAZE_NO_ANIMATION").is_none()
        && env::var("TERM").map(|v| v != "dumb").unwrap_or(true);
    // Play three complete rotations before handing control back to startup.
    let frames = if animated { 108 } else { 1 };
    let mut out = io::stdout();

    for i in 0..frames {
        let angle = if animated { i as f32 * 0.19 } else { 0.65 };
        if animated { print!("\x1b[H"); }
        for row in frame(angle) {
            println!("{GREEN}{row}{RESET}");
        }
        println!("{GREEN}              K R A Z E{RESET}");
        println!("{DIM}        BUILD SMARTER. WORK SIMPLER.{RESET}");
        let _ = out.flush();
        if animated { thread::sleep(Duration::from_millis(55)); }
    }
    println!();
}
