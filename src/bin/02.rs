use std::mem::take;

advent_of_code::solution!(2);

fn parse(input: &str) -> impl Iterator<Item = u8> {
    input.trim_end().bytes().map(|b| match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    let program = parse(input);
    let mut pos = 0_u64;
    let mut dist = 0_u64;

    for inst in program.map(u64::from) {
        dist += (if inst <= pos { inst + 6 } else { inst }) - pos;
        pos = inst;
    }

    Some(dist)
}

pub fn part_two(input: &str) -> Option<u64> {
    let program = parse(input);

    let mut insts = [0; 6];
    for i in program {
        insts[i as usize] += 1_u64;
    }

    let mut pos = 0_u8;
    let mut dist = 0_u64;

    loop {
        dist += take(&mut insts[pos as usize]) * 6;

        // Iterate backward from the current pos to find the best next non-exhausted instructions
        let (left, right) = insts.split_at_mut(pos as usize);
        let left = left.iter_mut().enumerate().rev();
        let right = right
            .iter_mut()
            .enumerate()
            .rev()
            .map(|(i, x)| (i + pos as usize, x));

        let Some((inst, count)) = left.chain(right).find(|(_, count)| **count != 0) else {
            break;
        };

        let inst = u8::try_from(inst).unwrap();

        dist += u64::from((if inst <= pos { inst + 6 } else { inst }) - pos);
        pos = inst;
        // Consumes one instruction to go from current color to the next one.
        *count -= 1;
    }

    Some(dist)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("r"), Some(6));
        assert_eq!(part_two("o"), Some(1));
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
