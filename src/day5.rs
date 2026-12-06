use std::collections::{HashSet, VecDeque};

use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{digit1, multispace0},
    combinator::{map, map_res, value},
    multi::many0,
    sequence::{delimited, preceded, separated_pair},
    IResult, Parser,
};

#[derive(Clone, Copy, Debug)]
enum Instr {
    Append(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8),
    Octal,
    Pop,
}

impl Instr {
    fn apply(self, mut num: u32) -> u32 {
        let orig = num;
        match self {
            Instr::Append(a) if num == 0 => num = a as u32,
            Instr::Append(a) => num = num * 10 + a as u32,
            Instr::Mul(a) => num *= a as u32,
            Instr::Div(a) => num /= a as u32,
            Instr::Pop => num /= 10,
            Instr::Replace(0, b) if num == 0 => num = b as u32,
            Instr::Replace(a, b) => {
                let mut digits = Vec::new();
                while num > 0 {
                    digits.push((num % 10) as u8);
                    num /= 10;
                }
                for d in digits.into_iter().rev() {
                    num *= 10;
                    num += if d == a { b } else { d } as u32;
                }
            }
            Instr::Octal => {
                let mut digits = Vec::new();
                while num > 0 {
                    digits.push((num % 8) as u8);
                    num /= 8;
                }
                for d in digits.into_iter().rev() {
                    num *= 10;
                    num += d as u32;
                }
            }
        }
        if num > 9999 {
            orig
        } else {
            num
        }
    }
}

fn parse(input: &str) -> IResult<&str, Vec<Instr>> {
    fn num(input: &str) -> IResult<&str, u8> {
        map_res(digit1, str::parse).parse(input)
    }
    fn instr(input: &str) -> IResult<&str, Instr> {
        let replace = |(a, b)| Instr::Replace(a, b);
        alt((
            map(separated_pair(num, tag("->"), num), replace),
            map(num, Instr::Append),
            preceded(tag("*"), map(num, Instr::Mul)),
            preceded(tag("/"), map(num, Instr::Div)),
            value(Instr::Octal, tag("oct")),
            value(Instr::Pop, tag("bksp")),
        ))
        .parse(input)
    }
    many0(preceded(multispace0, delimited(tag("["), instr, tag("]")))).parse(input)
}

pub fn solve(input: &str) -> u32 {
    let (_, buttons) = parse(input).unwrap();
    let mut seen: HashSet<u32> = HashSet::new();
    let mut queue: VecDeque<(u32, usize)> = [(0, 0)].into_iter().collect();
    while let Some((num, count)) = queue.pop_front() {
        if !seen.insert(num) || count == 3 {
            continue;
        }
        for instr in &buttons {
            queue.push_back((instr.apply(num), count + 1));
        }
    }
    seen.into_iter().sum()
}

pub fn solve_2(input: &str) -> u32 {
    let (_, buttons) = parse(input).unwrap();
    let mut seen: HashSet<u32> = HashSet::new();
    let mut queue: Vec<u32> = [0].into_iter().collect();
    while let Some(num) = queue.pop() {
        if !seen.insert(num) {
            continue;
        }
        for instr in &buttons {
            queue.push(instr.apply(num));
        }
    }
    seen.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(solve("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn test_sample_2() {
        assert_eq!(solve_2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}
