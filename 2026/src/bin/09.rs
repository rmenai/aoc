use std::collections::HashSet;

advent_of_code::solution!(9);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Tile {
    Obstacle,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '#' => Ok(Self::Obstacle),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::BelowRight),
            '7' => Ok(Self::BelowLeft),
            'L' => Ok(Self::AboveRight),
            'J' => Ok(Self::AboveLeft),
            _ => Err(()),
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mainboard: Vec<Vec<Tile>> = input
        .lines()
        .map(|line| line.chars().map(|c| c.try_into().unwrap()).collect())
        .collect();

    let height = mainboard.len();
    let width = mainboard.first().map_or(0, Vec::len);

    let mut candidates: Vec<Vec<HashSet<Tile>>> = vec![vec![HashSet::new(); width]; height];

    for i in 0..height {
        for j in 0..width {
            match mainboard[i][j] {
                Tile::Damaged => {
                    candidates[i][j].insert(Tile::Vertical);
                    candidates[i][j].insert(Tile::Horizontal);
                    candidates[i][j].insert(Tile::BelowRight);
                    candidates[i][j].insert(Tile::BelowLeft);
                    candidates[i][j].insert(Tile::AboveRight);
                    candidates[i][j].insert(Tile::AboveLeft);
                }

                tile => {
                    candidates[i][j].insert(tile);
                }
            }
        }
    }

    const DIRECTIONS: [(i32, i32); 4] = [(0, 1), (-1, 0), (0, -1), (1, 0)];

    let above: HashSet<Tile> = HashSet::from([Tile::Vertical, Tile::BelowRight, Tile::BelowLeft]);
    let bellow: HashSet<Tile> = HashSet::from([Tile::Vertical, Tile::AboveRight, Tile::AboveLeft]);
    let right: HashSet<Tile> = HashSet::from([Tile::Horizontal, Tile::BelowLeft, Tile::AboveLeft]);
    let left: HashSet<Tile> = HashSet::from([Tile::Horizontal, Tile::AboveRight, Tile::BelowRight]);

    let count = |c: &[Vec<HashSet<Tile>>]| -> usize { c.iter().flatten().map(HashSet::len).sum() };

    loop {
        let before = count(&candidates);

        for i in 0..height {
            for j in 0..width {
                for (di, dj) in DIRECTIONS {
                    let (ni, nj) = (i as i32 + di, j as i32 + dj);

                    if ni < 0 {
                        candidates[i][j].retain(|t| !bellow.contains(t));
                    } else if ni >= height as i32 {
                        candidates[i][j].retain(|t| !above.contains(t));
                    } else if nj < 0 {
                        candidates[i][j].retain(|t| !right.contains(t));
                    } else if nj >= width as i32 {
                        candidates[i][j].retain(|t| !left.contains(t));
                    } else {
                        let (ni, nj) = (ni as usize, nj as usize);

                        if candidates[i][j].len() == 1 && candidates[ni][nj].len() != 1 {
                            let tile = *candidates[i][j].iter().next().unwrap();
                            let target = &mut candidates[ni][nj];

                            match (tile, (di, dj)) {
                                (Tile::Obstacle, (1, 0)) => target.retain(|t| !bellow.contains(t)),
                                (Tile::Obstacle, (-1, 0)) => target.retain(|t| !above.contains(t)),
                                (Tile::Obstacle, (0, 1)) => target.retain(|t| !right.contains(t)),
                                (Tile::Obstacle, (0, -1)) => target.retain(|t| !left.contains(t)),

                                (Tile::Vertical, (1, 0)) => target.retain(|t| bellow.contains(t)),
                                (Tile::Vertical, (-1, 0)) => target.retain(|t| above.contains(t)),
                                (Tile::Vertical, (0, 1)) => target.retain(|t| !right.contains(t)),
                                (Tile::Vertical, (0, -1)) => target.retain(|t| !left.contains(t)),

                                (Tile::Horizontal, (1, 0)) => {
                                    target.retain(|t| !bellow.contains(t))
                                }
                                (Tile::Horizontal, (-1, 0)) => {
                                    target.retain(|t| !above.contains(t))
                                }
                                (Tile::Horizontal, (0, 1)) => target.retain(|t| right.contains(t)),
                                (Tile::Horizontal, (0, -1)) => target.retain(|t| left.contains(t)),

                                (Tile::BelowRight, (1, 0)) => target.retain(|t| bellow.contains(t)),
                                (Tile::BelowRight, (-1, 0)) => {
                                    target.retain(|t| !above.contains(t))
                                }
                                (Tile::BelowRight, (0, 1)) => target.retain(|t| right.contains(t)),
                                (Tile::BelowRight, (0, -1)) => target.retain(|t| !left.contains(t)),

                                (Tile::BelowLeft, (1, 0)) => target.retain(|t| bellow.contains(t)),
                                (Tile::BelowLeft, (-1, 0)) => target.retain(|t| !above.contains(t)),
                                (Tile::BelowLeft, (0, 1)) => target.retain(|t| !right.contains(t)),
                                (Tile::BelowLeft, (0, -1)) => target.retain(|t| left.contains(t)),

                                (Tile::AboveRight, (1, 0)) => {
                                    target.retain(|t| !bellow.contains(t))
                                }
                                (Tile::AboveRight, (-1, 0)) => target.retain(|t| above.contains(t)),
                                (Tile::AboveRight, (0, 1)) => target.retain(|t| right.contains(t)),
                                (Tile::AboveRight, (0, -1)) => target.retain(|t| !left.contains(t)),

                                (Tile::AboveLeft, (1, 0)) => target.retain(|t| !bellow.contains(t)),
                                (Tile::AboveLeft, (-1, 0)) => target.retain(|t| above.contains(t)),
                                (Tile::AboveLeft, (0, 1)) => target.retain(|t| !right.contains(t)),
                                (Tile::AboveLeft, (0, -1)) => target.retain(|t| left.contains(t)),

                                _ => (),
                            }
                        }
                    }
                }
            }
        }

        if count(&candidates) == before {
            break;
        }
    }

    let mut time = 0;

    for (i, row) in candidates.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if cell.len() == 1 {
                let tile = cell.iter().next().unwrap();

                let base = match tile {
                    Tile::Vertical => 2,
                    Tile::Horizontal => 3,
                    Tile::BelowRight => 5,
                    Tile::BelowLeft => 7,
                    Tile::AboveRight => 11,
                    Tile::AboveLeft => 13,
                    _ => 0,
                };

                let factor = (1 + i + j * 1000) as u64;

                time += base * factor;
            }
        }
    }

    Some(time)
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
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
