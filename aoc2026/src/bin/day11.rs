use rustc_hash::FxHashSet;

use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Add(i64),
    Sub(i64),
    AddCond(i64, Condition),
    SubCond(i64, Condition),
}

impl Instruction {
    fn exec(&self, acc: i64) -> i64 {
        match self {
            // Use saturating arithmetic to handle i64:MIN as -infinity
            Instruction::Add(n) => acc.saturating_add(*n),
            Instruction::Sub(n) => n.saturating_sub(acc),
            Instruction::AddCond(n, condition) => {
                if condition.holds(acc) {
                    acc.saturating_add(*n)
                } else {
                    acc
                }
            }
            Instruction::SubCond(n, condition) => {
                if condition.holds(acc) {
                    n.saturating_sub(acc)
                } else {
                    acc
                }
            }
        }
    }

    fn reverse(&self, acc: i64) -> Vec<i64> {
        match self {
            Instruction::Add(n) => vec![acc.saturating_sub(*n)],
            Instruction::Sub(n) => vec![n.saturating_sub(acc)],
            Instruction::AddCond(n, condition) => {
                let before = acc.saturating_sub(*n);
                match (condition.holds(before), condition.holds(acc)) {
                    (true, true) => vec![before],
                    (true, false) => vec![before, acc],
                    (false, true) => vec![],
                    (false, false) => vec![acc],
                }
            }
            Instruction::SubCond(n, condition) => {
                let before = n.saturating_sub(acc);
                match (condition.holds(before), condition.holds(acc)) {
                    (true, true) => vec![before],
                    (true, false) => vec![before, acc],
                    (false, true) => vec![],
                    (false, false) => vec![acc],
                }
            }
        }
    }

    // Feed forward previous ranges and add new ones for conditional instructions
    fn exec_ranges(&self, prev: &[(i64, u64)]) -> Vec<(i64, u64)> {
        let mut buckets: Vec<(i64, u64)> = match self {
            Instruction::Add(_) => {
                let mut bucks: Vec<(i64, u64)> = prev
                    .iter()
                    .map(|&(point, c)| (self.exec(point), c))
                    .collect();
                bucks[0].0 = i64::MIN;
                bucks
            }
            Instruction::AddCond(n, condition) => {
                // 2 new ranges required: condition point and moved condition point
                let mut bucks: Vec<(i64, u64)> = prev
                    .iter()
                    .map(|&(point, c)| (self.exec(point), c))
                    .collect();
                let cond_point = condition.inflection_point();
                let moved_point = cond_point + n;
                bucks.push((cond_point, 0));
                bucks.push((moved_point, 0));
                bucks[0].0 = i64::MIN;
                bucks
            }
            Instruction::Sub(_) => {
                // All ranges have to be reversed by tracking previous end points
                let mut bucks: Vec<(i64, u64)> = Vec::with_capacity(prev.len());
                bucks.push((i64::MIN, 0));
                for i in 0..prev.len() - 1 {
                    let end = prev[i + 1].0 - 1; // inclusive
                    // Flip all ranges
                    bucks.push((self.exec(end), 0));
                }
                bucks
            }
            Instruction::SubCond(n, condition) => {
                // 2 new ranges required: condition point and swapped condition point.
                // All ranges in condition range have to be reversed: Track previous end point as
                // range start points.
                let mut bucks = prev.to_vec();
                let cond_point = condition.inflection_point();
                bucks.push((cond_point, 0));
                bucks.sort();
                bucks.dedup();
                for i in 0..bucks.len() - 1 {
                    let start = bucks[i].0;
                    let end = bucks[i + 1].0 - 1; // inclusive
                    assert_eq!(condition.holds(start), condition.holds(end));
                    if condition.holds(start) {
                        // Range needs to get flipped
                        bucks[i].0 = self.exec(end);
                    }
                }
                match condition {
                    Condition::Greater(c) => {
                        // With Condition::Greater the condition point gets eaten and we have to readd it
                        bucks.push((cond_point, 0));
                        // Terminating swapped condition range (exclusive)
                        bucks.push((n - c, 0));
                    }
                    Condition::Less(c) => {
                        // With Condition::Less the beginning of the first range gets eaten instead
                        bucks.push((i64::MIN, 0));
                        // Initiating swapped condition range (inclusive)
                        bucks.push((n - c + 1, 0));
                    }
                }
                bucks
            }
        };
        buckets.sort();
        buckets.dedup();
        buckets
    }
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((inst, cond)) = s.split_once(" if ") {
            let cond = if let Some(n) = cond.strip_prefix("acc < ") {
                Condition::Less(n.parse::<i64>().map_err(|e| e.to_string())?)
            } else if let Some(n) = cond.strip_prefix("acc > ") {
                Condition::Greater(n.parse::<i64>().map_err(|e| e.to_string())?)
            } else {
                return Err("Invalid condition".to_string());
            };
            return match inst.parse::<Instruction>()? {
                Instruction::Add(n) => Ok(Instruction::AddCond(n, cond)),
                Instruction::Sub(n) => Ok(Instruction::SubCond(n, cond)),
                _ => Err("Multiple conditions".to_string()),
            };
        }
        let term = s
            .strip_prefix("acc = ")
            .ok_or("Line doesn't start with 'acc = '".to_string())?;
        if let Some((_acc, n)) = term.split_once(" + ") {
            return Ok(Instruction::Add(
                n.parse::<i64>().map_err(|e| e.to_string())?,
            ));
        }
        if let Some((n, _acc)) = term.split_once(" - ") {
            return Ok(Instruction::Sub(
                n.parse::<i64>().map_err(|e| e.to_string())?,
            ));
        }
        Err("Invalid input".to_string())
    }
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    Greater(i64),
    Less(i64),
}

impl Condition {
    fn holds(&self, acc: i64) -> bool {
        match self {
            Condition::Greater(n) => acc > *n,
            Condition::Less(n) => acc < *n,
        }
    }

    // First value in upper range
    fn inflection_point(&self) -> i64 {
        match self {
            Condition::Greater(n) => n + 1,
            Condition::Less(n) => *n,
        }
    }
}

fn part1(input: String) {
    let mut acc = 2026;
    for inst in input.lines().map(|l| l.parse::<Instruction>().unwrap()) {
        acc = inst.exec(acc);
    }
    println!("{acc}");
}

fn target_bucket(buckets: &mut [(i64, u64)], a: i64) -> &mut (i64, u64) {
    let target_bucket = buckets
        .iter()
        .position(|&(e, _)| e > a) // Find first bucket after a
        .unwrap_or(buckets.len())
        - 1; // And go back one step
    buckets.get_mut(target_bucket).unwrap()
}

fn part2(input: String) {
    let instructions: Vec<Instruction> = input
        .lines()
        .map(|l| l.parse::<Instruction>().unwrap())
        .collect();
    let mut buckets_per_inst: Vec<Vec<(i64, u64)>> = Vec::with_capacity(instructions.len() + 1);
    // Add u64::MIN as beginning the first range starting at -inf
    buckets_per_inst.push(vec![(i64::MIN, 0)]);
    for inst in &instructions {
        let buckets = inst.exec_ranges(buckets_per_inst.last().unwrap());
        buckets_per_inst.push(buckets);
    }

    target_bucket(buckets_per_inst.last_mut().unwrap(), 2026).1 = 1;
    for (i, inst) in instructions.iter().enumerate().rev() {
        for j in 0..buckets_per_inst[i + 1].len() {
            let (start, count) = buckets_per_inst[i + 1][j];
            for rev in inst.reverse(start) {
                target_bucket(&mut buckets_per_inst[i], rev).1 += count;
            }
        }
    }
    println!("{}", buckets_per_inst[0][0].1);
}

fn _part2_simulating(input: String) {
    let instructions: Vec<Instruction> = input
        .lines()
        .map(|l| l.parse::<Instruction>().unwrap())
        .collect();
    let mut options = FxHashSet::default();
    options.insert(2026);
    for inst in instructions.iter().rev() {
        println!("{}", options.len());
        let mut sorted: Vec<_> = options.iter().collect();
        sorted.sort();
        println!("{:?}", sorted);
        options = options
            .into_iter()
            .flat_map(|acc| inst.reverse(acc))
            .collect();
    }
    println!("{}", options.len());
    let mut sorted: Vec<_> = options.iter().collect();
    sorted.sort();
    println!("{:?}", sorted);
}

util::aoc_main!();
