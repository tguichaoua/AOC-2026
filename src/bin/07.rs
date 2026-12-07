use std::collections::HashMap;

use glam::{IVec2, ivec2};

/* -------------------------------------------------------------------------- */

advent_of_code::solution!(7);

/* -------------------------------------------------------------------------- */

#[derive(Debug, Clone, Copy)]
enum Inst<'a> {
    At(IVec2),
    From(&'a str, IVec2),
    Between(&'a str, &'a str),
}

fn parse_input(input: &str) -> impl Iterator<Item = (&str, Inst<'_>)> {
    input.lines().map(|line| {
        let (id, rest) = line.split_once(' ').unwrap();
        let rest = rest.strip_prefix("is ").unwrap();

        let inst = if let Some(rest) = rest.strip_prefix("at ") {
            let (x, y) = rest.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            Inst::At(ivec2(x, y))
        } else if let Some(rest) = rest.strip_prefix("between ") {
            let (a, b) = rest.split_once(" and ").unwrap();
            Inst::Between(a, b)
        } else {
            let (vec, other) = rest.split_once(" from ").unwrap();
            let (x, y) = vec.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            Inst::From(other, ivec2(x, y))
        };

        (id, inst)
    })
}

/* -------------------------------------------------------------------------- */

pub fn part_one(input: &str) -> Option<IVec2> {
    let instructions: HashMap<_, _> = parse_input(input).collect();
    let mut locations = HashMap::new();

    let mut stack = Vec::new();
    stack.push("SHOVEL");

    while let Some(id) = stack.pop() {
        match instructions.get(id).unwrap() {
            Inst::At(pos) => {
                locations.insert(id, *pos);
            }
            Inst::From(other, delta) => {
                if let Some(other_loc) = locations.get(other) {
                    let pos = other_loc + delta;
                    locations.insert(id, pos);
                } else {
                    stack.push(id);
                    stack.push(other);
                }
            }
            Inst::Between(a, b) => {
                let a_loc = locations.get(a);
                let b_loc = locations.get(b);

                if let Some(a_loc) = a_loc
                    && let Some(b_loc) = b_loc
                {
                    let pos = (a_loc + b_loc) / 2;
                    locations.insert(id, pos);
                } else {
                    stack.push(id);

                    if a_loc.is_none() {
                        stack.push(a);
                    }

                    if b_loc.is_none() {
                        stack.push(b);
                    }
                }
            }
        }
    }

    let shovel_loc = locations.get("SHOVEL").unwrap();

    Some(*shovel_loc)
}

/* -------------------------------------------------------------------------- */

pub fn part_two(_input: &str) -> Option<IVec2> {
    None
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use glam::ivec2;

    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(ivec2(10185, 13797)));
    }
}

/* -------------------------------------------------------------------------- */
