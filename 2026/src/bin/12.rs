use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
    hash::Hash,
};

use itertools::Itertools;

advent_of_code::solution!(12, 1);

type Position = (i64, i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Wall {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug)]
struct Room {
    size: usize,
    doors: HashSet<Position>,
    adj: HashMap<Position, HashMap<Position, u64>>,
}

#[derive(Debug)]
struct Layout {
    mundane: Vec<Vec<char>>,
    recursive: Vec<Vec<char>>,
}

impl Room {
    pub fn doors_at(&self, wall: Wall) -> HashSet<&Position> {
        let side = (self.size as i64 - 1) / 2;

        self.doors
            .iter()
            .filter(move |&&(x, y)| match wall {
                Wall::Up => y == -side,
                Wall::Down => y == side,
                Wall::Left => x == -side,
                Wall::Right => x == side,
            })
            .collect()
    }
}

fn parse(input: &str) -> HashMap<char, Layout> {
    let mut layouts: HashMap<char, Layout> = HashMap::new();

    for room in input.split("\n\n\n") {
        let parts: Vec<&str> = room.splitn(3, "\n\n").collect();

        let name: char = parts[0].chars().nth(6).unwrap();

        let recursive: Vec<Vec<char>> = parts[1]
            .lines()
            .map(|line| line.chars().collect())
            .collect();

        let mundane: Vec<Vec<char>> = parts[2]
            .lines()
            .map(|line| line.chars().collect())
            .collect();

        layouts.insert(name, Layout { mundane, recursive });
    }

    layouts
}

pub fn part_one(input: &str) -> Option<u64> {
    let layouts: HashMap<char, Layout> = parse(input);
    let mut rooms: HashMap<char, Room> = HashMap::new();

    {
        let doors = HashSet::from([(0, 0)]);
        let adj = HashMap::from([((0, 0), HashMap::from([((0, 0), 0)]))]);

        rooms.insert(
            '.',
            Room {
                size: 1,
                doors,
                adj,
            },
        );

        rooms.insert(
            '#',
            Room {
                size: 1,
                doors: HashSet::new(),
                adj: HashMap::new(),
            },
        );
    }

    for (name, layout) in &layouts {
        let room: Room = process(&rooms, &layout.mundane);
        rooms.insert(*name, room);
    }

    for _ in 0..8 {
        let mut generated: HashMap<char, Room> = HashMap::new();

        for (name, layout) in &layouts {
            let room: Room = process(&rooms, &layout.recursive);
            generated.insert(*name, room);
        }

        rooms = generated;
    }

    let t: Room = process(&rooms, &layouts[&'T'].recursive);

    let left = t.doors_at(Wall::Left);
    let right = t.doors_at(Wall::Right);

    left.iter()
        .filter_map(|&a| t.adj.get(a))
        .flat_map(|edges| right.iter().filter_map(move |&b| edges.get(b)))
        .copied()
        .min()
}

fn absolute(relative: Position, delta: (i64, i64), size: usize) -> Position {
    (
        delta.0 * size as i64 + relative.0,
        delta.1 * size as i64 + relative.1,
    )
}

fn process(rooms: &HashMap<char, Room>, grid: &[Vec<char>]) -> Room {
    let side = (grid.len() as i64 - 1) / 2;
    let size = rooms[&grid[0][0]].size;

    let mut corridors: HashMap<Position, HashMap<Position, u64>> = HashMap::new();
    let mut outside_doors: HashSet<Position> = HashSet::new();

    // We add corridors (a path with weight 0) between adjascent rooms
    // We also add the doors that lead to outside
    for x in -side..=side {
        for y in -side..=side {
            let (i, j) = ((y + side) as usize, (x + side) as usize);

            for wall in [Wall::Up, Wall::Down, Wall::Left, Wall::Right] {
                let (dx, dy) = match wall {
                    Wall::Up => (0, -1),
                    Wall::Down => (0, 1),
                    Wall::Left => (-1, 0),
                    Wall::Right => (1, 0),
                };

                let opp = match wall {
                    Wall::Up => Wall::Down,
                    Wall::Down => Wall::Up,
                    Wall::Left => Wall::Right,
                    Wall::Right => Wall::Left,
                };

                let (di, dj) = (dy, dx);
                let (ni, nj) = ((i as i64 + di) as usize, (j as i64 + dj) as usize);

                let doors: HashSet<&Position> = rooms[&grid[i][j]].doors_at(wall);
                let mut next_doors: HashSet<Position> = HashSet::new();

                if let Some(name) = grid.get(ni).and_then(|row| row.get(nj)) {
                    next_doors.extend(
                        rooms[name]
                            .doors_at(opp)
                            .into_iter()
                            .map(|&d| absolute(d, (x + dx, y + dy), size)),
                    );
                } else {
                    outside_doors.extend(doors.iter().map(|&pos| absolute(*pos, (x, y), size)));
                }

                for door in doors {
                    let a = absolute(*door, (x, y), size);
                    let b = (a.0 + dx, a.1 + dy);

                    if next_doors.contains(&b) {
                        corridors.entry(a).or_default().insert(b, 1);
                        corridors.entry(b).or_default().insert(a, 1);
                    }
                }
            }
        }
    }

    // For the corridor doors, we add their path inside the room
    for x in -side..=side {
        for y in -side..=side {
            let (i, j) = ((y + side) as usize, (x + side) as usize);

            let r = &rooms[&grid[i][j]];

            let nodes: HashSet<&Position> = r
                .adj
                .keys()
                .filter(|pos| {
                    let a = absolute(**pos, (x, y), size);
                    corridors.contains_key(&a) || outside_doors.contains(&a)
                })
                .collect();

            for [&ra, &rb] in nodes.iter().array_combinations() {
                if let Some(&weight) = r.adj.get(ra).and_then(|edges| edges.get(rb)) {
                    let a = absolute(*ra, (x, y), size);
                    let b = absolute(*rb, (x, y), size);

                    corridors.entry(a).or_default().insert(b, weight);
                    corridors.entry(b).or_default().insert(a, weight);
                }
            }
        }
    }

    // Now we have our graph of edges doors and vertices adj
    // We use Djistra to find the shortest path from an outside door to another
    let mut adj: HashMap<Position, HashMap<Position, u64>> = HashMap::new();

    for [&a, &b] in outside_doors.iter().array_combinations() {
        if let Some(weight) = djistra(&corridors, a, b) {
            adj.entry(a).or_default().insert(b, weight);
            adj.entry(b).or_default().insert(a, weight);
        }
    }

    // Finally, we remove the doors that lead to nowhere
    outside_doors.retain(|pos| adj.contains_key(pos));

    Room {
        size: size * grid.len(),
        doors: outside_doors,
        adj,
    }
}

fn djistra(
    adj: &HashMap<Position, HashMap<Position, u64>>,
    a: (i64, i64),
    b: (i64, i64),
) -> Option<u64> {
    let mut heap: BinaryHeap<(Reverse<u64>, Position)> = BinaryHeap::new();
    let mut dist: HashMap<Position, u64> = HashMap::new();

    dist.insert(a, 0);
    heap.push((Reverse(0), a));

    while let Some((Reverse(d), node)) = heap.pop() {
        if d > dist[&node] {
            continue;
        }

        if node == b {
            return Some(d);
        }

        if let Some(neighbors) = adj.get(&node) {
            for (&next, &weight) in neighbors {
                let new_dist = d + weight;

                if !dist.contains_key(&next) || new_dist < dist[&next] {
                    dist.insert(next, new_dist);
                    heap.push((Reverse(new_dist), next));
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }

    fn add_edge(
        adj: &mut HashMap<Position, HashMap<Position, u64>>,
        from: Position,
        to: Position,
        weight: u64,
    ) {
        adj.entry(from).or_default().insert(to, weight);
        adj.entry(to).or_default().insert(from, weight);
    }

    #[test]
    fn test_djistra() {
        let mut adj: HashMap<Position, HashMap<Position, u64>> = HashMap::new();

        add_edge(&mut adj, (0, 0), (2, 0), 10);
        add_edge(&mut adj, (0, 0), (1, 0), 2);
        add_edge(&mut adj, (1, 0), (1, 1), 3);
        add_edge(&mut adj, (1, 1), (2, 0), 1);
        add_edge(&mut adj, (5, 5), (5, 6), 4);

        assert_eq!(djistra(&adj, (0, 0), (2, 0)), Some(6));
        assert_eq!(djistra(&adj, (0, 0), (0, 0)), Some(0));
        assert_eq!(djistra(&adj, (0, 0), (5, 5)), None);
        assert_eq!(djistra(&adj, (0, 0), (99, 99)), None);
    }
}
