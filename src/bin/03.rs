use advent_of_code::utils::ascii_map::{ascii_map_width, parse_ascii_map};
use glam::{IVec2, UVec2, ivec2, uvec2};
use itertools::Itertools;
use num::Integer;

/* -------------------------------------------------------------------------- */

advent_of_code::solution!(3);

/* -------------------------------------------------------------------------- */

pub fn part_one(input: &str) -> Option<u64> {
    let map_width = ascii_map_width(input);

    let pos_to_index = |pos: UVec2| -> u32 {
        debug_assert!(pos.x < map_width);
        pos.x + pos.y * map_width
    };

    let index_to_pos = |index: u32| -> UVec2 {
        let (y, x) = index.div_mod_floor(&map_width);
        uvec2(x, y)
    };

    let trees = parse_ascii_map(input)
        .filter(|(_, b)| *b == b'#')
        .map(|(pos, _)| pos_to_index(pos))
        .collect_vec();

    debug_assert!(trees.is_sorted());

    let exists_tree = |pos: UVec2| -> bool {
        let i = pos_to_index(pos);
        trees.binary_search(&i).is_ok()
    };

    let mut squares = 0;

    for (i, a) in trees.iter().enumerate() {
        let top_left = index_to_pos(*a);

        // iter rest of the line to find the top-right corner
        for b in &trees[i + 1..] {
            let top_right = index_to_pos(*b);
            if top_left.y != top_right.y {
                break;
            }

            let d = top_right.x - top_left.x;

            let bottom_left = uvec2(top_left.x, top_left.y + d);
            let bottom_right = uvec2(top_right.x, top_right.y + d);

            if exists_tree(bottom_left) && exists_tree(bottom_right) {
                squares += 1;
            }
        }
    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let map_width = ascii_map_width(input);

    let pos_to_index = |pos: UVec2| -> u32 {
        debug_assert!(pos.x < map_width);
        pos.x + pos.y * map_width
    };

    let index_to_pos = |index: u32| -> UVec2 {
        let (y, x) = index.div_mod_floor(&map_width);
        uvec2(x, y)
    };

    let trees = parse_ascii_map(input)
        .filter(|(_, b)| *b == b'#')
        .map(|(pos, _)| pos_to_index(pos))
        .collect_vec();

    debug_assert!(trees.is_sorted());

    let exists_tree = |pos: UVec2| -> bool {
        let i = pos_to_index(pos);
        trees.binary_search(&i).is_ok()
    };

    let mut squares = 0;

    fn rotate(u: IVec2) -> IVec2 {
        ivec2(-u.y, u.x)
    }

    for (i, a) in trees.iter().enumerate() {
        let top_left = index_to_pos(*a).as_ivec2();

        // iter rest of the line to find the top-right corner
        for b in &trees[i + 1..] {
            let top_right = index_to_pos(*b).as_ivec2();

            let d = rotate(top_right - top_left);

            // we have already cover the tree in the top left rect from 'b'
            if d.x <= 0 && d.y > 0 {
                continue;
            }

            let bottom_left = top_left + d;
            let bottom_right = top_right + d;

            if bottom_left.x >= 0
                && bottom_left.y >= 0
                && bottom_right.x >= 0
                && bottom_right.y >= 0
                && exists_tree(bottom_left.as_uvec2())
                && exists_tree(bottom_right.as_uvec2())
            {
                squares += 1;
            }
        }
    }

    Some(squares)
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        {
            let result = part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 11,
            ));
            assert_eq!(result, Some(5));
        }

        {
            let result = part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 12,
            ));
            assert_eq!(result, Some(30));
        }
    }

    #[test]
    fn test_part_two() {
        {
            let result = part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 21,
            ));
            assert_eq!(result, Some(1));
        }

        {
            let result = part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 22,
            ));
            assert_eq!(result, Some(5));
        }

        {
            let result = part_two(&advent_of_code::template::read_file_part(
                "examples", DAY, 23,
            ));
            assert_eq!(result, Some(196));
        }
    }
}

/* -------------------------------------------------------------------------- */
