use rustc_hash::FxHashSet;
use std::{num::ParseIntError, str::FromStr};

enum Btn {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(char, char),
    Octal,
}

impl FromStr for Btn {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.strip_circumfix('[', ']').unwrap();
        match s {
            "oct" => Ok(Self::Octal),
            "bksp" => Ok(Self::Divide(10)),
            _ if let Some((a, b)) = s.split_once("->") => Ok(Self::Replace(
                a.chars().next().unwrap(),
                b.chars().next().unwrap(),
            )),
            _ if let Some(a) = s.strip_prefix('*') => Ok(Self::Multiply(a.parse()?)),
            _ if let Some(a) = s.strip_prefix('/') => Ok(Self::Divide(a.parse()?)),
            a => Ok(Self::Append(a.parse()?)),
        }
    }
}

impl Btn {
    fn apply(&self, n: u32) -> u32 {
        match self {
            Self::Append(a) => n * 10 + a,
            Self::Multiply(a) => n * a,
            Self::Divide(a) => n / a,
            Self::Replace(a, b) => n.to_string().replace(*a, &b.to_string()).parse().unwrap(),
            Self::Octal => {
                let mut x = n;
                let mut o = 0;
                let mut i = 0;
                while x != 0 {
                    o += (x % 8) * 10u32.pow(i);
                    x >>= 3;
                    i += 1;
                }
                o
            }
        }
    }
}

fn part1(input: String) {
    let buttons: Vec<Btn> = input
        .split_whitespace()
        .map(|b| b.parse::<Btn>().unwrap())
        .collect();
    let mut sum = 0;
    let mut seen = FxHashSet::default();
    for b1 in &buttons {
        let mut x = b1.apply(0);
        for b2 in &buttons {
            let prev = x;
            x = b2.apply(x);
            for b3 in &buttons {
                let res = b3.apply(x);
                if seen.insert(res) {
                    sum += res;
                }
            }
            x = prev;
        }
    }
    println!("{sum}");
}

fn recurse(n: u32, seen: &mut FxHashSet<u32>, buttons: &[Btn]) -> u32 {
    let mut sum = 0;
    for b in buttons {
        let m = b.apply(n);
        if m < 10000 && seen.insert(m) {
            sum += m;
            sum += recurse(m, seen, buttons);
        }
    }
    sum
}

fn part2(input: String) {
    let buttons: Vec<Btn> = input
        .split_whitespace()
        .map(|b| b.parse::<Btn>().unwrap())
        .collect();
    let mut seen = FxHashSet::default();
    println!("{}", recurse(0, &mut seen, &buttons));
}

util::aoc_main!();
