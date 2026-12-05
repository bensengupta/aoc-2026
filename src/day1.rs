use std::{collections::HashMap, io::BufRead};

pub fn solve_part1<R: BufRead>(reader: R) {
    let mut counts = reader
        .lines()
        .map(|line| {
            line.expect("failed to read line")
                .parse::<u32>()
                .expect("invalid integer")
        })
        .fold(HashMap::new(), |mut acc, num| {
            *acc.entry(num).or_insert(0) += 1;
            acc
        });

    let mut ids = vec![];

    for _ in 0..3 {
        let &id = counts
            .iter()
            .max_by_key(|&(_, v)| v)
            .expect("failed to find max")
            .0;
        counts.remove(&id);
        ids.push(id);
    }

    let product: u32 = ids.into_iter().product();

    println!("{}", product);
}

pub fn solve_part2<R: BufRead>(reader: R) {
    let mut counts = reader
        .lines()
        .map(|line| {
            line.expect("failed to read line")
                .parse::<u32>()
                .expect("invalid integer")
        })
        .fold(HashMap::new(), |mut acc, num| {
            *acc.entry(num).or_insert(0) += 1;
            acc
        });

    let mut ids = vec![];

    for _ in 0..3 {
        let &id = counts
            .iter()
            .min_by_key(|&(_, v)| v)
            .expect("failed to find max")
            .0;
        counts.remove(&id);
        ids.push(id);
    }

    let product: u32 = ids.into_iter().product();

    println!("{}", product);
}
