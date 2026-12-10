use std::cmp::Reverse;
use std::collections::VecDeque;

use priority_queue::PriorityQueue;
use rustc_hash::FxHashMap;

#[derive(Debug, Clone, Default)]
struct Region {
    field: Vec<Vec<bool>>,
    robots: Vec<(u8, u8)>,
    shelters: Vec<(u8, u8)>,
}

impl Region {
    fn total_shelter_distance(&self) -> u32 {
        self.robots
            .iter()
            .zip(&self.shelters)
            .map(|(r, s)| self.distance(*r, *s))
            .sum()
    }

    fn distance(&self, start: (u8, u8), end: (u8, u8)) -> u32 {
        let mut frontier = VecDeque::from([start]);
        let mut dist = vec![vec![u32::MAX; self.field[0].len()]; self.field.len()];
        dist[start.1 as usize][start.0 as usize] = 0;
        let mut visited = vec![vec![false; self.field[0].len()]; self.field.len()];
        visited[start.1 as usize][start.0 as usize] = true;
        while let Some(p) = frontier.pop_front() {
            for adj in self.neighbors(p) {
                if !visited[adj.1 as usize][adj.0 as usize] {
                    if adj == end {
                        return dist[p.1 as usize][p.0 as usize] + 1;
                    }
                    frontier.push_back(adj);
                    dist[adj.1 as usize][adj.0 as usize] = dist[p.1 as usize][p.0 as usize] + 1;
                    visited[adj.1 as usize][adj.0 as usize] = true;
                }
            }
        }
        dist[end.1 as usize][end.0 as usize]
    }

    fn neighbors(&self, p: (u8, u8)) -> Vec<(u8, u8)> {
        [(-1, 0), (0, -1), (1, 0), (0, 1)]
            .into_iter()
            .map(|(dx, dy)| (p.0.strict_add_signed(dx), p.1.strict_add_signed(dy)))
            .filter(|&(x, y)| self.field[y as usize][x as usize])
            .collect()
    }

    fn combined_distances_astar(&self) -> u32 {
        let mut dist: FxHashMap<Vec<(u8, u8)>, u32> = FxHashMap::default();
        dist.insert(self.robots.clone(), 0);
        let mut queue = PriorityQueue::new();
        queue.push(self.robots.clone(), Reverse(self.heuristic(&self.robots)));
        while let Some((state, _p)) = queue.pop() {
            if state == self.shelters {
                return dist[&state];
            }
            for adj in self.combined_neighbors(&state) {
                let new_dist = dist[&state] + 1;
                if new_dist < dist.get(&adj).copied().unwrap_or(u32::MAX) {
                    queue.push(adj.clone(), Reverse(new_dist + self.heuristic(&adj)));
                    dist.insert(adj.clone(), new_dist);
                }
            }
        }
        u32::MAX
    }

    // A* heuristic function, maximum manhattan distance of any robot
    fn heuristic(&self, state: &[(u8, u8)]) -> u32 {
        state
            .iter()
            .zip(&self.shelters)
            .map(|(robot, shelter)| {
                (robot.0.abs_diff(shelter.0) + robot.1.abs_diff(shelter.1)) as u32
            })
            .max()
            .unwrap()
    }

    // Moving all robots at once, provided at least one of them changes position
    fn combined_neighbors(&self, state: &[(u8, u8)]) -> Vec<Vec<(u8, u8)>> {
        [(-1, 0), (0, -1), (1, 0), (0, 1)]
            .into_iter()
            .filter(|&(dx, dy)| {
                state.iter().any(|&(x, y)| {
                    self.field[y.strict_add_signed(dy) as usize][x.strict_add_signed(dx) as usize]
                })
            })
            .map(|(dx, dy)| {
                state
                    .iter()
                    .map(|&(x, y)| {
                        let new_pos = (x.strict_add_signed(dx), y.strict_add_signed(dy));
                        if self.field[new_pos.1 as usize][new_pos.0 as usize] {
                            new_pos
                        } else {
                            (x, y)
                        }
                    })
                    .collect()
            })
            .collect()
    }
}

fn parse(input: &str) -> Vec<Region> {
    let mut regions = Vec::new();
    let mut reg = Region::default();
    let mut y = 0;
    for l in input.lines() {
        if l.is_empty() {
            regions.push(reg);
            reg = Region::default();
            y = 0;
            continue;
        }
        reg.field.push(l.chars().map(|c| c != '#').collect());
        for (x, c) in l.chars().enumerate() {
            match c {
                '@' => reg.robots.push((x as u8, y)),
                'S' => reg.shelters.push((x as u8, y)),
                _ => {}
            }
        }
        y += 1;
    }
    regions.push(reg);
    regions
}

fn part1(input: String) {
    let regions = parse(&input);
    let result: u64 = regions
        .iter()
        .map(|r| dbg!(r.total_shelter_distance()) as u64)
        .product();
    println!("{result}");
}

fn part2(input: String) {
    let regions = parse(&input);
    let result: u64 = regions
        .iter()
        .map(|r| dbg!(r.combined_distances_astar()) as u64)
        .product();
    println!("{result}");
}

util::aoc_main!();
