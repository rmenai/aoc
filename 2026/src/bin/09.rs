use enumset::{EnumSet, EnumSetType};

advent_of_code::solution!(9);

#[derive(Debug, Hash, EnumSetType)]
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

fn propagate(grid: &mut [EnumSet<Tile>], width: usize, height: usize) -> bool {
    const DIRECTIONS: [(i32, i32); 4] = [(0, 1), (-1, 0), (0, -1), (1, 0)];

    let above: EnumSet<Tile> = Tile::Vertical | Tile::BelowRight | Tile::BelowLeft;
    let below: EnumSet<Tile> = Tile::Vertical | Tile::AboveRight | Tile::AboveLeft;
    let right: EnumSet<Tile> = Tile::Horizontal | Tile::BelowLeft | Tile::AboveLeft;
    let left: EnumSet<Tile> = Tile::Horizontal | Tile::AboveRight | Tile::BelowRight;

    for i in 0..height {
        grid[i * width] -= right;
        grid[i * width + (width - 1)] -= left;
    }

    for j in 0..width {
        grid[j] -= below;
        grid[(height - 1) * width + j] -= above;
    }

    if grid.iter().any(EnumSet::is_empty) {
        return false;
    }

    let mut stack: Vec<usize> = (0..grid.len()).collect();

    while let Some(idx) = stack.pop() {
        let (i, j) = (idx / width, idx % width);
        let current = grid[idx];

        for (di, dj) in DIRECTIONS {
            let (ni, nj) = (i as i32 + di, j as i32 + dj);

            if ni < 0 || ni >= height as i32 || nj < 0 || nj >= width as i32 {
                continue;
            }

            let (exit, entry) = match (di, dj) {
                (1, 0) => (above, below),
                (-1, 0) => (below, above),
                (0, 1) => (left, right),
                (0, -1) => (right, left),
                _ => unreachable!(),
            };

            let nidx = ni as usize * width + nj as usize;
            let target = &mut grid[nidx];
            let before = *target;

            if (current & exit).is_empty() {
                *target -= entry;
            } else if (current - exit).is_empty() {
                *target &= entry;
            }

            if target.is_empty() {
                return false;
            }

            if *target != before {
                stack.push(nidx);
            }
        }
    }

    true
}

fn time(grid: Vec<EnumSet<Tile>>, width: usize, _: usize) -> u64 {
    let mut time = 0;

    for (i, row) in grid.chunks(width).enumerate() {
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

    time
}

pub fn part_one(input: &str) -> Option<u64> {
    let mainboard: Vec<Vec<Tile>> = input
        .lines()
        .map(|line| line.chars().map(|c| c.try_into().unwrap()).collect())
        .collect();

    let height = mainboard.len();
    let width = mainboard.first().map_or(0, Vec::len);

    let mut board: Vec<EnumSet<Tile>> = mainboard
        .iter()
        .flatten()
        .map(|&tile| match tile {
            Tile::Damaged => EnumSet::all() - (Tile::Obstacle | Tile::Damaged),
            known => EnumSet::only(known),
        })
        .collect();

    propagate(&mut board, width, height);

    Some(time(board, width, height))
}

fn has_no_subloops(grid: &[EnumSet<Tile>], width: usize, _: usize) -> bool {
    let total = grid
        .iter()
        .enumerate()
        .filter(|(_, set)| set.iter().next().unwrap() != Tile::Obstacle)
        .count();

    let mut visited = vec![false; grid.len()];

    for start in 0..grid.len() {
        if visited[start] || grid[start].len() != 1 || grid[start].contains(Tile::Obstacle) {
            continue;
        }

        let mut curr = start;
        let mut prev = usize::MAX;
        let mut count = 0;

        loop {
            visited[curr] = true;
            count += 1;

            let tile = grid[curr].iter().next().unwrap();
            let (a, b) = match tile {
                Tile::Vertical => (curr - width, curr + width),
                Tile::Horizontal => (curr - 1, curr + 1),
                Tile::BelowRight => (curr + width, curr + 1),
                Tile::BelowLeft => (curr + width, curr - 1),
                Tile::AboveRight => (curr - width, curr + 1),
                Tile::AboveLeft => (curr - width, curr - 1),
                _ => unreachable!(),
            };

            let next = if a == prev { b } else { a };

            if next == start {
                return count == total;
            }

            if grid[next].len() != 1 {
                break;
            }

            prev = curr;
            curr = next;
        }
    }

    true
}

pub fn part_two(input: &str) -> Option<u64> {
    let mainboard: Vec<Vec<Tile>> = input
        .lines()
        .map(|line| line.chars().map(|c| c.try_into().unwrap()).collect())
        .collect();

    let height = mainboard.len();
    let width = mainboard.first().map_or(0, Vec::len);

    let board: Vec<EnumSet<Tile>> = mainboard
        .iter()
        .flatten()
        .map(|&tile| match tile {
            Tile::Damaged => EnumSet::all() - (Tile::Obstacle | Tile::Damaged),
            known => EnumSet::only(known),
        })
        .collect();

    let mut stack = vec![board];

    let solution = loop {
        let Some(mut grid) = stack.pop() else {
            break None;
        };

        if !propagate(&mut grid, width, height) || !has_no_subloops(&grid, width, height) {
            continue;
        }

        let Some((idx, _)) = grid.iter().enumerate().find(|(_, set)| set.len() > 1) else {
            break Some(grid);
        };

        for candidate in grid[idx] {
            let mut next_grid = grid.clone();
            next_grid[idx] = EnumSet::only(candidate);
            stack.push(next_grid);
        }
    };

    Some(time(solution?, width, height))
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
        assert_eq!(result, Some(2663193));
    }
}
