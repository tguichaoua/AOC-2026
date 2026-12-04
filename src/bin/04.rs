use itertools::Itertools;

advent_of_code::solution!(4);

/* -------------------------------------------------------------------------- */

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .trim()
            .lines()
            .map(|line| {
                debug_assert!(line.is_ascii());
                let n = nb_of_inst_for_barcode(line.as_bytes());
                u64::try_from(n).unwrap()
            })
            .sum(),
    )
}

/* -------------------------------------------------------------------------- */

pub fn part_two(input: &str) -> Option<u64> {
    let barcode = input
        .trim()
        .lines()
        .flat_map(|line| line.as_bytes())
        .copied()
        .collect_vec();

    let n = nb_of_inst_for_barcode(&barcode);

    Some(u64::try_from(n).unwrap())
}

/* -------------------------------------------------------------------------- */

fn nb_of_inst_for_barcode(barcode: &[u8]) -> usize {
    'outer: for n in 1.. {
        let mut seq = vec![b'?'; n];

        for (i, c) in barcode.iter().copied().enumerate() {
            let i = i % seq.len();
            let seq = &mut seq[i];

            if *seq == b'?' {
                if c != b'?' {
                    *seq = c;
                }
            } else {
                if c != b'?' && c != *seq {
                    continue 'outer;
                }
            }
        }

        return n;
    }

    unreachable!();
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_logic() {
        assert_eq!(nb_of_inst_for_barcode(b"rgbrgbrgbr"), 3);
        assert_eq!(nb_of_inst_for_barcode(b"?rv"), 2);
        assert_eq!(nb_of_inst_for_barcode(b"o??v???y"), 5);
        assert_eq!(nb_of_inst_for_barcode(b"??bg?v??"), 4);
        assert_eq!(nb_of_inst_for_barcode(b"??b?????"), 1);
        assert_eq!(nb_of_inst_for_barcode(b"???"), 1);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
