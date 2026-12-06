use std::cmp::Reverse;

use itertools::Itertools;
use nom::{
    bytes::complete::take, character::complete::multispace0, combinator::map_opt, multi::many0,
    sequence::preceded, IResult, Parser,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    fn distance(self, other: Self) -> usize {
        if self == other {
            return (1 + Waypoint::Violet as i32) as usize;
        }
        (other as i32 - self as i32).rem_euclid(1 + Waypoint::Violet as i32) as usize
    }
}

fn parse(s: &str) -> IResult<&str, Vec<Waypoint>> {
    fn waypoint(s: &str) -> IResult<&str, Waypoint> {
        map_opt(take(1usize), |c| match c {
            "r" => Some(Waypoint::Red),
            "o" => Some(Waypoint::Orange),
            "y" => Some(Waypoint::Yellow),
            "g" => Some(Waypoint::Green),
            "b" => Some(Waypoint::Blue),
            "v" => Some(Waypoint::Violet),
            _ => None,
        })
        .parse(s)
    }
    many0(preceded(multispace0, waypoint)).parse(s)
}

fn do_solve(waypoints: impl IntoIterator<Item = Waypoint>) -> usize {
    waypoints
        .into_iter()
        .tuple_windows()
        .map(|(a, b)| a.distance(b))
        .sum()
}

pub fn solve(input: &str) -> usize {
    let (_, mut waypoints) = parse(input).unwrap();
    waypoints.insert(0, Waypoint::Red);
    do_solve(waypoints)
}

pub fn solve_2(input: &str) -> usize {
    let (_, mut waypoints) = parse(input).unwrap();
    waypoints.insert(0, Waypoint::Red);
    waypoints.sort_by_key(|&wp| Reverse((wp as u8).wrapping_sub(1)));
    do_solve(waypoints)
}

#[cfg(test)]
mod test {
    use std::assert_eq;

    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(solve("obbvb"), 16);
    }

    #[test]
    fn test_sample_2() {
        assert_eq!(solve_2("rybryb"), 32);
    }

    #[test]
    fn test_waypoint() {
        assert_eq!(Waypoint::Red.distance(Waypoint::Orange), 1);
        assert_eq!(Waypoint::Orange.distance(Waypoint::Red), 5);
    }
}
