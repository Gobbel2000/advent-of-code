use std::ops::Range;

fn parse(input: &str) -> (&str, Range<usize>) {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
    let start = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap()
        - 1; // Switch to 0-indexed
    let length: usize = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();
    (seed, start..start + length)
}

fn part1(input: String) {
    let (seed, range) = parse(&input);
    let mut word = seed.to_owned();
    let mut n = 1;
    while word.len() < range.end {
        for i in (n - 1..2 * n - 1).rev() {
            let c: char = word.as_bytes()[i].into();
            word.push(c);
        }
        n += 1;
    }
    println!("{}", &word[range]);
}

// Which round creates the character at index `idx`
fn idx_to_n(seed: &str, idx: usize) -> usize {
    if idx < seed.len() {
        return 0;
    }
    // We have:     idx + 1 = seed.len() + (N*(N + 1))/2
    // or:          0 = N^2 + N - 2*(idx + 1 - seed.len())
    // (We need idx + 1 because the calculations assume 1-indexing)
    // Solved via quadratic formula with p = 1, q = -2*(idx + 1 - seed.len())
    let q = -2.0 * (idx + 1 - seed.len()) as f64;
    let res = -0.5 + (0.25 - q).sqrt(); // The other solution would be negative
    res.ceil() as usize // Next integer round number creates this index
}

// Range of characters created by round n
fn n_to_range(seed: &str, n: usize) -> Range<usize> {
    if n == 0 {
        return 0..seed.len();
    }
    let prev_rounds = ((n - 1) * n) / 2;
    let start = seed.len() + prev_rounds;
    start..start + n
}

fn find_password(seed: &str, range: Range<usize>) -> Vec<u8> {
    let start_round = idx_to_n(seed, range.start);
    let end_round = idx_to_n(seed, range.end - 1);
    let mut word = Vec::with_capacity(range.len());
    for round in start_round..=end_round {
        if round == 0 {
            word.extend(seed[range.start..range.end.min(seed.len())].bytes());
            continue;
        }
        let round_range = n_to_range(seed, round);
        let mut origin_range = round - 1..2 * round - 1;
        if round == end_round {
            // Move start by end offset because origin range gets reversed
            origin_range.start += round_range.end - range.end;
        }
        if round == start_round {
            origin_range.end -= range.start - round_range.start;
        }
        let origin = find_password(seed, origin_range);
        word.extend(origin.iter().rev());
    }
    word
}

fn part2(input: String) {
    let (seed, mut range) = parse(&input);
    range.start += 100_000_000_000_000;
    range.end += 100_000_000_000_000;
    let result = find_password(seed, range);
    let word = String::from_utf8(result).unwrap();
    println!("{word}");
}

util::aoc_main!();
