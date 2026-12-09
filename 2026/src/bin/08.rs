advent_of_code::solution!(8);

fn parse(input: &str) -> (&str, usize, usize) {
    let mut seed = None;
    let mut start = None;
    let mut length = None;

    for line in input.lines() {
        if let Some((param, value)) = line.split_once(':') {
            let value = value.trim();

            match param.trim() {
                "Seed" => seed = Some(value),
                "Password start" => start = Some(value.parse().unwrap()),
                "Password length" => length = Some(value.parse().unwrap()),
                _ => (),
            }
        }
    }

    let seed: &str = seed.expect("missing Seed");
    let start: usize = start.expect("missing Password start");
    let length: usize = length.expect("missing Password length");

    (seed, start, length)
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse(input);

    let mut password = String::from(seed);
    let mut n = 1;

    while password.len() < start + length {
        let reverse: String = password[(n - 1)..(2 * n - 1)].chars().rev().collect();

        password.push_str(&reverse);
        n += 1;
    }

    Some(password[(start - 1)..(start - 1 + length)].to_string())
}

pub fn part_two(input: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
