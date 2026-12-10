use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

advent_of_code::solution!(10);

const CRYSTAL: char = '#';
const _PATH: char = '.';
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
                visited[i][j] = true;

                while let Some((ni, nj, dist)) = queue.pop_front() {
                    if world[ni][nj] == SHELTER {
                        total += dist;
                        break;
                    }

                    for (di, dj) in DIRECTIONS {
                        let ni = (ni as i32 + di) as usize;
                        let nj = (nj as i32 + dj) as usize;

                        if !visited[ni][nj] && world[ni][nj] != CRYSTAL {
                            queue.push_back((ni, nj, dist + 1));
                            visited[ni][nj] = true;
                        }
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

type State = Vec<(u8, u8)>;

fn moves(world: &[Vec<char>], state: &State) -> [State; 4] {
    DIRECTIONS.map(|(di, dj)| {
        state
            .iter()
            .map(|&(i, j)| {
                let ni = (i as i32 + di) as usize;
                let nj = (j as i32 + dj) as usize;

                if world[ni][nj] != CRYSTAL {
                    (ni as u8, nj as u8)
                } else {
                    (i, j)
                }
            })
            .collect()
    })
}

fn compute_goal_state(world: &[Vec<char>], start_state: &State) -> State {
    let height = world.len();
    let width = world[0].len();

    let mut goal = Vec::with_capacity(start_state.len());

    for &(si, sj) in start_state {
        let mut queue = VecDeque::new();
        let mut visited = vec![vec![false; width]; height];

        queue.push_back((si as usize, sj as usize));
        visited[si as usize][sj as usize] = true;

        while let Some((i, j)) = queue.pop_front() {
            if world[i][j] == SHELTER {
                goal.push((i as u8, j as u8));
                break;
            }

            for (di, dj) in DIRECTIONS {
                let ni = (i as i32 + di) as usize;
                let nj = (j as i32 + dj) as usize;

                if !visited[ni][nj] && world[ni][nj] != CRYSTAL {
                    visited[ni][nj] = true;
                    queue.push_back((ni, nj));
                }
            }
        }
    }

    assert_eq!(
        goal.len(),
        start_state.len(),
        "a robot has no reachable shelter"
    );

    goal
}

fn h(state: &State, goal_state: &State) -> u64 {
    let mut max: u64 = 0;

    for (robot, shelter) in state.iter().zip(goal_state.iter()) {
        let dist = robot.0.abs_diff(shelter.0) as u64 + robot.1.abs_diff(shelter.1) as u64;
        max = max.max(dist);
    }

    max

    // let mut total: u64 = 0;
    //
    // for (robot, shelter) in state.iter().zip(goal_state.iter()) {
    //     total += robot.0.abs_diff(shelter.0) as u64 + robot.1.abs_diff(shelter.1) as u64;
    // }
    //
    // total /= state.len() as u64;
    //
    // total
}

fn broadcast(world: &[Vec<char>]) -> u64 {
    let mut distance: HashMap<State, u64> = HashMap::new();
    let mut heap: BinaryHeap<(Reverse<u64>, u64, State)> = BinaryHeap::new();

    let mut start_state: State = Vec::new();

    for (i, row) in world.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell == ROBOT {
                start_state.push((i as u8, j as u8));
            }
        }
    }

    let goal_state: State = compute_goal_state(world, &start_state);

    distance.insert(start_state.clone(), 0);
    heap.push((Reverse(h(&start_state, &goal_state)), 0, start_state));

    while let Some((Reverse(_), dist, state)) = heap.pop() {
        if dist > distance[&state] {
            continue;
        }

        if state == goal_state {
            return dist;
        }

        for next in moves(world, &state) {
            let new_dist = dist + 1;

            if !distance.contains_key(&next) || new_dist < distance[&next] {
                distance.insert(next.clone(), new_dist);
                heap.push((Reverse(new_dist + h(&next, &goal_state)), new_dist, next));
            }
        }
    }

    u64::MAX
}

pub fn part_two(input: &str) -> Option<u64> {
    let lines: Vec<&str> = input.lines().collect();

    let worlds: Vec<Vec<Vec<char>>> = lines
        .split(|s| s.is_empty())
        .filter(|chunk| !chunk.is_empty())
        .map(|chunk| chunk.iter().map(|line| line.chars().collect()).collect())
        .collect();

    Some(worlds.iter().map(|world| broadcast(world)).product())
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
        assert_eq!(result, Some(11424));
    }
}
