use std::collections::{HashMap, HashSet, VecDeque};
use std::mem::replace;
use std::str::FromStr;

use advent_of_code::utils::twod::manhattan_circle_at;
use arrayvec::ArrayVec;
use glam::{IVec2, UVec2, uvec2};
use itertools::Itertools;

advent_of_code::solution!(6);

/* -------------------------------------------------------------------------- */

fn parse_input(input: &str) -> impl Iterator<Item = (u64, impl Iterator<Item = u64>)> {
    input.lines().map(|line| {
        let (id, list) = line.split_once('-').unwrap();
        let id: u64 = id.parse().unwrap();
        let list = list.split(',').map(|i| u64::from_str(i).unwrap());
        (id, list)
    })
}

/* -------------------------------------------------------------------------- */

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse_input(input);

    let lights = {
        let mut lights = HashMap::<u64, ArrayVec<u64, 4>>::new();
        for (id, list) in input {
            for other in list {
                lights.entry(id).or_default().push(other);
                lights.entry(other).or_default().push(id);
            }
        }
        lights
    };

    let mut outer_ring = lights
        .iter()
        .filter(|(_, conn)| conn.len() < 4)
        .map(|(id, _)| *id)
        .collect::<HashSet<_>>();

    let mut seen = outer_ring.clone();

    let center = loop {
        let connected_to_outer_ring: HashSet<_> = outer_ring
            .iter()
            .flat_map(|id| lights.get(id).unwrap())
            .copied()
            .collect();

        let inner_ring: HashSet<_> = connected_to_outer_ring.difference(&seen).copied().collect();

        if inner_ring.len() == 1 {
            break *inner_ring.iter().next().unwrap();
        }

        let outer = replace(&mut outer_ring, inner_ring);
        seen.extend(outer);
    };

    Some(center)
}

/* -------------------------------------------------------------------------- */

pub fn part_two(input: &str) -> Option<IVec2> {
    part_two_main(input, 2026, uvec2(47, 30), uvec2(29, 59), uvec2(56, 35))
}

pub fn part_two_main(
    input: &str,
    target: u64,
    l1_pos: UVec2,
    l2_pos: UVec2,
    l3_pos: UVec2,
) -> Option<IVec2> {
    let input = parse_input(input);
    let lights = {
        let mut lights = HashMap::<u64, ArrayVec<u64, 4>>::new();
        for (id, list) in input {
            for other in list {
                lights.entry(id).or_default().push(other);
                lights.entry(other).or_default().push(id);
            }
        }
        lights
    };

    // `di` is the manhattan distance between the light `i` and target
    let (d1, d2, d3) = {
        let mut d1 = None;
        let mut d2 = None;
        let mut d3 = None;

        let mut seen = HashSet::new();
        let mut queue = VecDeque::new();
        seen.insert(target);
        queue.push_back((target, 0));

        'outer: while let Some((i, d)) = queue.pop_front() {
            for conn in lights.get(&i).unwrap() {
                if !seen.contains(conn) {
                    seen.insert(*conn);
                    match conn {
                        1 => d1 = Some(d + 1),
                        2 => d2 = Some(d + 1),
                        3 => d3 = Some(d + 1),
                        _ => { /* empty */ }
                    }
                    if d1.is_some() && d2.is_some() && d3.is_some() {
                        break 'outer;
                    }

                    queue.push_back((*conn, d + 1));
                }
            }
        }

        (d1.unwrap(), d2.unwrap(), d3.unwrap())
    };

    let c1 = manhattan_circle_at(l1_pos.as_ivec2(), d1).collect::<HashSet<_>>();
    let c2 = manhattan_circle_at(l2_pos.as_ivec2(), d2).collect::<HashSet<_>>();
    let c3 = manhattan_circle_at(l3_pos.as_ivec2(), d3).collect::<HashSet<_>>();

    let _pts = c1
        .iter()
        .filter(|p| c2.contains(p) && c3.contains(p))
        .collect_vec();

    None

    // Ensure there is only one point
    // let [p] = pts.try_into().unwrap();
    // Some(*p)
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use glam::ivec2;

    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let input = advent_of_code::template::read_file("examples", DAY);
        let result = part_two_main(&input, 7, uvec2(11, 20), uvec2(10, 22), uvec2(12, 20));
        assert_eq!(result, Some(ivec2(12, 22)));
    }
}

/* -------------------------------------------------------------------------- */
