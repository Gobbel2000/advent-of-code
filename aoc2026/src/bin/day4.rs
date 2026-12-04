fn min_instructions(code: &str) -> usize {
    'next_length: for n in 1..code.len() {
        let mut instructs = vec![b'?'; n];
        for (i, required) in code.as_bytes().iter().enumerate() {
            if *required != b'?' {
                if instructs[i % n] == b'?' {
                    instructs[i % n] = *required;
                } else if instructs[i % n] != *required {
                    continue 'next_length;
                }
            }
        }
        return n;
    }
    code.len()
}

fn part1(input: String) {
    let sum = input.lines().map(min_instructions).sum::<usize>();
    println!("{sum}");
}

fn part2(mut input: String) {
    input.retain(|c| c != '\n');
    println!("{}", min_instructions(&input));
}

util::aoc_main!();
