use std::{cmp::Ordering, collections::HashMap};

use crate::aoc::Solution;
use itertools::Itertools;

pub const INPUT: &str = include_str!("day1.txt");

pub struct Day1 {
    counts: HashMap<u32, usize>,
}

impl Solution for Day1 {
    type Fst = u32;
    type Snd = u32;

    fn parse(input: &str) -> Self {
        let numbers = input.lines().map(|e| e.parse::<u32>().unwrap());

        let mut counts = HashMap::new();
        for n in numbers {
            counts.entry(n).and_modify(|e| *e += 1).or_insert(1);
        }

        Self { counts }
    }

    fn fst(&self) -> Self::Fst {
        mult_last_three(&self.counts, |a, b| b.cmp(a))
    }

    fn snd(&self) -> Self::Snd {
        mult_last_three(&self.counts, Ord::cmp)
    }
}

fn mult_last_three<F>(counts: &HashMap<u32, usize>, mut cmp: F) -> u32
where
    F: FnMut(&usize, &usize) -> Ordering,
{
    counts
        .iter()
        .sorted_by(|a, b| cmp(a.1, b.1))
        .take(3)
        .fold(1, |a, (k, _)| a * k)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn solution() {
        let day = Day1::parse(INPUT);
        assert_eq!(day.fst(), 114404778);
        assert_eq!(day.snd(), 301848182);
    }
}
