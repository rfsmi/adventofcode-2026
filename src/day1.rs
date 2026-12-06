use std::{cmp::Reverse, collections::HashMap};

use itertools::Itertools;
use nom::{
    character::complete::{digit1, multispace0},
    combinator::{map_res, recognize},
    multi::many0,
    sequence::preceded,
    IResult, Parser,
};

fn parse(s: &str) -> IResult<&str, Vec<u64>> {
    fn int(s: &str) -> IResult<&str, u64> {
        map_res(recognize(digit1), str::parse).parse(s)
    }
    many0(preceded(multispace0, int)).parse(s)
}

pub fn solve(s: &str) -> u64 {
    let (_, nums) = parse(s).unwrap();
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for num in nums {
        *counts.entry(num).or_default() += 1;
    }
    let (a, b, c) = counts
        .into_iter()
        .sorted_by_key(|(_, b)| Reverse(*b))
        .map(|(a, _)| a)
        .next_tuple()
        .unwrap();
    a * b * c
}

pub fn solve_2(s: &str) -> u64 {
    let (_, nums) = parse(s).unwrap();
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for num in nums {
        *counts.entry(num).or_default() += 1;
    }
    let (a, b, c) = counts
        .into_iter()
        .sorted_by_key(|(_, b)| *b)
        .map(|(a, _)| a)
        .next_tuple()
        .unwrap();
    a * b * c
}

#[cfg(test)]
mod test {
    use super::*;

    const SAMPLE: &'static str = "
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76";

    #[test]
    fn test_sample() {
        assert_eq!(solve(SAMPLE), 186276);
    }

    #[test]
    fn test_sample_2() {
        assert_eq!(solve_2(SAMPLE), 193050);
    }
}
