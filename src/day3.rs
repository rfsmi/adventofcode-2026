use std::{collections::HashSet, iter::from_fn};

fn parse(input: &str) -> HashSet<(i32, i32)> {
    let mut result = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.char_indices() {
            if c == '#' {
                result.insert((x as i32, y as i32));
            }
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

pub fn solve(input: &str) -> usize {
    let map = parse(input);
    let mut squares = 0;
    for &(x, y) in &map {
        for s in 1..=i32::min(x, y) {
            if corners((x, y), (-s, 0)).all(|p| map.contains(&p)) {
                squares += 1;
            }
        }
    }
    squares
}

pub fn solve_2(input: &str) -> usize {
    let map = parse(input);
    let mut squares = 0;
    for &(x, y) in &map {
        for dx in 1..=x {
            for dy in 0..=y {
                if corners((x, y), (-dx, -dy)).all(|p| map.contains(&p)) {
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
                "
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
                "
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
