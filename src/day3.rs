use std::iter::from_fn;

use itertools::Itertools;

fn parse(input: &str) -> Vec<Vec<bool>> {
    let mut result = Vec::new();
    for line in input.lines() {
        result.push(Vec::new());
        for c in line.chars() {
            result.last_mut().unwrap().push(c == '#');
        }
    }
    result
}

fn corners(
    (mut x, mut y): (i32, i32),
    (mut dx, mut dy): (i32, i32),
) -> impl Iterator<Item = (i32, i32)> {
    from_fn(move || {
        (x, y) = (x + dx, y + dy);
        (dx, dy) = (-dy, dx);
        Some((x, y))
    })
    .take(3)
}

fn contains(map: &[Vec<bool>], (x, y): (i32, i32)) -> bool {
    if x < 0 || y < 0 || x as usize >= map[0].len() || y as usize >= map.len() {
        return false;
    }
    map[y as usize][x as usize]
}

pub fn solve(input: &str) -> usize {
    let map = parse(input);
    let (w, h) = (map[0].len() as i32, map.len() as i32);
    let mut squares = 0;
    for (x, y) in (1..w).cartesian_product(1..h) {
        if !contains(&map, (x, y)) {
            continue;
        }
        for s in 1..=i32::min(x, y) {
            if corners((x, y), (-s, 0)).all(|p| contains(&map, p)) {
                squares += 1;
            }
        }
    }
    squares
}

pub fn solve_2(input: &str) -> usize {
    let map = parse(input);
    let (w, h) = (map[0].len() as i32, map.len() as i32);
    let mut squares = 0;
    for (x, y) in (1..w).cartesian_product(1..h) {
        if !contains(&map, (x, y)) {
            continue;
        }
        for dx in 1..=x {
            for dy in 0..=y - dx {
                if corners((x, y), (-dx, -dy)).all(|p| contains(&map, p)) {
                    squares += 1;
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    #[test]
    fn test_sample() {
        assert_eq!(
            solve(
                "\
#####
#####
#####
#####
#####"
            ),
            30
        );
    }

    #[test]
    fn test_sample_2() {
        assert_eq!(
            solve_2(
                "\
#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}
