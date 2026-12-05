use std::{collections::HashSet, ops::Mul};

use itertools::Itertools;
use regex::Regex;

advent_of_code::solution!(5);

/* -------------------------------------------------------------------------- */

enum Button<'a> {
    /// [A]
    Append(u64),

    /// [*A]
    Mul(u64),

    /// [/A]
    Div(u64),

    /// [A->B]
    Replace(&'a str, &'a str),

    /// [oct]
    Oct,

    /// [bksp]
    Bksp,
}

impl Button<'_> {
    fn apply(&self, n: u64) -> u64 {
        match self {
            Button::Append(a) => (n * 10) + a,
            Button::Mul(a) => n.mul(a),
            Button::Div(a) => n / a,
            Button::Replace(a, b) => n.to_string().replace(a, b).parse().unwrap(),
            Button::Oct => format!("{n:o}").parse().unwrap(),
            Button::Bksp => n / 10,
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button<'_>> {
    let re = Regex::new(r"\[(.*?)\]").unwrap();

    re.captures_iter(input)
        .map(|captures| {
            let inner = captures.get(1).unwrap().as_str();

            if inner == "bksp" {
                Button::Bksp
            } else if inner == "oct" {
                Button::Oct
            } else if let Some((a, b)) = inner.split_once("->") {
                Button::Replace(a, b)
            } else if let Some(a) = inner.strip_prefix("*") {
                Button::Mul(a.parse().unwrap())
            } else if let Some(a) = inner.strip_prefix("/") {
                Button::Div(a.parse().unwrap())
            } else {
                Button::Append(inner.parse().unwrap())
            }
        })
        .collect_vec()
}

/* -------------------------------------------------------------------------- */

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);

    let mut results = HashSet::new();
    results.insert(0_u64);

    for _ in 0..3 {
        let mut new_result = HashSet::new();
        for n in &results {
            for btn in &buttons {
                new_result.insert(btn.apply(*n));
            }
        }
        results.extend(new_result);
    }

    Some(results.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);

    let mut results = HashSet::new();
    results.insert(0_u64);

    loop {
        let mut new_result = HashSet::new();
        for n in &results {
            for btn in &buttons {
                let res = btn.apply(*n);
                if res < 1_0000 {
                    new_result.insert(res);
                }
            }
        }

        let n = results.len();
        results.extend(new_result);
        if results.len() == n {
            break;
        }
    }

    Some(results.iter().sum())
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}

/* -------------------------------------------------------------------------- */
