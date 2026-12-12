use std::cmp::Ordering;
use std::collections::{HashSet, VecDeque};
use std::hash::Hash;
use std::ops::RangeInclusive;
use std::str::FromStr;

advent_of_code::solution!(11);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Operation {
    Add(i128), // acc = acc + X
    Sub(i128), // acc = X - acc
}

#[derive(Debug)]
struct Instruction {
    operation: Operation,
    condition: Option<(Ordering, i128)>,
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
                Operation::Sub(-right.trim().parse::<i128>().unwrap())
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

fn intersect(r1: &RangeInclusive<i128>, r2: &RangeInclusive<i128>) -> Option<RangeInclusive<i128>> {
    let start = (*r1.start()).max(*r2.start());
    let end = (*r1.end()).min(*r2.end());

    if start <= end {
        Some(start..=end)
    } else {
        None
    }
}

fn difference(
    r1: &RangeInclusive<i128>,
    r2: &RangeInclusive<i128>,
) -> Option<RangeInclusive<i128>> {
    if r1.is_empty() {
        return None;
    }

    let (&s1, &e1) = (r1.start(), r1.end());
    let (&s2, &e2) = (r2.start(), r2.end());

    if r2.is_empty() || e2 < s1 || s2 > e1 {
        return Some(s1..=e1);
    }

    match (s2 <= s1, e2 >= e1) {
        (true, true) => None,
        (false, false) => None, // Not an interval
        (true, false) => Some((e2 + 1)..=e1),
        (false, true) => Some(s1..=(s2 - 1)),
    }
}

fn apply(range: &RangeInclusive<i128>, op: Operation) -> RangeInclusive<i128> {
    let (s, e) = (*range.start(), *range.end());

    match op {
        Operation::Add(a) => (s + a)..=(e + a),
        Operation::Sub(a) => (a - e)..=(a - s),
    }
}

fn merge(mut ranges: Vec<RangeInclusive<i128>>) -> Vec<RangeInclusive<i128>> {
    ranges.sort_unstable_by_key(|r| *r.start());

    let mut merged: Vec<RangeInclusive<i128>> = Vec::new();

    for range in ranges {
        if let Some(last) = merged.last_mut()
            && *range.start() <= last.end().saturating_add(1)
        {
            let new_end = (*last.end()).max(*range.end());
            *last = *last.start()..=new_end;
            continue;
        }
        merged.push(range);
    }

    merged
}

fn compose(t: Operation, u: Operation) -> Operation {
    match (t, u) {
        (Operation::Add(a), Operation::Add(b)) => Operation::Add(a + b),
        (Operation::Add(a), Operation::Sub(b)) => Operation::Sub(b - a),
        (Operation::Sub(a), Operation::Add(b)) => Operation::Sub(a + b),
        (Operation::Sub(a), Operation::Sub(b)) => Operation::Add(b - a),
    }
}

fn conjugate(t: Operation, op: Operation) -> Operation {
    match (t, op) {
        (Operation::Add(_), Operation::Add(b)) => Operation::Add(b),
        (Operation::Add(a), Operation::Sub(b)) => Operation::Sub(b - 2 * a),
        (Operation::Sub(_), Operation::Add(b)) => Operation::Add(-b),
        (Operation::Sub(a), Operation::Sub(b)) => Operation::Sub(2 * a - b),
    }
}

fn inverse(op: Operation) -> Operation {
    match op {
        Operation::Add(a) => Operation::Add(-a),
        Operation::Sub(a) => Operation::Sub(a),
    }
}

#[allow(dead_code)]
fn values(program: &[Instruction]) -> HashSet<(Operation, RangeInclusive<i128>)> {
    let mut queue: VecDeque<(Operation, RangeInclusive<i128>, usize)> = VecDeque::new();
    let mut result: HashSet<(Operation, RangeInclusive<i128>)> = HashSet::new();

    let initial = (i64::MIN as i128)..=(i64::MAX as i128);

    queue.push_front((Operation::Add(0), initial, 0));

    while let Some((current_op, range, line)) = queue.pop_front() {
        if line == program.len() {
            result.insert((current_op, range));
            dbg!(result.len());
            continue;
        }

        let next_op = match (&current_op, &program[line].operation) {
            (Operation::Add(a), Operation::Add(b)) => Operation::Add(a + b),
            (Operation::Add(a), Operation::Sub(b)) => Operation::Sub(b - a),
            (Operation::Sub(a), Operation::Add(b)) => Operation::Sub(a + b),
            (Operation::Sub(a), Operation::Sub(b)) => Operation::Add(b - a),
        };

        let if_range = match (&current_op, &program[line].condition) {
            (Operation::Add(a), Some((Ordering::Greater, c))) => (c - a + 1)..=(i64::MAX as i128),
            (Operation::Add(a), Some((Ordering::Less, c))) => (i64::MIN as i128)..=(c - a - 1),
            (Operation::Sub(a), Some((Ordering::Greater, c))) => (i64::MIN as i128)..=(a - c - 1),
            (Operation::Sub(a), Some((Ordering::Less, c))) => (a - c + 1)..=(i64::MAX as i128),
            (_, Some((Ordering::Equal, _))) => unreachable!(),
            (_, None) => range.clone(),
        };

        match (intersect(&range, &if_range), difference(&range, &if_range)) {
            (None, Some(_)) => queue.push_front((current_op, range, line + 1)),
            (Some(inter), None) => queue.push_front((next_op, inter, line + 1)),

            (Some(inter), Some(diff)) => {
                queue.push_front((current_op, diff, line + 1));
                queue.push_front((next_op, inter, line + 1));
            }

            (None, None) => unreachable!(),
        }
    }

    result
}

#[allow(dead_code)]
fn reduce(program: &[Instruction]) -> Vec<Instruction> {
    let mut transform = Operation::Add(0);
    let mut result = Vec::new();

    // Reduce the program to the number of if statements it contains
    for instruction in program {
        let Some((ord, c)) = instruction.condition else {
            transform = compose(transform, instruction.operation);
            continue;
        };

        let condition = match transform {
            Operation::Add(a) => Some((ord, c - a)),
            Operation::Sub(a) => Some((ord.reverse(), a - c)),
        };

        let operation = conjugate(transform, instruction.operation);

        result.push(Instruction {
            operation,
            condition,
        });
    }

    if transform != Operation::Add(0) {
        result.push(Instruction {
            operation: transform,
            condition: None,
        });
    }

    result
}

#[allow(dead_code)]
fn eliminate(program: &[Instruction], initial: RangeInclusive<i128>) -> Vec<Instruction> {
    let mut reachable = Vec::from([initial]);
    let mut result = Vec::new();

    // Elimiate dead code by removing unreachable if statements
    for instruction in program {
        let Some((ord, c)) = instruction.condition else {
            let next = reachable
                .iter()
                .map(|r| apply(r, instruction.operation))
                .collect();

            reachable = merge(next);

            result.push(Instruction {
                operation: instruction.operation,
                condition: None,
            });

            continue;
        };

        let if_range = match (ord, c) {
            (Ordering::Greater, c) => (c + 1)..=i128::MAX,
            (Ordering::Less, c) => i128::MIN..=(c - 1),
            (Ordering::Equal, _) => unreachable!(),
        };

        let mut matched = Vec::new();
        let mut unmatched = Vec::new();

        for range in &reachable {
            if let Some(inter) = intersect(range, &if_range) {
                matched.push(inter);
            }

            if let Some(diff) = difference(range, &if_range) {
                unmatched.push(diff);
            }
        }

        if matched.is_empty() {
            continue;
        }

        let mut next: Vec<_> = matched
            .iter()
            .map(|r| apply(r, instruction.operation))
            .collect();

        if unmatched.is_empty() {
            reachable = merge(next);

            result.push(Instruction {
                operation: instruction.operation,
                condition: None,
            });
        } else {
            next.extend(unmatched);
            reachable = merge(next);

            result.push(Instruction {
                operation: instruction.operation,
                condition: Some((ord, c)),
            });
        }
    }

    result
}

#[allow(dead_code)]
fn reachable(program: &[Instruction], initial: RangeInclusive<i128>) -> Vec<RangeInclusive<i128>> {
    let mut result = vec![initial];

    for instruction in program {
        let mut next = Vec::new();

        for range in result {
            let if_range = match instruction.condition {
                Some((Ordering::Greater, c)) => (c + 1)..=i128::MAX,
                Some((Ordering::Less, c)) => i128::MIN..=(c - 1),
                Some((Ordering::Equal, _)) => unreachable!(),
                None => range.clone(),
            };

            if let Some(inter) = intersect(&range, &if_range) {
                next.push(apply(&inter, instruction.operation));
            }

            if let Some(diff) = difference(&range, &if_range) {
                next.push(diff);
            }
        }

        result = merge(next);
    }

    result
}

fn preimage(program: &[Instruction], end: RangeInclusive<i128>) -> Vec<RangeInclusive<i128>> {
    let mut result: Vec<RangeInclusive<i128>> = vec![end];

    for instruction in program.iter().rev() {
        let mut next = Vec::new();

        let inv = inverse(instruction.operation);

        for range in result {
            let Some((ord, c)) = instruction.condition else {
                next.push(apply(&range, inv));
                continue;
            };

            let if_range = match ord {
                Ordering::Greater => (c + 1)..=i128::MAX,
                Ordering::Less => i128::MIN..=(c - 1),
                Ordering::Equal => unreachable!(),
            };

            if let Some(diff) = difference(&range, &if_range) {
                next.push(diff);
            }

            if let Some(inter) = intersect(&apply(&range, inv), &if_range) {
                next.push(inter);
            }
        }

        result = merge(next);
    }

    result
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
    let program: Vec<Instruction> = input.lines().map(|line| line.parse().unwrap()).collect();
    let inputs = preimage(&program, 2026..=2026);
    let count: i128 = inputs.iter().map(|r| r.end() - r.start() + 1).sum();

    Some(count as u64)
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
        assert_eq!(result, Some(40));
    }
}
