use std::{
    cmp::min,
    io::{BufRead, Error},
};

pub fn solve_part1<R: BufRead>(reader: R) {
    let grid: Vec<Vec<bool>> = reader
        .lines()
        .map(|line| {
            line.expect("failed to read line")
                .trim()
                .chars()
                .map(|c| c == '#')
                .collect()
        })
        .collect();

    let (rows, cols) = (grid.len(), grid[0].len());

    let mut total = 0;
    for r in 0..rows {
        for c in 0..cols {
            let maxsize = min(rows - r, cols - c);
            for size in 1..maxsize {
                let tl = grid[r][c];
                let tr = grid[r][c + size];
                let br = grid[r + size][c + size];
                let bl = grid[r + size][c];

                if tl && tr && bl && br {
                    total += 1;
                }
            }
        }
    }

    println!("{}", total);
}

pub fn solve_part2<R: BufRead>(reader: R) {
    let lines: Vec<Result<String, Error>> = reader.lines().collect();
    let rows = lines.len();

    let grid: Vec<bool> = lines
        .into_iter()
        .flat_map(|line| {
            line.expect("failed to read line")
                .trim()
                .chars()
                .map(|c| c == '#')
                .collect::<Vec<bool>>()
        })
        .collect();

    let cols = grid.len() / rows;

    let mut total = 0;
    for r in 0..rows {
        for c in 0..cols {
            let maxsize = min(rows - r, cols - c);
            for size in 1..maxsize {
                for rotation in 0..size {
                    let tl = rows * r + c + rotation;
                    let tr = rows * (r + rotation) + c + size;
                    let br = rows * (r + size) + c + size - rotation;
                    let bl = rows * (r + size - rotation) + c;

                    // for r in 0..rows {
                    //     for c in 0..cols {
                    //         let cur = r * rows + c;
                    //         if cur == tl || cur == tr || cur == br || cur == bl {
                    //             eprint!("{}", if grid[cur] { '#' } else { '.' });
                    //             continue;
                    //         }
                    //         eprint!("-");
                    //     }
                    //     eprintln!();
                    // }
                    // eprintln!();

                    if grid[tl] && grid[tr] && grid[bl] && grid[br] {
                        total += 1;
                    }
                }
            }
        }
    }

    println!("{}", total);
}
