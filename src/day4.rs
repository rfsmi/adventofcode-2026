use std::panic;

use itertools::Itertools;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

fn parse(input: &str) -> Vec<Vec<Option<Color>>> {
    use Color::*;
    let mut result = Vec::new();
    for line in input.trim().lines() {
        let entry = line
            .trim()
            .chars()
            .map(|c| match c {
                'r' => Some(Red),
                'o' => Some(Orange),
                'y' => Some(Yellow),
                'g' => Some(Green),
                'b' => Some(Blue),
                'v' => Some(Violet),
                '?' => None,
                _ => panic!("Unknown color {}", c),
            })
            .collect();
        result.push(entry);
    }
    result
}

fn cost(barcode: &[Option<Color>]) -> usize {
    // Find first prefix length n that generates the whole length
    (1..barcode.len())
        .find(|&n| {
            (0..n).all(|i| {
                (i..barcode.len())
                    .step_by(n)
                    .flat_map(|j| barcode[j])
                    .all_equal()
            })
        })
        .unwrap_or(barcode.len())
}

pub fn solve(input: &str) -> usize {
    parse(input).into_iter().map(|l| cost(&l)).sum()
}

pub fn solve_2(input: &str) -> usize {
    let barcode: Vec<_> = parse(input).into_iter().flatten().collect();
    cost(&barcode)
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    const SAMPLE: &'static str = "\
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???";

    const SAMPLE_2: &'static str = "\
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r";

    #[test]
    fn test_sample() {
        assert_eq!(solve(SAMPLE), 16);
    }

    #[test]
    fn test_sample_2() {
        assert_eq!(solve_2(SAMPLE_2), 16);
    }
}
