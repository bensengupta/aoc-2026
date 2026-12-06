use std::io::BufRead;

pub fn solve_part1<R: BufRead>(reader: R) {
    let line: Vec<u8> = reader
        .lines()
        .next()
        .expect("expected at least one line")
        .expect("failed to read line")
        .bytes()
        .map(|b| match b {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            c => {
                panic!("unexpected character: {}", c);
            }
        })
        .collect();

    let mut a = 0;
    let mut total = 0;
    for b in line {
        let dist = if b > a { b - a } else { 6 + b - a };
        total += u32::from(dist);
        a = b;
    }

    println!("{}", total);
}

pub fn solve_part2<R: BufRead>(reader: R) {
    let counts = reader
        .lines()
        .next()
        .expect("expected at least one line")
        .expect("failed to read line")
        .bytes()
        .map(|b| match b {
            // reversed order
            b'r' => 0 as usize,
            b'v' => 1,
            b'b' => 2,
            b'g' => 3,
            b'y' => 4,
            b'o' => 5,
            c => {
                panic!("unexpected character: {}", c);
            }
        })
        .fold([0; 6], |mut acc, b| {
            acc[b] += 1;
            return acc;
        });

    let mut total = 0;
    let mut a = 0;
    for b in 0..6 {
        if counts[b] > 0 {
            let dist = (6 + a - b) + 6 * (counts[b] - 1);
            total += dist;
            a = b;
        }
    }

    println!("{}", total);
}
