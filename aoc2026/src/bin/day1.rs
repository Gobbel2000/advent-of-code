use rustc_hash::FxHashMap;

fn part1(input: String) {
    let mut counter = FxHashMap::default();
    for l in input.lines() {
        let n: u32 = l.parse().unwrap();
        counter.entry(n).and_modify(|e| *e += 1).or_insert(1);
    }
    let mut ids: Vec<u32> = counter.keys().copied().collect();
    ids.sort_by_key(|id| -counter[id]);
    println!("Part 1: {}", ids.iter().take(3).product::<u32>());
    println!("Part 2: {}", ids.iter().rev().take(3).product::<u32>());
}

fn part2(input: String) {
    part1(input);
}

util::aoc_main!();
