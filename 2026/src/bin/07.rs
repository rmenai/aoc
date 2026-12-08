use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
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

fn position(graph: &Graph, node: &str) -> Option<(u64, u64)> {
    let mut to_explore: Vec<&Instruction> = Vec::new();

    if let Some(instructions) = graph.get(node) {
        dbg!(node, &graph[node]);

        for instuction in instructions {
            match instuction {
                Instruction::Position { x, y } => return Some((*x as u64, *y as u64)),
                _ => to_explore.push(instuction),
            }
        }
    }

    for instruction in to_explore {
        match instruction {
            Instruction::Delta { dx, dy, from } => {
                if let Some(pos) = position(graph, from) {
                    return Some(((pos.0 as i32 + dx) as u64, (pos.1 as i32 + dy) as u64));
                }
            }

            Instruction::Between(a, b) => {
                if let (Some(pos_a), Some(pos_b)) = (position(graph, a), position(graph, b)) {
                    return Some(((pos_a.0 + pos_b.0) / 2, (pos_a.1 + pos_b.1) / 2));
                }
            }

            _ => unreachable!(),
        }
    }

    None
}

pub fn part_one(input: &str) -> Option<String> {
    let graph = parse(input);
    let (x, y) = position(&graph, "SHOVEL").unwrap();
    Some(format!("{x},{y}"))
}

pub fn part_two(input: &str) -> Option<String> {
    let graph = parse(input);
    None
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
