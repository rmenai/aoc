use itertools::Itertools;

advent_of_code::solution!(4);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Joker,
}

impl TryFrom<char> for Color {
    type Error = ();

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            '?' => Ok(Color::Joker),
            _ => Err(()),
        }
    }
}

fn can_print(prefix: &[Color], barcode: &[Color]) -> bool {
    if prefix.is_empty() {
        return barcode.is_empty();
    }

    (0..prefix.len()).all(|i| {
        barcode
            .iter()
            .skip(i)
            .step_by(prefix.len())
            .filter(|&&c| c != Color::Joker)
            .all_equal()
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    let barcodes: Vec<Vec<Color>> = input
        .lines()
        .map(|line| line.chars().map(|c| c.try_into().unwrap()).collect())
        .collect();

    let mut total_instructions = 0;

    for barcode in barcodes {
        for length in 1..=barcode.len() {
            if can_print(&barcode[..length], &barcode) {
                total_instructions += length as u64;
                break;
            }
        }
    }

    Some(total_instructions)
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode: Vec<Color> = input
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| c.try_into().unwrap())
        .collect();

    let mut total_instructions = 0;

    for length in 1..=barcode.len() {
        if can_print(&barcode[..length], &barcode) {
            total_instructions += length as u64;
            break;
        }
    }

    Some(total_instructions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(29));
    }
}
