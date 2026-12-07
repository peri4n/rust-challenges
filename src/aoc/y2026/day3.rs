use std::collections::HashSet;

use nom::{
    IResult,
    branch::alt,
    bytes::complete::tag,
    character::complete::newline,
    combinator::value,
    multi::{many1, separated_list1},
};

use crate::aoc::Solution;

pub const INPUT: &str = include_str!("day3.txt");

pub struct Day3 {
    trees: HashSet<(i32, i32)>,
}

impl Solution for Day3 {
    type Fst = u32;
    type Snd = usize;

    fn parse(input: &str) -> Self {
        let trees = separated_list1(newline, parse_row)(input)
            .expect("Unable to parse input")
            .1
            .iter()
            .enumerate()
            .flat_map(|(i, row)| {
                row.iter()
                    .enumerate()
                    .filter(|(_, cell)| **cell)
                    .map(move |(j, _)| (i as i32, j as i32))
            })
            .collect();
        Self { trees }
    }

    fn fst(&self) -> Self::Fst {
        let mut count = 0;
        for &(pi, pj) in &self.trees {
            for &(qi, qj) in &self.trees {
                if qi != pi || qj <= pj {
                    continue;
                }
                let d = qj - pj;
                if self.is_tree(pi + d, pj) && self.is_tree(pi + d, qj) {
                    count += 1;
                }
            }
        }
        count
    }

    fn snd(&self) -> Self::Snd {
        let mut count = 0;
        for &(pi, pj) in &self.trees {
            for &(qi, qj) in &self.trees {
                if (pi, pj) == (qi, qj) {
                    continue;
                }
                let (di, dj) = (qi - pi, qj - pj);
                if self.is_tree(pi - dj, pj + di) && self.is_tree(qi - dj, qj + di) {
                    count += 1;
                }
            }
        }
        count / 4
    }
}

impl Day3 {
    fn is_tree(&self, i: i32, j: i32) -> bool {
        self.trees.contains(&(i, j))
    }
}

fn parse_row(row: &str) -> IResult<&str, Vec<bool>> {
    many1(alt((value(false, tag(".")), value(true, tag("#")))))(row)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn solution() {
        let day = Day3::parse(INPUT);
        assert_eq!(day.fst(), 400);
        assert_eq!(day.snd(), 2228);
    }
}
