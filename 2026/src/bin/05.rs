use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

use itertools::Itertools;

advent_of_code::solution!(5);

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap();

        if inner == "oct" {
            return Ok(Self::Octal);
        }

        if inner == "bksp" {
            return Ok(Self::Backspace);
        }

        if let Some(n) = inner.strip_prefix('*') {
            let n = n.parse().map_err(|e| format!("{s}: {e}"))?;
            return Ok(Self::Multiply(n));
        }

        if let Some(n) = inner.strip_prefix('/') {
            let n = n.parse().map_err(|e| format!("{s}: {e}"))?;
            return Ok(Self::Divide(n));
        }

        if let Some((a, b)) = inner.split_once("->") {
            let a = a.parse().map_err(|e| format!("{s}: {e}"))?;
            let b = b.parse().map_err(|e| format!("{s}: {e}"))?;
            return Ok(Self::Replace(a, b));
        }

        let n = inner.parse().map_err(|e| format!("{s}: {e}"))?;
        Ok(Self::Append(n))
    }
}

fn replace_digit(mut n: u64, from: u64, to: u64) -> u64 {
    if n == 0 {
        return if from == 0 { to } else { 0 };
    }

    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        let digit = n % 10;
        let new_digit = if digit == from { to } else { digit };

        result += new_digit * place;
        place *= 10;
        n /= 10;
    }

    result
}

fn octal(mut n: u64) -> u64 {
    let mut result = 0;
    let mut place = 1;

    while n > 0 {
        let oct_digit = n % 8;
        result += oct_digit * place;
        place *= 10;
        n /= 8;
    }

    result
}

fn apply(mut display: u64, press: &Button) -> u64 {
    match press {
        Button::Append(n) => display = display * 10 + n,
        Button::Multiply(n) => display *= n,
        Button::Divide(n) => display /= n,
        Button::Replace(a, b) => display = replace_digit(display, *a, *b),
        Button::Octal => display = octal(display),
        Button::Backspace => display /= 10,
    }

    display
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons: Vec<Button> = input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap();

    let mut numbers: HashSet<u64> = HashSet::new();

    for perm in (0..3).map(|_| buttons.iter()).multi_cartesian_product() {
        let mut display = 0;

        for press in perm {
            display = apply(display, press);
            numbers.insert(display);
        }
    }

    Some(numbers.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons: Vec<Button> = input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .unwrap();

    let mut numbers: HashSet<u64> = HashSet::new();
    let mut queue: VecDeque<(u64, &Button)> = VecDeque::new();

    queue.push_back((0, &Button::Backspace));

    while let Some((mut display, press)) = queue.pop_front() {
        display = apply(display, press);

        if display <= 9999 && numbers.insert(display) {
            for button in &buttons {
                queue.push_back((display, button));
            }
        }
    }

    Some(numbers.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
