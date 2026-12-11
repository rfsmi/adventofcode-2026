use std::{
    collections::{
        BTreeMap, BTreeSet,
        btree_map::Entry::{Occupied, Vacant},
    },
    fmt::{Debug, Display},
    hash::Hash,
    panic, unreachable,
};

use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Node {
    Root(usize),
    Child(usize),
}

#[derive(Clone, Debug)]
struct DisjointSet<T> {
    num_sets: usize,
    nodes: Vec<Node>,
    items: BTreeMap<T, usize>,
    ends: BTreeMap<usize, BTreeSet<T>>,
    live_end: Option<T>,
}

impl<T> DisjointSet<T> {
    fn new() -> Self {
        Self {
            num_sets: 0,
            nodes: Vec::new(),
            items: BTreeMap::new(),
            ends: BTreeMap::new(),
            live_end: None,
        }
    }
}

impl<T> DisjointSet<T>
where
    T: Hash + Eq + Ord + Copy,
{
    fn get_root(&self, item: &T) -> usize {
        let mut i = *self.items.get(item).unwrap();
        while let Node::Child(j) = self.nodes[i] {
            i = j;
        }
        i
    }

    fn get_ends(&self, item: &T) -> impl Iterator<Item = T> {
        let i = self.get_root(item);
        self.ends.get(&i).unwrap().iter().copied()
    }

    fn is_looped(&self, item: &T) -> bool {
        let i = self.get_root(item);
        return self.ends.get(&i).unwrap().is_empty();
    }

    fn add(&mut self, item: T) {
        match self.items.entry(item) {
            Occupied(_) => return,
            Vacant(entry) => entry.insert(self.nodes.len()),
        };
        self.ends.insert(self.nodes.len(), [item].into());
        self.nodes.push(Node::Root(1));
        self.num_sets += 1;
    }

    fn join(&mut self, a: &T, b: &T) {
        let (mut i, mut j) = (self.get_root(a), self.get_root(b));
        let (Node::Root(i_size), Node::Root(j_size)) = (self.nodes[i], self.nodes[j]) else {
            unreachable!();
        };
        if i == j {
            if i_size > 2 {
                let ends = self.ends.get_mut(&i).unwrap();
                ends.remove(&a);
                ends.remove(&b);
                if self.live_end == Some(*a) || self.live_end == Some(*b) {
                    self.live_end = ends.iter().next().copied();
                }
            }
            return;
        }
        let mut ends = BTreeSet::new();
        for (idx, item) in [(i, a), (j, b)] {
            let mut part_ends = self.ends.remove(&idx).unwrap();
            if part_ends.len() > 1 {
                part_ends.remove(&item);
                if self.live_end == Some(*item) {
                    self.live_end = part_ends.iter().copied().next();
                }
            }
            ends.extend(part_ends);
        }
        if i_size < j_size {
            (i, j) = (j, i);
        }
        self.ends.insert(i, ends);
        self.ends.remove(&j);
        self.nodes[i] = Node::Root(i_size + j_size);
        self.nodes[j] = Node::Child(i);
        self.num_sets -= 1;
    }
}

impl<T> FromIterator<T> for DisjointSet<T>
where
    T: Hash + Eq + Ord + Copy,
{
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut set = DisjointSet::new();
        for item in iter {
            set.add(item);
        }
        set
    }
}

#[derive(Clone)]
struct Grid {
    cells: BTreeMap<(i32, i32), char>,
    empty: BTreeSet<(i32, i32)>,
    components: DisjointSet<(i32, i32)>,
}

fn adj((x, y): (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
    [(0, -1), (1, 0), (0, 1), (-1, 0)]
        .into_iter()
        .map(move |(dx, dy)| (x + dx, y + dy))
}

fn sigil(a: (i32, i32), (bx, by): (i32, i32), c: (i32, i32)) -> char {
    let ((ax, ay), (cx, cy)) = (a.min(c), a.max(c));
    match ((ax - bx, ay - by), (cx - bx, cy - by)) {
        ((-1, 0), (1, 0)) => '-',
        ((0, -1), (0, 1)) => '|',
        ((-1, 0), (0, 1)) => '7',
        ((0, 1), (1, 0)) => 'F',
        ((0, -1), (1, 0)) => 'L',
        ((-1, 0), (0, -1)) => 'J',
        _ => panic!(),
    }
}

impl Grid {
    fn new(cells: BTreeMap<(i32, i32), char>) -> Self {
        let mut empty = BTreeSet::new();
        let mut components = DisjointSet::new();
        for (&p, &c) in &cells {
            if c == '.' {
                empty.insert(p);
            }
            components.add(p);
        }
        let mut grid = Self {
            cells,
            empty,
            components,
        };
        let mut connections = BTreeSet::new();
        for (&p, &c) in &grid.cells {
            if c == '.' {
                continue;
            }
            if let live @ None = &mut grid.components.live_end {
                *live = Some(p);
            }
            for p2 in adj(p) {
                if grid.is_link(p2, p) {
                    connections.insert((p.min(p2), p.max(p2)));
                }
            }
        }
        for (p1, p2) in connections {
            grid.components.join(&p1, &p2);
        }
        grid
    }

    fn is_link(&self, from @ (x1, y1): (i32, i32), (x2, y2): (i32, i32)) -> bool {
        let (dx, dy) = (x2 - x1, y2 - y1);
        let Some(&cell) = self.cells.get(&from) else {
            return false;
        };
        match (cell, (dx, dy)) {
            ('-', (-1 | 1, 0)) => true,
            ('|', (0, -1 | 1)) => true,
            ('F', (1, 0) | (0, 1)) => true,
            ('L', (1, 0) | (0, -1)) => true,
            ('7', (-1, 0) | (0, 1)) => true,
            ('J', (-1, 0) | (0, -1)) => true,
            _ => false,
        }
    }

    fn empty_neighbours(&self, p: (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
        adj(p).filter(|p| self.empty.contains(p))
    }

    fn incoming(&self, p: (i32, i32)) -> impl Iterator<Item = (i32, i32)> {
        adj(p).filter(move |&p2| self.is_link(p2, p))
    }

    fn local_fit(&self, p: (i32, i32)) -> Result<Option<((i32, i32), (i32, i32), (i32, i32))>, ()> {
        // Err(()) if p is invalid
        // Ok(Some(p1, p2)) if p fits between p1 and p2
        // Ok(None) otherwise
        let links = self.incoming(p).collect_vec();
        let empty = self.empty_neighbours(p).collect_vec();
        if links.len() > 2 || links.len() + empty.len() < 2 {
            return Err(());
        }
        Ok(match (&links[..], &empty[..]) {
            (&[a, c], _) => Some((a, p, c)),
            (&[a], &[c]) => Some((a, p, c)),
            (&[], &[a, c]) => Some((a, p, c)),
            _ => None,
        })
    }

    fn connect(&mut self, a: (i32, i32), b: (i32, i32), c: (i32, i32)) -> Result<bool, ()> {
        let s = sigil(a, b, c);
        let prev = self.cells.insert(b, sigil(a, b, c)).unwrap();
        if prev != '.' {
            assert!(prev == s);
            return Ok(false);
        }
        self.empty.remove(&b);
        if !self.empty.contains(&a) {
            self.components.join(&a, &b);
        }
        if !self.empty.contains(&c) {
            self.components.join(&b, &c);
        }
        if self.components.is_looped(&b) && self.components.num_sets > 1 {
            return Err(());
        }
        return Ok(true);
    }

    fn autofill(&mut self, roots: impl IntoIterator<Item = (i32, i32)>) -> Result<(), ()> {
        let mut stack: Vec<_> = roots.into_iter().collect();
        while let Some(p) = stack.pop() {
            let Some((a, b, c)) = self.local_fit(p)? else {
                continue;
            };
            if self.connect(a, b, c)? {
                stack.extend(self.empty_neighbours(b));
            }
        }
        Ok(())
    }

    fn validate_reach(&self, p: (i32, i32)) -> Result<(), ()> {
        let mut seen = BTreeSet::new();
        let mut stack: Vec<_> = [p].into();
        while let Some(p) = stack.pop() {
            let component = self.components.get_root(&p);
            if !seen.insert(component) {
                continue;
            }
            for p in self.components.get_ends(&p) {
                if self.empty.contains(&p) {
                    stack.extend(self.empty_neighbours(p));
                    stack.extend(self.incoming(p));
                } else {
                    stack.extend(self.empty_neighbours(p).filter(|&e| self.is_link(p, e)));
                }
            }
        }
        if seen.len() == self.components.num_sets {
            Ok(())
        } else {
            Err(())
        }
    }

    fn speculate(mut self, (a, b, c): ((i32, i32), (i32, i32), (i32, i32))) -> Result<Self, ()> {
        assert!(self.connect(a, b, c)?);
        self.autofill(self.empty_neighbours(b).collect_vec())?;
        self.validate_reach(b)?;
        self.search()
    }

    fn search(self) -> Result<Self, ()> {
        let Some(a) = self.components.live_end else {
            return Ok(self);
        };
        for b in self.empty_neighbours(a) {
            if !self.is_link(a, b) {
                continue;
            }
            for c in self.empty_neighbours(b) {
                if let Ok(grid) = self.clone().speculate((a, b, c)) {
                    return Ok(grid);
                }
            }
        }
        Err(())
    }

    fn score(&self) -> usize {
        self.cells.iter().map(|(&(x, y), &c)|
            match c {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0
            } * (1 + y + 1000 * x) as usize
        ).sum()
    }
}

fn parse(input: &str) -> Grid {
    let mut cells = BTreeMap::new();
    for (y, line) in input.trim().lines().enumerate() {
        for (x, c) in line.trim().chars().enumerate() {
            if c != '#' {
                cells.insert((x as i32, y as i32), c);
            }
        }
    }
    Grid::new(cells)
}

pub fn solve(input: &str) -> usize {
    let mut grid = parse(input);
    grid.autofill(grid.empty.clone()).unwrap();
    grid.score()
}

pub fn solve_2(input: &str) -> usize {
    let mut grid = parse(input);
    grid.autofill(grid.empty.clone()).unwrap();
    let grid = grid.search().unwrap();
    grid.score()
}

impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let &w = self.cells.keys().map(|(x, _)| x).max().unwrap();
        let &h = self.cells.keys().map(|(_, y)| y).max().unwrap();
        for y in 0..=h {
            for x in 0..=w {
                write!(f, "{}", self.cells.get(&(x, y)).unwrap_or(&'#'))?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    #[test]
    fn test_score() {
        let grid = parse(
            "
            F-7
            |#|
            L-J",
        );
        assert_eq!(grid.score(), 50104);
    }

    const SAMPLE: &'static str = "
        ..........
        .|.F..|...
        ..|....-..
        ...L.F-..J
        L...#...-.
        .....-...|
        ..7#L..|..
        |.........
        ..||..-.-.
        ..........";

    #[test]
    fn test_sample() {
        assert_eq!(solve(SAMPLE), 1853455);
    }

    #[test]
    fn test_sample_2() {
        assert_eq!(solve_2(SAMPLE), 2663193);
    }

    #[test]
    fn test_sample_2_small() {
        assert_eq!(
            solve_2(
                "
                F-7#F7
                L.....
                F..JF.
                L..7..
                F.....
                L-J#LJ"
            ),
            662985
        );
    }

    #[test]
    fn test_disjoint_set() {
        let mut ds: DisjointSet<_> = [0, 1, 2, 3, 4, 5].into_iter().collect();
        ds.join(&0, &1);
        ds.join(&1, &2);
        ds.join(&0, &2);
        println!("{ds:?}");
    }
}
