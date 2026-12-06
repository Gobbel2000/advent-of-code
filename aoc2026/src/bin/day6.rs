use std::collections::VecDeque;

fn add_edge(graph: &mut Vec<Vec<usize>>, u: usize, v: usize) {
    let highest = u.max(v);
    if highest >= graph.len() {
        graph.resize(highest + 1, vec![]);
    }
    if !graph[u].contains(&v) {
        graph[u].push(v);
    }
    if !graph[v].contains(&u) {
        graph[v].push(u);
    }
}

fn parse(input: &str) -> Vec<Vec<usize>> {
    let mut graph = Vec::new();
    for l in input.lines() {
        let (u, conns) = l.split_once('-').unwrap();
        let u: usize = u.parse().unwrap();
        for v in conns.split(',').map(|s| s.parse::<usize>().unwrap()) {
            add_edge(&mut graph, u, v);
        }
    }
    graph
}

fn spanning_tree(graph: &[Vec<usize>], start: usize) -> Vec<u32> {
    let mut visited = vec![false; graph.len()];
    let mut dist = vec![u32::MAX; graph.len()];
    dist[start] = 0;

    let mut frontier = VecDeque::from([start]);
    while let Some(u) = frontier.pop_front() {
        for &v in &graph[u] {
            if !visited[v] {
                visited[v] = true;
                frontier.push_back(v);
                dist[v] = dist[u] + 1;
            }
        }
    }
    dist
}

fn part1(input: String) {
    let graph = parse(&input);
    let corners: Vec<usize> = graph
        .iter()
        .enumerate()
        .filter(|(_, adj)| adj.len() == 2)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(corners.len(), 4);
    let trees: Vec<Vec<u32>> = corners.iter().map(|c| spanning_tree(&graph, *c)).collect();
    let center = (0..graph.len())
        .filter(|&u| !graph[u].is_empty()) // Ignore IDs that aren't part of the grid
        .max_by_key(|&u| trees.iter().map(|tree| tree[u]).min())
        .unwrap();
    println!("{center}");
}

const COORDS1: (i32, i32) = (47, 30);
const COORDS2: (i32, i32) = (29, 59);
const COORDS3: (i32, i32) = (56, 35);

fn part2(input: String) {
    let graph = parse(&input);
    let dist = spanning_tree(&graph, 2026);
    for x in 0..=(dist[1] as i32) {
        let y = dist[1] as i32 - x;
        for (dirx, diry) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            // All coordinates with the correct distance from node 1
            let point = (COORDS1.0 + dirx * x, COORDS1.1 + diry * y);
            // Check if distances to nodes 2 and 3 are correct for this point
            if point.0.abs_diff(COORDS2.0) + point.1.abs_diff(COORDS2.1) == dist[2]
                && point.0.abs_diff(COORDS3.0) + point.1.abs_diff(COORDS3.1) == dist[3]
            {
                // This gives multiple results, only one of them is correct
                println!("{},{}", point.0, point.1);
            }
        }
    }
}

util::aoc_main!();
