advent_of_code::solution!(3);

mod cell {
    pub const TREE: u8 = b'#';
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

    let mut count = 0;

    for i in 0..grid.len() {
        for j in 0..grid.len() {
            if grid[i][j] == cell::TREE {
                let mut k = 1;

                while (i + k) < grid.len() && (j + k) < grid.len() {
                    if grid[i + k][j + k] == cell::TREE
                        && grid[i][j + k] == cell::TREE
                        && grid[i + k][j] == cell::TREE
                    {
                        count += 1;
                    }

                    k += 1;
                }
            }
        }
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

    let mut count = 0;

    for i in 0..grid.len() {
        for j in 0..grid.len() {
            if grid[i][j] == cell::TREE {
                for di in 0..(grid.len() - i) {
                    for dj in 1..(grid.len() - j) {
                        if grid[i + di][j + dj] == cell::TREE
                            && j >= di
                            && i + dj < grid.len()
                            && i + dj + di < grid.len()
                            && j - di + dj < grid.len()
                            && grid[i + dj][j - di] == cell::TREE
                            && grid[i + dj + di][j - di + dj] == cell::TREE
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4));
    }
}
