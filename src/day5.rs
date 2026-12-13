use std::{collections::HashSet, io::BufRead};

use regex::{Regex, RegexSet};

pub fn solve_part1<R: BufRead>(reader: R) {
    #[derive(Debug)]
    enum Button {
        Append(u32),
        Multiply(u32),
        Divide(u32),
        Replace(u32, u32),
        Octal,
        Backspace,
    }

    impl Button {
        fn parse(s: &str) -> Self {
            let patterns = [
                r"\[(\d+)\]",
                r"\[\*(\d+)\]",
                r"\[\/(\d+)\]",
                r"\[(\d+)->(\d+)\]",
                r"\[oct\]",
                r"\[bksp\]",
            ];
            let set = RegexSet::new(&patterns).expect("failed to compile regexes");
            let regexes: Vec<Regex> = patterns.iter().map(|p| Regex::new(p).unwrap()).collect();

            let idx = set
                .matches(s)
                .into_iter()
                .next()
                .expect("unexpected button format");
            let caps = regexes[idx].captures(s).unwrap();
            match idx {
                0 => Self::Append(caps[1].parse().unwrap()),
                1 => Self::Multiply(caps[1].parse().unwrap()),
                2 => Self::Divide(caps[1].parse().unwrap()),
                3 => Self::Replace(caps[1].parse().unwrap(), caps[2].parse().unwrap()),
                4 => Self::Octal,
                5 => Self::Backspace,
                _ => unreachable!(),
            }
        }

        fn apply(&self, input: u32) -> u32 {
            match self {
                &Self::Append(a) => input * 10 + a,
                &Self::Multiply(a) => input * a,
                &Self::Divide(a) => input / a,
                &Self::Replace(a, b) => {
                    let num_digits = if input == 0 { 1 } else { input.ilog10() + 1 };
                    let mut n = input;
                    let mut result = 0;
                    let mut place = 1;

                    for _ in 0..num_digits {
                        let old_digit = n % 10;
                        let new_digit = if old_digit == a { b } else { old_digit };
                        result += new_digit * place;
                        n /= 10;
                        place *= 10;
                    }

                    result
                }
                &Self::Octal => {
                    let mut n = input;
                    let mut result = 0;
                    let mut place = 1;

                    while n > 0 {
                        result += (n % 8) * place;
                        n /= 8;
                        place *= 10;
                    }

                    result
                }
                &Self::Backspace => input / 10,
            }
        }
    }

    let buttons: Vec<Button> = reader
        .lines()
        .next()
        .expect("file must have at least one line")
        .expect("failed to read line")
        .split(" ")
        .map(Button::parse)
        .collect();

    let mut reachable_set: HashSet<u32> = HashSet::from([0]);
    let mut current: Vec<u32> = vec![0];

    for _ in 0..3 {
        let mut next: Vec<u32> = vec![];
        for n in current {
            for button in &buttons {
                let m = button.apply(n);
                if !reachable_set.contains(&m) {
                    reachable_set.insert(m);
                    next.push(m);
                }
            }
        }
        current = next;
    }

    let sum: u32 = reachable_set.iter().sum();
    println!("{}", sum);
}

pub fn solve_part2<R: BufRead>(reader: R) {
    #[derive(Debug)]
    enum Button {
        Append(u32),
        Multiply(u32),
        Divide(u32),
        Replace(u32, u32),
        Octal,
        Backspace,
    }

    impl Button {
        fn parse(s: &str) -> Self {
            let patterns = [
                r"\[(\d+)\]",
                r"\[\*(\d+)\]",
                r"\[\/(\d+)\]",
                r"\[(\d+)->(\d+)\]",
                r"\[oct\]",
                r"\[bksp\]",
            ];
            let set = RegexSet::new(&patterns).expect("failed to compile regexes");
            let regexes: Vec<Regex> = patterns.iter().map(|p| Regex::new(p).unwrap()).collect();

            let idx = set
                .matches(s)
                .into_iter()
                .next()
                .expect("unexpected button format");
            let caps = regexes[idx].captures(s).unwrap();
            match idx {
                0 => Self::Append(caps[1].parse().unwrap()),
                1 => Self::Multiply(caps[1].parse().unwrap()),
                2 => Self::Divide(caps[1].parse().unwrap()),
                3 => Self::Replace(caps[1].parse().unwrap(), caps[2].parse().unwrap()),
                4 => Self::Octal,
                5 => Self::Backspace,
                _ => unreachable!(),
            }
        }

        fn apply(&self, input: u32) -> u32 {
            let result = match self {
                &Self::Append(a) => input * 10 + a,
                &Self::Multiply(a) => input * a,
                &Self::Divide(a) => input / a,
                &Self::Replace(a, b) => {
                    let num_digits = if input == 0 { 1 } else { input.ilog10() + 1 };
                    let mut n = input;
                    let mut result = 0;
                    let mut place = 1;

                    for _ in 0..num_digits {
                        let old_digit = n % 10;
                        let new_digit = if old_digit == a { b } else { old_digit };
                        result += new_digit * place;
                        n /= 10;
                        place *= 10;
                    }

                    result
                }
                &Self::Octal => {
                    let mut n = input;
                    let mut result = 0;
                    let mut place = 1;

                    while n > 0 {
                        result += (n % 8) * place;
                        n /= 8;
                        place *= 10;
                    }

                    result
                }
                &Self::Backspace => input / 10,
            };

            if result > 9999 { input } else { result }
        }
    }

    let buttons: Vec<Button> = reader
        .lines()
        .next()
        .expect("file must have at least one line")
        .expect("failed to read line")
        .split(" ")
        .map(Button::parse)
        .collect();

    let mut reachable_set: HashSet<u32> = HashSet::from([0]);
    let mut current: Vec<u32> = vec![0];

    while current.len() > 0 {
        let mut next: Vec<u32> = vec![];
        for n in current {
            for button in &buttons {
                let m = button.apply(n);
                if !reachable_set.contains(&m) {
                    reachable_set.insert(m);
                    next.push(m);
                }
            }
        }
        current = next;
    }

    let sum: u32 = reachable_set.iter().sum();
    println!("{}", sum);
}
