use std::str::FromStr;

advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl FromStr for Color {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "r" => Ok(Color::Red),
            "o" => Ok(Color::Orange),
            "y" => Ok(Color::Yellow),
            "g" => Ok(Color::Green),
            "b" => Ok(Color::Blue),
            "v" => Ok(Color::Violet),
            _ => Err(()),
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let program: Vec<Color> = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_string().parse::<Color>().unwrap())
        .collect();

    let start = Color::Red as i32;
    let mut position = start;
    let mut wraps = 0;

    for next in program {
        wraps += i32::from(next as i32 <= position);
        position = next as i32;
    }

    Some((position - start + wraps * 6) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let program: Vec<Color> = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.to_string().parse::<Color>().unwrap())
        .collect();

    let min = program
        .iter()
        .map(|&c| c as u64)
        .filter(|&c| c != 0)
        .min()
        .unwrap();

    Some(6 * (program.len() - 1) as u64 + min)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(33));
    }
}
