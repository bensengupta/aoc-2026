use std::{
    io::{BufRead, Error},
    str::Chars,
};

pub fn solve_part1<R: BufRead>(reader: R) {
    let lines: Vec<String> = reader
        .lines()
        .collect::<Result<Vec<String>, Error>>()
        .expect("failed to read line");

    fn solve(barcode_chars: Chars, ins_size: usize) -> bool {
        let mut slots: Vec<char> = vec!['?'; ins_size];

        let mut i = 0;
        for c in barcode_chars {
            match (c, slots[i]) {
                // '?' in barcode is a wildcard -> skip
                ('?', _) => {}
                // '?' in slots is an empty slot -> assign
                (c, '?') => slots[i] = c,
                // if barcode and slots match -> skip
                (c, e) if c == e => {}
                // barcode and slots do not match
                // no solution
                _ => return false,
            }
            i = (i + 1) % ins_size;
        }
        return true;
    }

    let mut total = 0;

    'outer: for barcode in lines {
        for ins_size in 1..=barcode.len() {
            if solve(barcode.chars(), ins_size) {
                total += ins_size;
                continue 'outer;
            }
        }
    }

    println!("{}", total);
}
pub fn solve_part2<R: BufRead>(reader: R) {
    let barcode = reader
        .lines()
        .collect::<Result<Vec<String>, Error>>()
        .expect("failed to read line")
        .join("");

    fn solve(barcode_chars: Chars, ins_size: usize) -> bool {
        let mut slots: Vec<char> = vec!['?'; ins_size];

        let mut i = 0;
        for c in barcode_chars {
            match (c, slots[i]) {
                // '?' in barcode is a wildcard -> skip
                ('?', _) => {}
                // '?' in slots is an empty slot -> assign
                (c, '?') => slots[i] = c,
                // if barcode and slots match -> skip
                (c, e) if c == e => {}
                // barcode and slots do not match
                // no solution
                _ => return false,
            }
            i = (i + 1) % ins_size;
        }
        return true;
    }

    let mut total = 0;

    for ins_size in 1..=barcode.len() {
        if solve(barcode.chars(), ins_size) {
            total = ins_size;
            break;
        }
    }

    println!("{}", total);
}
