use std::{
    collections::{hash_map::Entry, HashMap, HashSet, VecDeque},
    hash::Hash,
    panic,
};

use itertools::{chain, Itertools};
use nom::{
    bytes::complete::tag,
    character::complete::{digit1, multispace0},
    combinator::{map, map_res},
    multi::{many0, separated_list1},
    sequence::{preceded, separated_pair},
    IResult, Parser,
};

struct Grid {
    graph: HashMap<usize, HashSet<usize>>,
}

impl Grid {
    fn from_connections(connections: Vec<(usize, Vec<usize>)>) -> Self {
        let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
        for (a, edges) in connections {
            for b in edges {
                graph.entry(a).or_default().insert(b);
                graph.entry(b).or_default().insert(a);
            }
        }
        Grid { graph }
    }

    fn nodes_with_degree(&self, degree: usize) -> impl Iterator<Item = usize> + '_ {
        self.graph
            .iter()
            .filter(move |(_, edges)| edges.len() == degree)
            .map(|(&a, _)| a)
    }

    fn distance_field(&self, a: usize) -> HashMap<usize, i32> {
        let mut queue: VecDeque<(usize, i32)> = [(a, 0)].into_iter().collect();
        let mut seen: HashMap<usize, i32> = HashMap::new();
        while let Some((a, dist)) = queue.pop_front() {
            let Entry::Vacant(entry) = seen.entry(a) else {
                continue;
            };
            entry.insert(dist);
            for &b in self.graph.get(&a).unwrap() {
                queue.push_back((b, dist + 1));
            }
        }
        seen
    }

    fn trianglulate<'a>(
        &'a self,
        a: usize,
        points: impl IntoIterator<Item = (usize, (i32, i32))> + 'a,
    ) -> impl Iterator<Item = (i32, i32)> + 'a {
        intersect(
            points
                .into_iter()
                .map(move |(b, p)| diamond(p, *self.distance_field(b).get(&a).unwrap())),
        )
    }
}

fn parse(input: &str) -> IResult<&str, Grid> {
    fn num(input: &str) -> IResult<&str, usize> {
        map_res(digit1, str::parse).parse(input)
    }
    map(
        many0(preceded(
            multispace0,
            separated_pair(num, tag("-"), separated_list1(tag(","), num)),
        )),
        Grid::from_connections,
    )
    .parse(input)
}

fn intersect<C, K>(sets: impl IntoIterator<Item = C>) -> impl Iterator<Item = K>
where
    C: IntoIterator<Item = K>,
    K: Eq + Hash + Copy,
{
    sets.into_iter()
        .map(|set| set.into_iter().collect::<HashSet<_>>())
        .reduce(|acc, e| acc.intersection(&e).copied().collect())
        .into_iter()
        .flatten()
}

pub fn solve(input: &str) -> usize {
    let (_, grid) = parse(input).unwrap();
    let df = grid.nodes_with_degree(2).map(|a| grid.distance_field(a));
    let (a, _) = intersect(df).next().unwrap();
    a
}

fn diamond((x, y): (i32, i32), dist: i32) -> impl Iterator<Item = (i32, i32)> {
    fn walk(
        (x, y): (i32, i32),
        (dx, dy): (i32, i32),
        dist: i32,
    ) -> impl Iterator<Item = (i32, i32)> {
        (0..dist).map(move |i| (x + i * dx, y + i * dy))
    }
    chain!(
        walk((x, y - dist), (1, 1), dist),
        walk((x + dist, y), (-1, 1), dist),
        walk((x, y + dist), (-1, -1), dist),
        walk((x - dist, y), (1, -1), dist),
    )
}

pub fn solve_2(input: &str) -> String {
    let (_, grid) = parse(input).unwrap();

    // Find the four corners
    let mut corners = grid.nodes_with_degree(2).sorted();
    // Pick a corner as the base; find an adjacent corner
    let c1 = corners.next().unwrap();
    let c1_df = grid.distance_field(c1);
    let c2 = corners.min_by_key(|c| c1_df.get(c).unwrap()).unwrap();
    // Now we know how big the square is
    let &size = c1_df.get(&c2).unwrap();

    // Our three known points are pretty garbage so will give us multiple
    // answers for p1 and p2 (the cartesian points corresponding to c1 and c2).
    let given = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let p1_candidates = grid.trianglulate(c1, given);
    let p2_candidates = grid.trianglulate(c2, given);

    // Using our knowledge of the shape of a square we can reduce these to a
    // single pair of points.
    let Ok((p1, p2)) = p1_candidates
        .cartesian_product(p2_candidates.collect_vec())
        .filter(|((x1, y1), (x2, y2))| {
            x1 == x2 && (y1 - y2).abs() == size || y1 == y2 && (x1 - x2).abs() == size
        })
        .exactly_one()
    else {
        panic!()
    };

    let Ok((x, y)) = grid
        .trianglulate(2026, [(1, (47, 30)), (c1, p1), (c2, p2)])
        .exactly_one()
    else {
        panic!();
    };
    return format!("{x},{y}");
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use itertools::Itertools;

    use super::*;

    #[test]
    fn test_diamond() {
        assert_eq!(
            diamond((0, 0), 2).collect_vec(),
            vec![
                (0, -2),
                (1, -1),
                (2, 0),
                (1, 1),
                (0, 2),
                (-1, 1),
                (-2, 0),
                (-1, -1),
            ]
        );
    }
}
