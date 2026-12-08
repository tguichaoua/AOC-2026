use itertools::Itertools;

/* -------------------------------------------------------------------------- */

advent_of_code::solution!(8);

/* -------------------------------------------------------------------------- */

struct Input<'a> {
    seed: &'a [u8],
    password_start: usize,
    password_len: usize,
}

fn parse_input(input: &str) -> Input<'_> {
    //     Seed: abcde
    // Password start: 60
    // Password length: 8

    let [seed, password_start, password_len] = input.lines().next_array().unwrap();

    let seed = seed.strip_prefix("Seed: ").unwrap();
    debug_assert!(seed.is_ascii());
    let seed = seed.as_bytes();

    let password_start = password_start
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();
    let password_len = password_len
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();

    Input {
        seed,
        password_start,
        password_len,
    }
}

/* -------------------------------------------------------------------------- */

pub fn part_one(input: &str) -> Option<String> {
    let input = parse_input(input);

    let required_len = input.password_start + input.password_len;

    let mut s = Vec::from(input.seed);
    let mut buf = Vec::new();
    let mut n = 0;

    while s.len() < required_len {
        buf.clear();
        let to_copy = &s[n..][..(n + 1)];
        buf.extend(to_copy.iter().rev());
        s.extend(&buf);
        n += 1;
    }

    let password = &s[input.password_start - 1..][..input.password_len];

    Some(String::from_utf8(Vec::from(password)).unwrap())
}

/* -------------------------------------------------------------------------- */

pub fn part_two(input: &str) -> Option<String> {
    let Input {
        seed,
        password_start,
        password_len,
    } = {
        let mut input = parse_input(input);
        input.password_start += 100_000_000_000_000;
        input
    };

    let mut out = Vec::with_capacity(password_len);

    // step at which the letter at position `p` has been generated
    fn step_of_p(p: isize) -> isize {
        // #![allow(clippy::manual_div_ceil, reason = "math is math")]

        assert!(p >= 0);
        (1 + isize::isqrt(1 + 8 * p)) / 2
    }

    // index of the first letter of the substring generated at step N
    fn sub_str_start_index(n: isize) -> isize {
        ((n - 1) * n) / 2
    }

    fn p_from_p(l_s: isize, p: isize) -> isize {
        assert!(l_s >= 0);
        assert!(p >= 0);

        let n_p = step_of_p(p);
        let index_of_sub_str = sub_str_start_index(n_p);
        // substring generated at step N have length of N
        let index_of_p_in_substr = p - index_of_sub_str;

        let index_of_end_of_original_substr = 2 * (n_p - 1) - l_s;

        index_of_end_of_original_substr - index_of_p_in_substr
    }

    let l_s: isize = seed.len().try_into().unwrap();
    let password_len: isize = password_len.try_into().unwrap();
    let password_start: isize = (password_start).try_into().unwrap();

    for i in 0..password_len {
        let mut p = password_start - l_s - 1 + i;
        while p >= 0 {
            p = p_from_p(l_s, p);
        }
        let i = p + l_s;
        let i = usize::try_from(i).unwrap();
        out.push(seed[i]);
    }

    let s = String::from_utf8(out).unwrap();

    Some(s)
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("dceacbed"));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result.as_deref(), Some("edebcaac"));
    }
}

/* -------------------------------------------------------------------------- */
