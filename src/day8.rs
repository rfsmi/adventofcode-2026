use itertools::Itertools;

struct Prob<'i> {
    seed: &'i [u8],
    start: usize,
    len: usize,
}

impl Prob<'_> {
    fn get(&self, mut i: usize) -> u8 {
        let n = self.seed.len();
        while i >= n {
            // 1. Segment L (with length L) begins after the seed of length N
            //    and after all previous segments: i = N+(L-1)*L/2
            // 2. It is copied from L - 1 in reverse.

            // Given an index i, we can calculate which segment l_i it belongs
            // to by inverting 1.
            let l_i = (1 + (1 + 8 * (i - n)).isqrt()) / 2;
            // Running l_[i+1] back through 1. gives us the start of the next
            // segment.
            let s_ii = n + (l_i + 1) * l_i / 2 - 1;
            // The end of segment i is given by s_ii - 1; however far i is from
            // that is the source offset from l_i - 1.
            i = l_i - 1 + s_ii - 1 - i;
        }
        self.seed[i]
    }
}

fn parse(input: &str) -> Prob<'_> {
    let mut seed = None;
    let mut start = None;
    let mut length = None;
    for line in input.trim().lines() {
        let line = line.trim().split(' ').collect_vec();
        match &line[..] {
            &["Seed:", s] => seed = Some(s.as_bytes()),
            &["Password", "start:", i] => start = i.parse::<usize>().ok(),
            &["Password", "length:", i] => length = i.parse::<usize>().ok(),
            _ => panic!(),
        }
    }
    Prob {
        seed: seed.unwrap(),
        start: start.unwrap() - 1,
        len: length.unwrap(),
    }
}

pub fn solve(input: &str) -> String {
    let prob = parse(input);
    String::from_utf8((0..prob.len).map(|i| prob.get(prob.start + i)).collect()).unwrap()
}

pub fn solve_2(input: &str) -> String {
    let mut prob = parse(input);
    prob.start += 100000000000000;
    String::from_utf8((0..prob.len).map(|i| prob.get(prob.start + i)).collect()).unwrap()
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    const SAMPLE: &'static str = "
        Seed: abcde
        Password start: 60
        Password length: 8";

    #[test]
    fn test_sample() {
        assert_eq!(solve(SAMPLE), "dceacbed");
    }

    #[test]
    fn test_sample_2() {
        assert_eq!(solve_2(SAMPLE), "edebcaac");
    }
}
