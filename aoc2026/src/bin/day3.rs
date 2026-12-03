// Returns the full grid for fast queries and an ordered list of trees
fn parse(input: &str) -> (Vec<Vec<bool>>, Vec<(usize, usize)>) {
    let mut trees = Vec::new();
    let mut forest = Vec::new();
    for (y, line) in input.lines().enumerate() {
        let mut row = Vec::new();
        for (x, b) in line.bytes().enumerate() {
            row.push(b == b'#');
            if b == b'#' {
                trees.push((x, y));
            }
        }
        forest.push(row);
    }
    (forest, trees)
}

fn part1(input: String) {
    let (forest, trees) = parse(&input);
    let mut squares = 0;
    let height = forest.len();
    for (i, &(x1, y1)) in trees.iter().enumerate() {
        // Go over all tree pairs in one row
        for &(x2, _) in trees.iter().skip(i + 1).take_while(|(_, y)| *y == y1) {
            let sides = x2 - x1;
            let y2 = y1 + sides;
            if y2 < height && forest[y2][x1] && forest[y2][x2] {
                squares += 1;
            }
        }
    }
    println!("{squares}");
}

fn part2(input: String) {
    let (forest, trees) = parse(&input);
    let mut squares = 0;
    let height = forest.len();

    for (i, &(x1, y1)) in trees.iter().enumerate() {
        for &(x2, y2) in trees.iter().skip(i + 1) {
            // Select second trees only in bottom-right quadrant of first tree
            if x2 > x1 && y2 >= y1 {
                let d1 = x2 - x1;
                let d2 = y2 - y1;
                if y2 + d1 < height
                    && x1 >= d2     // Bound checks
                    && forest[y2 + d1][x2 - d2]
                    && forest[y1 + d1][x1 - d2]
                {
                    squares += 1;
                }
            }
        }
    }
    println!("{squares}");
}

util::aoc_main!();
