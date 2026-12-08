use std::collections::{HashMap, HashSet};

use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, i64, multispace0},
    combinator::map,
    multi::many0,
    sequence::{pair, preceded, separated_pair},
};

#[derive(Clone, Copy, Debug)]
enum Location<'i> {
    Exact([i64; 2]),
    Offset(&'i str, [i64; 2]),
    Mid(&'i str, &'i str),
}

type Instructions<'i> = Vec<(&'i str, Location<'i>)>;

fn parse(input: &str) -> IResult<&str, Instructions<'_>> {
    fn p2<V: From<(i64, i64)>>(input: &str) -> IResult<&str, V> {
        map(separated_pair(i64, tag(","), i64), Into::into).parse(input)
    }
    let exact = map(preceded(tag(" is at "), p2), Location::Exact);
    let offset = map(
        pair(preceded(tag(" is "), p2), preceded(tag(" from "), alpha1)),
        |(v2, id)| Location::Offset(id, v2),
    );
    let mid = map(
        pair(
            preceded(tag(" is between "), alpha1),
            preceded(tag(" and "), alpha1),
        ),
        |(id1, id2)| Location::Mid(id1, id2),
    );
    many0(preceded(
        multispace0,
        pair(alpha1, alt((exact, offset, mid))),
    ))
    .parse(input)
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut n, mut m) = (a.min(b), a.max(b));
    while n != 0 {
        (m, n) = (n, m % n);
    }
    m
}

#[derive(Debug, Clone)]
struct Row {
    nums: Vec<i64>,
    first_nonzero: Option<usize>,
    num_nonzero: usize,
}

impl Row {
    fn new(nums: impl IntoIterator<Item = i64>) -> Self {
        let mut result = Self {
            nums: nums.into_iter().collect(),
            first_nonzero: None,
            num_nonzero: 0,
        };
        result.update();
        result
    }

    fn update(&mut self) {
        let end = self.nums.len() - 2;
        self.first_nonzero = self.nums[..end].iter().position(|&x_i| x_i != 0);
        self.num_nonzero = self.nums[..end].iter().filter(|&&x_i| x_i != 0).count();
        let mut divisor = self.nums.iter().copied().map(i64::abs).reduce(gcd).unwrap();
        if let Some(v) = self.first_nonzero
            && self.nums[v] < 0
        {
            divisor *= -1;
        }
        if divisor != 1 {
            for x_i in &mut self.nums {
                *x_i /= divisor;
            }
        }
    }

    fn solution(&self) -> Option<(usize, [i64; 2])> {
        let (Some(v), 1) = (self.first_nonzero, self.num_nonzero) else {
            return None;
        };
        let end = self.nums.len() - 2;
        Some((v, [self.nums[end + 0], self.nums[end + 1]]))
    }
}

#[derive(Debug)]
struct SystemOfEquations<'i> {
    rows: Vec<Row>,
    names: Vec<&'i str>,
}

impl<'i> SystemOfEquations<'i> {
    fn new(instrs: Instructions<'i>) -> Self {
        // Collect all the names from the problem
        let mut names = HashSet::new();
        for &(id, loc) in &instrs {
            names.insert(id);
            match loc {
                Location::Exact(_) => (),
                Location::Offset(id1, _) => {
                    names.insert(id1);
                }
                Location::Mid(id1, id2) => {
                    names.extend([id1, id2]);
                }
            }
        }
        let names: Vec<_> = names.into_iter().sorted().collect();
        let idx: HashMap<_, _> = names.iter().enumerate().map(|(i, &n)| (n, i)).collect();

        let mut rows = Vec::new();
        for (id, loc) in instrs {
            let mut nums = vec![0; names.len() + 2];
            let &v = idx.get(id).unwrap();
            match loc {
                Location::Exact(p) => {
                    // v = p
                    nums[v] = 1;
                    nums[names.len() + 0] = p[0];
                    nums[names.len() + 1] = p[1];
                }
                Location::Offset(id1, p) => {
                    //      v = v1 + p
                    // =>   v - v1 = p
                    nums[v] = 1;
                    nums[*idx.get(id1).unwrap()] = -1;
                    nums[names.len() + 0] = p[0];
                    nums[names.len() + 1] = p[1];
                }
                Location::Mid(id1, id2) => {
                    //      v = (v1 + v2) / 2
                    // =>   2v = v1 + v2
                    // =>   2v - v1 - v2 = 0
                    nums[v] = 2;
                    nums[*idx.get(id1).unwrap()] = -1;
                    nums[*idx.get(id2).unwrap()] = -1;
                }
            }
            rows.push(Row::new(nums));
        }
        Self { rows, names }
    }

    fn solve(mut self) -> HashMap<&'i str, [i64; 2]> {
        for v in 0..self.names.len() {
            let Some(r_pivot) = self.rows.iter().position(|r| r.first_nonzero == Some(v)) else {
                continue;
            };
            for r in 0..self.rows.len() {
                if self.rows[r].nums[v] == 0 || r == r_pivot {
                    continue;
                }
                let a_pivot = self.rows[r_pivot].nums[v];
                let a = self.rows[r].nums[v];
                for i in v..self.rows[r].nums.len() {
                    self.rows[r].nums[i] =
                        self.rows[r].nums[i] * a_pivot - self.rows[r_pivot].nums[i] * a;
                }
                self.rows[r].update();
            }
        }
        self.rows
            .iter()
            .filter_map(Row::solution)
            .map(|(v, p)| (self.names[v], p))
            .collect()
    }
}

pub fn solve(input: &str) -> String {
    let (_, instr) = parse(input).unwrap();
    let sol = *SystemOfEquations::new(instr).solve().get("SHOVEL").unwrap();
    return format!("{},{}", sol[0], sol[1]);
}

pub fn solve_2(input: &str) -> String {
    let (_, instr) = parse(input).unwrap();
    let sol = *SystemOfEquations::new(instr).solve().get("X").unwrap();
    return format!("{},{}", sol[0], sol[1]);
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    const SAMPLE: &'static str = "\
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B";

    #[test]
    fn test_sample() {
        assert_eq!(solve(SAMPLE), "10185,13797".to_owned());
    }
}
