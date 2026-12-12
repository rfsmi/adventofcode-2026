use std::{ops::Range, panic};

use itertools::Itertools;

fn parse(input: &str) -> Vec<Instr> {
    let mut instrs = Vec::new();
    for line in input.trim().lines() {
        let parts = line.trim().split(" ").collect_vec();
        let (op, rest) = match parts.as_slice() {
            &["acc", "=", "acc", "+", num, ref rest @ ..] => {
                (Op::Add(str::parse(num).unwrap()), rest)
            }
            &["acc", "=", num, "-", "acc", ref rest @ ..] => {
                (Op::Sub(str::parse(num).unwrap()), rest)
            }
            _ => panic!(),
        };
        let cnd = match rest {
            &["if", "acc", "<", num] => Some(Cnd::Lt(str::parse(num).unwrap())),
            &["if", "acc", ">", num] => Some(Cnd::Gt(str::parse(num).unwrap())),
            &[] => None,
            _ => panic!(),
        };
        instrs.push(Instr(op, cnd));
    }
    instrs
}

#[derive(Clone, Copy)]
enum Cnd {
    Gt(i64),
    Lt(i64),
}

#[derive(Clone, Copy)]
enum Op {
    Add(i64),
    Sub(i64),
}

#[derive(Clone, Copy)]
struct Instr(Op, Option<Cnd>);

impl Instr {
    fn apply(acc: i64, Instr(op, cnd): Instr) -> i64 {
        match cnd {
            Some(Cnd::Gt(other)) if acc <= other => return acc,
            Some(Cnd::Lt(other)) if acc >= other => return acc,
            _ => (),
        }
        match op {
            Op::Add(other) => acc + other,
            Op::Sub(other) => other - acc,
        }
    }

    fn apply_reverse(
        self,
        Range {
            start: mut i1,
            end: mut j1,
        }: Range<i64>,
    ) -> impl Iterator<Item = Range<i64>> {
        let Self(op, cnd) = self;
        let (mut i2, mut j2) = match op {
            Op::Add(x) => (i1 - x, j1 - x),
            Op::Sub(x) => (x - j1 + 1, x - i1 + 1),
        };
        match cnd {
            Some(Cnd::Lt(y)) => {
                j2 = j2.min(y);
                i1 = i1.max(y);
            }
            Some(Cnd::Gt(y)) => {
                i2 = i2.max(y + 1);
                j1 = j1.min(y + 1);
            }
            None => j1 = i1,
        }
        [(i1..j1), (i2..j2)].into_iter()
    }

    fn apply_2(intervals: impl IntoIterator<Item = Range<i64>>, instr: Instr) -> Vec<Range<i64>> {
        // Map each interval to a new range
        let ranges = intervals
            .into_iter()
            .flat_map(move |r| instr.apply_reverse(r))
            .filter(|r| !r.is_empty())
            .sorted_by_key(|r| r.start);
        // Compact all the resulting ranges (no empties, combine adjacent).
        let mut result = Vec::new();
        let mut partial: Option<Range<i64>> = None;
        for r in ranges {
            match partial.take() {
                // Extend partial if it overlaps r
                Some(part) if r.start <= part.end => {
                    partial = Some(part.start..part.end.max(r.end));
                }
                // Otherwise r is our new partial
                Some(part) => {
                    partial = Some(r);
                    result.push(part);
                }
                None => partial = Some(r),
            }
        }
        result.extend(partial);
        result
    }
}

pub fn solve(input: &str) -> i64 {
    parse(input).into_iter().fold(2026, Instr::apply)
}

pub fn solve_2(input: &str) -> usize {
    parse(input)
        .into_iter()
        .rev()
        .fold([2026..2027].into(), Instr::apply_2)
        .into_iter()
        .map(|r| r.count())
        .sum()
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    const SAMPLE: &'static str = "
        acc = acc + 48 if acc < 460
        acc = 1538 - acc
        acc = 2109 - acc if acc > 1055
        acc = acc + 513
        acc = acc + -8 if acc > 1554
        acc = 3937 - acc
        acc = 4773 - acc if acc > 2385
        acc = acc + 1 if acc > 2380
        acc = 4765 - acc if acc < 2382
        acc = acc + -1 if acc < 2384
        acc = 4769 - acc if acc < 2385
        acc = acc + -359";

    #[test]
    fn test_sample() {
        assert_eq!(solve(SAMPLE), 3545);
    }

    #[test]
    fn test_sample_2() {
        assert_eq!(solve_2(SAMPLE), 40);
    }
}
