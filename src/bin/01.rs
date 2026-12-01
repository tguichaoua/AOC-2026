use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let ids = input.lines().map(|id| id.parse::<u64>().unwrap());

    let mut counts = HashMap::new();

    for x in ids {
        *counts.entry(x).or_insert(0) += 1_usize;
    }

    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_unstable_by_key(|(_, count)| *count);

    let [(a, _), (b, _), (c, _)] = *counts.last_chunk::<3>().unwrap();

    Some(a * b * c)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids = input.lines().map(|id| id.parse::<u64>().unwrap());

    let mut counts = HashMap::new();

    for x in ids {
        *counts.entry(x).or_insert(0) += 1_usize;
    }

    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_unstable_by_key(|(_, count)| *count);

    let [(a, _), (b, _), (c, _)] = *counts.first_chunk::<3>().unwrap();

    Some(a * b * c)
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
