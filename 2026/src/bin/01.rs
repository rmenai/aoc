use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let ids: Vec<u64> = input
        .lines()
        .map(|line| line.trim().parse::<u64>().unwrap())
        .collect();

    let mut count = HashMap::new();

    for &id in &ids {
        *count.entry(id).or_insert(0) += 1;
    }

    let mut heap = BinaryHeap::new();

    for (&id, &freq) in &count {
        heap.push(Reverse((freq, id)));
        if heap.len() > 3 {
            heap.pop();
        }
    }

    let result = heap.into_iter().map(|Reverse((_, id))| id).product();
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids: Vec<u64> = input
        .lines()
        .map(|line| line.trim().parse::<u64>().unwrap())
        .collect();

    let mut count = HashMap::new();

    for &id in &ids {
        *count.entry(id).or_insert(0) += 1;
    }

    let mut heap = BinaryHeap::new();

    for (&id, &freq) in &count {
        heap.push((freq, id));
        if heap.len() > 3 {
            heap.pop();
        }
    }

    let result = heap.into_iter().map(|(_, id)| id).product();
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
