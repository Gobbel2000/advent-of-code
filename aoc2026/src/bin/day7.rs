use euclid::default::{Point2D, Vector2D};
use rustc_hash::FxHashMap;

enum Descr {
    Pos(Point2D<i32>),
    Relative(Vector2D<i32>, String),
    Between(String, String),
}

fn parse(input: &str) -> FxHashMap<String, Descr> {
    let mut map = FxHashMap::default();
    for l in input.lines() {
        let (id, loc) = l.split_once(" is ").unwrap();
        let id = id.to_string();
        if let Some(coords) = loc.strip_prefix("at ") {
            let (x, y) = coords.split_once(',').unwrap();
            map.insert(
                id,
                Descr::Pos(Point2D::new(x.parse().unwrap(), y.parse().unwrap())),
            );
        } else if let Some(spanning) = loc.strip_prefix("between ") {
            let (a, b) = spanning.split_once(" and ").unwrap();
            map.insert(id, Descr::Between(a.to_string(), b.to_string()));
        } else {
            let (rel, from) = loc.split_once(" from ").unwrap();
            let (x, y) = rel.split_once(',').unwrap();
            map.insert(
                id,
                Descr::Relative(
                    Vector2D::new(x.parse().unwrap(), y.parse().unwrap()),
                    from.to_string(),
                ),
            );
        }
    }
    map
}

fn find_coords(id: &str, map: &FxHashMap<String, Descr>) -> Point2D<i32> {
    match &map[id] {
        Descr::Pos(coords) => *coords,
        Descr::Relative(vect, from) => find_coords(from, map) + *vect,
        Descr::Between(a, b) => {
            let coords_a = find_coords(a, map);
            let coords_b = find_coords(b, map);
            (coords_b + coords_a.to_vector()) / 2
        }
    }
}

fn part1(input: String) {
    let instructions = parse(&input);
    let shovel = find_coords("SHOVEL", &instructions);
    println!("{},{}", shovel.x, shovel.y);
}

fn part2(_input: String) {
    /*
    import numpy as np
    import re
    from sage.all import *

    with open("day7.txt") as f:
        content = f.read()

    ids = list(set(re.findall("[A-Z]+", content)))
    ids.sort()
    idx_of = {id: idx for idx, id in enumerate(ids)}

    lines = content.splitlines()

    A = np.zeros((len(lines), len(idx_of)))
    bx = np.zeros(len(lines))
    by = np.zeros(len(lines))

    for i, l in enumerate(lines):
        id, desc = l.split(" is ", 1)
        if desc.startswith("at "):
            xs, ys = desc[3:].split(",", 1)
            A[i][idx_of[id]] = 1
            bx[i] = float(xs)
            by[i] = float(ys)
        elif desc.startswith("between "):
            a, b = desc[8:].split(" and ", 1)
            A[i][idx_of[id]] = 2
            A[i][idx_of[a]] = -1
            A[i][idx_of[b]] = -1
        else:
            coords, other = desc.split(" from ", 1)
            xs, ys = coords.split(",", 1)
            A[i][idx_of[id]] = 1
            A[i][idx_of[other]] = -1
            bx[i] = float(xs)
            by[i] = float(ys)

    A = matrix(ZZ, A)
    bx = matrix(ZZ, bx[:, None])
    by = matrix(ZZ, by[:, None])

    solx = A.solve_right(bx)
    soly = A.solve_right(by)

    print(f"{solx[idx_of['X']][0]},{soly[idx_of['X']][0]}")
    */
}

util::aoc_main!();
