const fn color_to_n(color: u8) -> u8 {
    match color {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Unknown color"),
    }
}

fn distance(a: u8, b: u8) -> u8 {
    (5 + b - a) % 6 + 1 // Modulo with range from 1 to n instead of 0 to n-1
}

fn part1(input: String) {
    let mut pos = 0;
    let mut dist = 0;
    for col in input.trim().bytes().map(color_to_n) {
        dist += u32::from(distance(pos, col));
        pos = col;
    }
    println!("{dist}");
}

fn part2(input: String) {
    let mut sorted = input.trim().as_bytes().to_owned();
    sorted.sort_by_key(|&c| 6 - distance(0, color_to_n(c))); // Sort first r, then v, b, g, y, o
    part1(String::from_utf8(sorted).unwrap());
}

util::aoc_main!();
