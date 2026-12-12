use std::{
    cmp::Reverse,
    collections::{
        BTreeMap, BTreeSet, BinaryHeap, VecDeque,
        btree_map::Entry::{Occupied, Vacant},
    },
    mem::take,
    panic, println,
    rc::Rc,
};

use ord_by_key::ord_eq_by_key_selector;

type P = (i32, i32);

fn parse(input: &str) -> Vec<Puzzle> {
    let mut puzzles = Vec::new();
    let mut cells = BTreeMap::new();
    for (y, line) in input.trim().lines().enumerate() {
        if line.trim().is_empty() {
            puzzles.push(Puzzle::new(take(&mut cells)));
            continue;
        }
        for (x, c) in line.trim().chars().enumerate() {
            let cell = match c {
                '.' => Cell::Path,
                'S' => Cell::Shelter,
                '@' => Cell::Robot,
                _ => continue,
            };
            cells.insert((x as i32, y as i32), cell);
        }
    }
    puzzles.push(Puzzle::new(cells));
    puzzles
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Path,
    Shelter,
    Robot,
}

struct Puzzle {
    cells: BTreeMap<P, Cell>,
    robots: BTreeSet<P>,
    shelters: BTreeSet<P>,
}

impl Puzzle {
    fn new(cells: BTreeMap<P, Cell>) -> Self {
        let mut shelters = BTreeSet::new();
        let mut robots = BTreeSet::new();
        for (&p, &cell) in &cells {
            if cell == Cell::Robot {
                robots.insert(p);
            }
            if cell == Cell::Shelter {
                shelters.insert(p);
            }
        }
        Self {
            robots,
            shelters,
            cells,
        }
    }

    fn neighbours(&self, p: P) -> impl Iterator<Item = P> {
        fn adj((x, y): P) -> impl Iterator<Item = P> {
            [(0, -1), (1, 0), (0, 1), (-1, 0)]
                .into_iter()
                .map(move |(dx, dy)| (x + dx, y + dy))
        }
        adj(p).filter(|p| self.cells.contains_key(p))
    }

    fn djikstra(&self, p: P) -> BTreeMap<P, usize> {
        let mut queue: VecDeque<_> = [(p, 0)].into();
        let mut dists = BTreeMap::new();
        while let Some((p, dist)) = queue.pop_front() {
            match dists.entry(p) {
                Occupied(_) => continue,
                Vacant(entry) => entry.insert(dist),
            };
            queue.extend(self.neighbours(p).map(|p| (p, dist + 1)));
        }
        dists
    }

    fn find_shelter(&self, p: P) -> usize {
        for (p, dist) in self.djikstra(p) {
            if *self.cells.get(&p).unwrap() == Cell::Shelter {
                return dist;
            }
        }
        panic!()
    }

    fn initial_state(&self) -> State<'_> {
        let mut shelter_dists = BTreeMap::new();
        for &p in &self.shelters {
            shelter_dists.extend(self.djikstra(p));
        }
        State {
            robots: self.robots.iter().copied().collect(),
            shelter_dists: Rc::new(shelter_dists),
            puzzle: self,
            dist: 0,
        }
    }

    fn solve(&self) -> usize {
        let mut pq: BinaryHeap<_> = [self.initial_state()].into();
        let mut seen = BTreeSet::new();
        while let Some(state) = pq.pop() {
            if !seen.insert((state.dist, state.robots.clone())) {
                continue;
            }
            if state.heuristic() == 0 {
                println!("Solved {}", state.dist);
                return state.dist;
            }
            pq.extend(state.next_states());
        }
        panic!()
    }
}

#[ord_eq_by_key_selector(|s| Reverse(s.dist + s.heuristic()))]
struct State<'p> {
    puzzle: &'p Puzzle,
    shelter_dists: Rc<BTreeMap<P, usize>>,
    robots: Vec<P>,
    dist: usize,
}

impl<'a> State<'a> {
    fn heuristic(&self) -> usize {
        // The minimum solution is always current cost + least cost to solve all
        // the remaining robots (which itself is just the cost of the furthest
        // robot).
        *self
            .robots
            .iter()
            .map(|p| self.shelter_dists.get(p).unwrap())
            .max()
            .unwrap()
    }

    fn apply_move(&self, (dx, dy): P) -> Self {
        let move_robot = move |(x, y): P| -> P {
            let p = (x + dx, y + dy);
            match self.puzzle.cells.contains_key(&p) {
                true => p,
                false => (x, y),
            }
        };
        Self {
            robots: self.robots.iter().copied().map(move_robot).collect(),
            shelter_dists: Rc::clone(&self.shelter_dists),
            puzzle: self.puzzle,
            dist: self.dist + 1,
        }
    }

    fn next_states(&self) -> impl Iterator<Item = Self> {
        [(0, -1), (1, 0), (0, 1), (-1, 0)]
            .into_iter()
            .map(|dp| self.apply_move(dp))
    }
}

pub fn solve(input: &str) -> usize {
    parse(input)
        .into_iter()
        .map(|puzzle| {
            puzzle
                .robots
                .iter()
                .map(|&p| puzzle.find_shelter(p))
                .sum::<usize>()
        })
        .product()
}

pub fn solve_2(input: &str) -> usize {
    parse(input).iter().map(Puzzle::solve).product()
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    #[test]
    fn test_sample_2() {
        let sample = "
            ###################
            #@#...#@....#@....#
            #.#.#.#.###.#.#####
            #...#.#.#.#.#.#...#
            #.#####.#.#.#.#.#.#
            #....S#...#S#...#S#
            ###################";
        assert_eq!(solve_2(sample), 21);
    }

    #[test]
    fn test_sample_2_1() {
        let sample = "
            #########################
            #@..#.#@....#@..#.#@....#
            #.###.#.#####.#.#.#####.#
            #.....#.#...#.#.#.#.#...#
            #####.#.#.###.###.#.#.###
            #....S#....S#....S#....S#
            #########################";
        assert_eq!(solve_2(sample), 16);
    }

    #[test]
    fn test_sample_2_2() {
        let sample = "
            #########################
            #@..#...#@....#.#@......#
            #.#.#.#.#.#####.#.#.#####
            #.#...#.#.#.....#.#.....#
            #.#######.#.###.#.#####.#
            #...#...#.#...#.#.#...#.#
            #.#.#.###.###.#.#.###.#.#
            #.#....S#.....#S#...#..S#
            #########################";
        assert_eq!(solve_2(sample), 34);
    }
}
