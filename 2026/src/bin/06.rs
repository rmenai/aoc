use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};

advent_of_code::solution!(6);

fn parse(input: &str) -> HashMap<u64, HashSet<u64>> {
    let mut graph: HashMap<u64, HashSet<u64>> = HashMap::new();

    for line in input.lines() {
        let (left, right) = line.split_once('-').unwrap();

        let u: u64 = left.parse().unwrap();

        for part in right.split(',') {
            let v: u64 = part.parse().unwrap();

            graph.entry(u).or_default().insert(v);
            graph.entry(v).or_default().insert(u);
        }
    }

    let side = graph.len().isqrt();

    assert!(side * side == graph.len());
    assert!(side % 2 == 1);

    graph
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut graph = parse(input);

    let side = graph.len().isqrt();

    for i in 0..(side / 2) {
        let edges: Vec<u64> = graph
            .iter()
            .filter(|(_, adjascent)| adjascent.len() == 2 || adjascent.len() == 3)
            .map(|(&u, _)| u)
            .collect();

        assert!(edges.len() == (side - 2 * i - 1) * 4);

        for edge in edges {
            if let Some(adjascent) = graph.remove(&edge) {
                for u in adjascent {
                    if let Some(v) = graph.get_mut(&u) {
                        v.remove(&edge);
                    }
                }
            }
        }
    }

    assert!(graph.len() == 1);

    graph.into_keys().next()
}

fn distances(graph: &HashMap<u64, HashSet<u64>>, start: u64) -> HashMap<u64, i64> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);

    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        if let Some(adjascent) = graph.get(&node) {
            for &next in adjascent {
                if let Entry::Vacant(e) = dist.entry(next) {
                    e.insert(d + 1);
                    queue.push_back(next);
                }
            }
        }
    }

    dist
}

fn solve(refs: &[(i64, i64, i64)]) -> Vec<(i64, i64)> {
    let iu = (
        refs.iter().map(|&(x, y, d)| (x + y) - d).max().unwrap(),
        refs.iter().map(|&(x, y, d)| (x + y) + d).min().unwrap(),
    );

    let iv = (
        refs.iter().map(|&(x, y, d)| (x - y) - d).max().unwrap(),
        refs.iter().map(|&(x, y, d)| (x - y) + d).min().unwrap(),
    );

    if iu.0 > iu.1 || iv.0 > iv.1 {
        return Vec::new();
    }

    let corners = [(iu.0, iv.0), (iu.0, iv.1), (iu.1, iv.0), (iu.1, iv.1)];
    let mut solutions = Vec::new();

    for (u, v) in corners {
        if (u + v) % 2 != 0 {
            continue;
        }

        let x = (u + v) / 2;
        let y = (u - v) / 2;

        let valid = refs
            .iter()
            .all(|&(px, py, d)| (x - px).abs() + (y - py).abs() == d);

        if valid && !solutions.contains(&(x, y)) {
            solutions.push((x, y));
        }
    }

    solutions
}

const A: (i64, i64) = if cfg!(test) { (11, 20) } else { (47, 30) };
const B: (i64, i64) = if cfg!(test) { (10, 22) } else { (29, 59) };
const C: (i64, i64) = if cfg!(test) { (12, 20) } else { (56, 35) };
const R: u64 = if cfg!(test) { 7 } else { 2026 };

pub fn part_two(input: &str) -> Option<String> {
    let graph = parse(input);

    let d1 = distances(&graph, 1);
    let d2 = distances(&graph, 2);
    let d3 = distances(&graph, 3);
    let dr = distances(&graph, R);

    let mut refs = vec![(A.0, A.1, d1[&R]), (B.0, B.1, d2[&R]), (C.0, C.1, d3[&R])];
    let mut solutions = solve(&refs);

    for &u in graph.keys() {
        if solutions.len() == 1 {
            break;
        }

        let sols = solve(&[(A.0, A.1, d1[&u]), (B.0, B.1, d2[&u]), (C.0, C.1, d3[&u])]);

        if sols.len() == 1 {
            let (nx, ny) = sols[0];
            let d = dr[&u];

            if solutions
                .iter()
                .any(|&(x, y)| (x - nx).abs() + (y - ny).abs() != d)
            {
                refs.push((nx, ny, d));
                solutions = solve(&refs);
            }
        }
    }

    assert!(solutions.len() == 1);

    let (x, y) = solutions[0];

    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("12,22".to_string()));
    }
}
