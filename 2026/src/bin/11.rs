use std::cmp::Ordering;
use std::str::FromStr;

advent_of_code::solution!(11);

#[derive(Debug)]
enum Operation {
    Add(i64), // acc = acc + X
    Sub(i64), // acc = X - acc
}

#[derive(Debug)]
struct Instruction {
    operation: Operation,
    condition: Option<(Ordering, i64)>,
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (left, right) = s.split_once('=').unwrap();

        let left = left.trim();
        let right = right.trim();

        if left == "acc" {
            let (left, right) = right.split_once("if").unwrap_or((right, ""));

            let left = left.trim();
            let right = right.trim();

            let condition = if right.is_empty() {
                None
            } else {
                if let Some((left, right)) = right.split_once("<")
                    && left.trim() == "acc"
                {
                    Some((Ordering::Less, right.trim().parse().unwrap()))
                } else if let Some((left, right)) = right.split_once(">")
                    && left.trim() == "acc"
                {
                    Some((Ordering::Greater, right.trim().parse().unwrap()))
                } else {
                    None
                }
            };

            let operation = if let Some((left, right)) = left.split_once("+")
                && left.trim() == "acc"
            {
                Operation::Add(right.trim().parse().unwrap())
            } else if let Some((left, right)) = left.rsplit_once("-")
                && right.trim() == "acc"
            {
                Operation::Sub(left.trim().parse().unwrap())
            } else if let Some((left, right)) = left.split_once("-")
                && left.trim() == "acc"
            {
                Operation::Sub(-right.trim().parse::<i64>().unwrap())
            } else {
                return Err(format!("could not parse the operation: {left:?}"));
            };

            Ok(Self {
                operation,
                condition,
            })
        } else {
            Err(format!("variable is something other than acc: {left:?}"))
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let program: Vec<Instruction> = input.lines().map(|line| line.parse().unwrap()).collect();

    let mut acc = 2026;

    for instruction in program {
        let verified = match instruction.condition {
            Some((Ordering::Less, num)) if acc < num => true,
            Some((Ordering::Greater, num)) if acc > num => true,
            None => true,
            _ => false,
        };

        if verified {
            match instruction.operation {
                Operation::Add(num) => acc += num,
                Operation::Sub(num) => acc = num - acc,
            }
        }
    }

    Some(acc as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
