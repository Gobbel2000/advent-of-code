#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    Southeast,
    Southwest,
    Northeast,
    Northwest,
}

use Tile::*;

impl Tile {
    fn from_byte(byte: u8) -> Self {
        match byte {
            b'#' => Obstruction,
            b'.' => Damaged,
            b'|' => Vertical,
            b'-' => Horizontal,
            b'F' => Southeast,
            b'7' => Southwest,
            b'L' => Northeast,
            b'J' => Northwest,
            _ => panic!("Invalid field"),
        }
    }

    fn can_connect(&self, from: Dir) -> Option<bool> {
        match (self, from) {
            (Damaged, _) => None,
            (Vertical, North) | (Vertical, South) => Some(true),
            (Horizontal, East) | (Horizontal, West) => Some(true),
            (Southeast, South) | (Southeast, East) => Some(true),
            (Southwest, South) | (Southwest, West) => Some(true),
            (Northeast, North) | (Northeast, East) => Some(true),
            (Northwest, North) | (Northwest, West) => Some(true),
            _ => Some(false),
        }
    }

    fn from_connections(a: Dir, b: Dir) -> Self {
        match (a, b) {
            (East, West) | (West, East) => Horizontal,
            (North, South) | (South, North) => Vertical,
            (North, West) | (West, North) => Southeast,
            (North, East) | (East, North) => Southwest,
            (South, West) | (West, South) => Northeast,
            (East, South) | (South, East) => Northwest,
            _ => unreachable!(),
        }
    }

    fn print_time(&self) -> u64 {
        match self {
            Obstruction | Damaged => 0,
            Vertical => 2,
            Horizontal => 3,
            Southeast => 5,
            Southwest => 7,
            Northeast => 11,
            Northwest => 13,
        }
    }

    fn next_dir(&self, incoming_dir: Dir) -> Dir {
        match (self, incoming_dir) {
            (Obstruction, _) => panic!("Cannot walk over obstruction"),
            (Damaged, _) => panic!("Cannot walk over damaged tiles"),
            (Vertical, North) => North,
            (Vertical, South) => South,
            (Horizontal, East) => East,
            (Horizontal, West) => West,
            (Southeast, North) => East,
            (Southeast, West) => South,
            (Southwest, North) => West,
            (Southwest, East) => South,
            (Northeast, South) => East,
            (Northeast, West) => North,
            (Northwest, East) => North,
            (Northwest, South) => West,
            _ => panic!("Invalid incoming direction"),
        }
    }
}

impl std::fmt::Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Obstruction => '#',
            Damaged => '·',
            Vertical => '│',
            Horizontal => '─',
            Southeast => '┌',
            Southwest => '┐',
            Northeast => '└',
            Northwest => '┘',
        };
        write!(f, "{}", c)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    North,
    East,
    South,
    West,
}

use Dir::*;

impl Dir {
    fn coords(&self) -> (isize, isize) {
        match self {
            North => (0, -1),
            East => (1, 0),
            South => (0, 1),
            West => (-1, 0),
        }
    }
}

fn parse(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .map(|l| l.bytes().map(Tile::from_byte).collect())
        .collect()
}

fn deduce_damaged(field: &[Vec<Tile>], x: usize, y: usize) -> Option<Tile> {
    let mut neighbors = Vec::with_capacity(4);
    if x > 0 {
        neighbors.push((x - 1, y, East));
    }
    if y > 0 {
        neighbors.push((x, y - 1, South));
    }
    if x + 1 < field[0].len() {
        neighbors.push((x + 1, y, West));
    }
    if y + 1 < field.len() {
        neighbors.push((x, y + 1, North));
    }

    let must_connect: Vec<_> = neighbors
        .iter()
        .filter(|(x1, y1, from)| field[*y1][*x1].can_connect(*from) == Some(true))
        .collect();
    if must_connect.len() == 2 {
        return Some(Tile::from_connections(must_connect[0].2, must_connect[1].2));
    }

    let may_connect: Vec<_> = neighbors
        .iter()
        .filter(|(x1, y1, from)| field[*y1][*x1].can_connect(*from).unwrap_or(true))
        .collect();
    if may_connect.len() == 2 {
        return Some(Tile::from_connections(may_connect[0].2, may_connect[1].2));
    }

    None
}

fn field_time(field: &[Vec<Tile>]) -> u64 {
    let mut time = 0;
    for (y, row) in field.iter().enumerate() {
        for (x, t) in row.iter().enumerate() {
            time += t.print_time() * (1 + y + 1000 * x) as u64;
        }
    }
    time
}

fn deduce_required(field: &mut [Vec<Tile>]) {
    loop {
        let mut changed = false;
        for y in 0..field.len() {
            for x in 0..field[0].len() {
                if field[y][x] == Damaged
                    && let Some(deduced) = deduce_damaged(field, x, y)
                {
                    field[y][x] = deduced;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
}

fn part1(input: String) {
    let mut field = parse(&input);
    deduce_required(&mut field);
    println!("{}", field_time(&field));
}

fn print_field(field: &[Vec<Tile>]) {
    for row in field {
        for t in row {
            print!("{}", t);
        }
        println!();
    }
}

fn walk_loop(field: &[Vec<Tile>], mut x: usize, mut y: usize, max: usize) -> Option<usize> {
    // Pick arbitrary valid starting direction
    let mut cur_dir = match field[y][x] {
        Obstruction | Damaged => unreachable!(),
        Vertical => South,
        Horizontal => East,
        Southeast => North,
        Southwest => North,
        Northeast => South,
        Northwest => South,
    };
    let mut visited = vec![vec![false; field[0].len()]; field.len()];
    visited[y][x] = true;
    for length in 1..=max {
        if field[y][x] == Damaged {
            return None;
        }
        cur_dir = field[y][x].next_dir(cur_dir);
        let (dx, dy) = cur_dir.coords();
        x = x.strict_add_signed(dx);
        y = y.strict_add_signed(dy);
        if visited[y][x] {
            return Some(length);
        }
        visited[y][x] = true;
    }
    None
}

fn detect_small_loop(
    field: &[Vec<Tile>],
    total_traces: usize,
    x: usize,
    y: usize,
    new_tile: Tile,
) -> (Vec<Vec<Tile>>, Option<usize>) {
    let mut sim_field: Vec<Vec<Tile>> = field.to_vec(); // New copy to simulate new tile
    sim_field[y][x] = new_tile;
    deduce_required(&mut sim_field);
    let loop_size = walk_loop(&sim_field, x, y, total_traces / 10);
    (sim_field, loop_size)
}

fn try_for_small_loop(
    field: &[Vec<Tile>],
    total_traces: usize,
    x: usize,
    y: usize,
) -> Option<Vec<Vec<Tile>>> {
    let mut neighbors = Vec::with_capacity(4);
    if x > 0 {
        neighbors.push((x - 1, y, East));
    }
    if y > 0 {
        neighbors.push((x, y - 1, South));
    }
    if x + 1 < field[0].len() {
        neighbors.push((x + 1, y, West));
    }
    if y + 1 < field.len() {
        neighbors.push((x, y + 1, North));
    }

    let must_connect: Vec<_> = neighbors
        .iter()
        .filter(|(x1, y1, from)| field[*y1][*x1].can_connect(*from) == Some(true))
        .collect();
    let damaged_connect: Vec<_> = neighbors
        .iter()
        .filter(|(x1, y1, from)| field[*y1][*x1].can_connect(*from).is_none())
        .collect();

    if damaged_connect.len() == 2
        && let Some(conn) = must_connect.first()
    {
        // Two possibilities to connect
        let tile1 = Tile::from_connections(conn.2, damaged_connect[0].2);
        let (field1, loop1) = detect_small_loop(field, total_traces, x, y, tile1);
        let tile2 = Tile::from_connections(conn.2, damaged_connect[1].2);
        let (field2, loop2) = detect_small_loop(field, total_traces, x, y, tile2);

        // tile 1 immediately causes a small loop, so tile 2 must be correct
        if loop1.is_some() && loop2.is_none() {
            return Some(field2);
        }
        // and vice versa
        if loop2.is_some() && loop1.is_none() {
            return Some(field1);
        }
    }
    None
}

// Rule out tiles that would immediately cause a small loop
fn deduce_small_loops(mut field: Vec<Vec<Tile>>) -> Vec<Vec<Tile>> {
    let total_traces = field
        .iter()
        .flatten()
        .filter(|t| **t != Obstruction)
        .count();
    loop {
        let mut changed = false;
        for y in 0..field.len() {
            for x in 0..field[0].len() {
                if field[y][x] == Damaged
                    && let Some(new_field) = try_for_small_loop(&field, total_traces, x, y)
                {
                    field = new_field;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    field
}

fn part2(input: String) {
    let mut field = parse(&input);
    deduce_required(&mut field);
    //print_field(&field);
    field = deduce_small_loops(field);
    print_field(&field);
    let unknown = field.iter().flatten().filter(|t| **t == Damaged).count();
    println!("Unknown fields: {unknown}");
    println!("{}", field_time(&field));
}

util::aoc_main!();
