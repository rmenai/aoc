use regex::Regex;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    str::FromStr,
    sync::LazyLock,
};

advent_of_code::solution!(7);

#[derive(Eq, Hash, PartialEq, Debug)]
enum Instruction {
    Position { x: i32, y: i32 },
    Delta { dx: i32, dy: i32, from: String },
    Between(String, String),
}

static R_POSITION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?P<x>\d+),(?P<y>\d+)").unwrap());
static R_DELTA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?P<dx>[\+\-]\d+),(?P<dy>[\+\-]\d+) from (?P<from>\w+)").unwrap()
});
static R_BETWEEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"between (?P<a>\w+) and (?P<b>\w+)").unwrap());

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(captures) = R_POSITION.captures(s) {
            let x: i32 = captures["x"].parse().unwrap();
            let y: i32 = captures["y"].parse().unwrap();
            Ok(Self::Position { x, y })
        } else if let Some(captures) = R_DELTA.captures(s) {
            let dx: i32 = captures["dx"].parse().unwrap();
            let dy: i32 = captures["dy"].parse().unwrap();
            let from: String = captures["from"].to_string();
            Ok(Self::Delta { dx, dy, from })
        } else if let Some(captures) = R_BETWEEN.captures(s) {
            let a: String = captures["a"].to_string();
            let b: String = captures["b"].to_string();
            Ok(Self::Between(a, b))
        } else {
            Err(())
        }
    }
}

#[derive(Debug)]
struct Equation<'a> {
    vars: HashMap<&'a str, f64>,
    x: f64,
    y: f64,
}

type Graph = HashMap<String, HashSet<Instruction>>;

fn parse(input: &str) -> Graph {
    let mut graph: Graph = HashMap::new();

    for line in input.lines() {
        let (left, right) = line.split_once(" is ").unwrap();

        let location: String = left.to_string();
        let instruction: Instruction = right.parse().unwrap();

        graph.entry(location).or_default().insert(instruction);
    }

    assert!(graph.contains_key("SHOVEL"));

    graph
}

fn bfs(graph: &Graph, node: &str) -> Option<(i32, i32)> {
    let mut known: HashMap<&str, (i32, i32)> = HashMap::new();
    let mut dependents: HashMap<&str, Vec<(&str, &Instruction)>> = HashMap::new();
    let mut queue: VecDeque<&str> = VecDeque::new();

    for (node, instructions) in graph {
        for instruction in instructions {
            match instruction {
                Instruction::Position { x, y } => {
                    if known.insert(node.as_str(), (*x, *y)).is_none() {
                        queue.push_back(node.as_str());
                    }
                }

                Instruction::Delta { from, .. } => {
                    dependents
                        .entry(from.as_str())
                        .or_default()
                        .push((node.as_str(), instruction));
                }

                Instruction::Between(a, b) => {
                    dependents
                        .entry(a.as_str())
                        .or_default()
                        .push((node.as_str(), instruction));
                    dependents
                        .entry(b.as_str())
                        .or_default()
                        .push((node.as_str(), instruction));
                }
            }
        }
    }

    while let Some(known_node) = queue.pop_front() {
        if known_node == node {
            break;
        }

        let Some(waiters) = dependents.get(known_node) else {
            continue;
        };

        for &(waiting_node, instruction) in waiters {
            if known.contains_key(waiting_node) {
                continue;
            }

            let position = match instruction {
                Instruction::Delta { dx, dy, from } => {
                    known.get(from.as_str()).map(|&(x, y)| (x + *dx, y + *dy))
                }

                Instruction::Between(a, b) => {
                    match (known.get(a.as_str()), known.get(b.as_str())) {
                        (Some(&a), Some(&b)) => Some(((a.0 + b.0) / 2, (a.1 + b.1) / 2)),
                        _ => None,
                    }
                }

                Instruction::Position { .. } => unreachable!(),
            };

            if let Some(position) = position {
                known.insert(waiting_node, position);
                queue.push_back(waiting_node);
            }
        }
    }

    known.get(node).copied()
}

fn solve(graph: &Graph, target: &str) -> Option<(i32, i32)> {
    // The idea is that we can view the instructions as a system of linear equations
    // We could of course use a solver like Z3 to find the solution
    // Or we could also solve the system ourselves by either using Gauss
    // I opted to represent the problem as equations and to solve it with substitution

    let mut equations: Vec<Equation> = Vec::new();

    for (node, instructions) in graph {
        for instruction in instructions {
            let mut vars: HashMap<&str, f64> = HashMap::new();
            let (x, y);

            match instruction {
                Instruction::Position { x: nx, y: ny } => {
                    *vars.entry(node).or_insert(0.0) = 1.0;

                    (x, y) = (*nx as f64, *ny as f64);
                }

                Instruction::Delta { dx, dy, from } => {
                    *vars.entry(node).or_insert(0.0) += 1.0;
                    *vars.entry(from).or_insert(0.0) -= 1.0;

                    (x, y) = (*dx as f64, *dy as f64);
                }

                Instruction::Between(a, b) => {
                    *vars.entry(node).or_insert(0.0) += 2.0;
                    *vars.entry(a).or_insert(0.0) -= 1.0;
                    *vars.entry(b).or_insert(0.0) -= 1.0;

                    (x, y) = (0.0, 0.0);
                }
            }

            vars.retain(|_, c| c.abs() > f64::EPSILON);

            if !vars.is_empty() {
                equations.push(Equation { vars, x, y });
            }
        }
    }

    while let Some(pivot_idx) = equations
        .iter()
        .enumerate()
        .find(|(_, eq)| eq.vars.keys().any(|&v| v != target))
        .map(|(i, _)| i)
    {
        let mut pivot = equations.swap_remove(pivot_idx);

        let var = pivot
            .vars
            .iter()
            .find(|(v, _)| **v != target)
            .map(|(&v, _)| v)
            .unwrap();

        let coeff = pivot.vars.remove(var).unwrap();

        pivot.x /= coeff;
        pivot.y /= coeff;

        for c in pivot.vars.values_mut() {
            *c /= coeff;
        }

        for equation in &mut equations {
            if let Some(factor) = equation.vars.remove(var) {
                equation.x -= factor * pivot.x;
                equation.y -= factor * pivot.y;
                for (&u, &c) in &pivot.vars {
                    let entry = equation.vars.entry(u).or_insert(0.0);
                    *entry -= factor * c;
                    if entry.abs() < f64::EPSILON {
                        equation.vars.remove(u);
                    }
                }
            }
        }
    }

    // The remaining equations should only contain target
    for equation in equations {
        if let Some(&c) = equation.vars.get(target)
            && c.abs() > f64::EPSILON
        {
            return Some((
                (equation.x / c).round() as i32,
                (equation.y / c).round() as i32,
            ));
        }
    }

    None
}

pub fn part_one(input: &str) -> Option<String> {
    let graph = parse(input);
    let (x, y) = bfs(&graph, "SHOVEL").unwrap();
    Some(format!("{x},{y}"))
}

pub fn part_two(input: &str) -> Option<String> {
    let graph = parse(input);
    solve(&graph, "X").map(|(x, y)| format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
