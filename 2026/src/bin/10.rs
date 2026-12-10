use std::collections::VecDeque;

advent_of_code::solution!(10);

const CRYSTAL: char = '#';
const PATH: char = '.';
const ROBOT: char = '@';
const SHELTER: char = 'S';

const DIRECTIONS: [(i32, i32); 4] = [(0, 1), (-1, 0), (0, -1), (1, 0)];

fn bfs(world: &[Vec<char>]) -> u64 {
    let height = world.len();
    let width = world.first().unwrap().len();

    let mut total = 0;

    for i in 0..height {
        for j in 0..width {
            if world[i][j] == ROBOT {
                let mut queue: VecDeque<(usize, usize, u64)> = VecDeque::new();
                let mut visited: Vec<Vec<bool>> = vec![vec![false; width]; height];

                queue.push_back((i, j, 0));

                while let Some((ni, nj, dist)) = queue.pop_front() {
                    if visited[ni][nj] || world[ni][nj] == CRYSTAL {
                        continue;
                    }

                    if world[ni][nj] == SHELTER {
                        total += dist;
                        break;
                    }

                    visited[ni][nj] = true;

                    for (di, dj) in DIRECTIONS {
                        queue.push_back((
                            (ni as i32 + di) as usize,
                            (nj as i32 + dj) as usize,
                            dist + 1,
                        ));
                    }
                }
            }
        }
    }

    total
}

pub fn part_one(input: &str) -> Option<u64> {
    let lines: Vec<&str> = input.lines().collect();

    let worlds: Vec<Vec<Vec<char>>> = lines
        .split(|s| s.is_empty())
        .filter(|chunk| !chunk.is_empty())
        .map(|chunk| chunk.iter().map(|line| line.chars().collect()).collect())
        .collect();

    Some(worlds.iter().map(|world| bfs(world)).product())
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
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
