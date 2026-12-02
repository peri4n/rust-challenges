use itertools::Itertools;

use crate::aoc::Solution;

pub const INPUT: &str = include_str!("day2.txt");

pub struct Day2 {
    program: String
}

impl Solution for Day2 {
    type Fst = usize;
    type Snd = usize;

    fn parse(input: &str) -> Self {
        Self {
            program: input.trim().to_owned()
        }
    }

    fn fst(&self) -> Self::Fst {
        println!("start");
        let mut colors = colors().skip(1);
        let mut steps = 0;

        for instruction in self.program.chars() {
            steps += colors.position(|x| x == instruction).unwrap() + 1;
        }

        steps
    }

    fn snd(&self) -> Self::Snd {
        let mut counts = [0; 6];
        for instruction in self.program.chars() {
            counts[colors().position(|x| x == instruction).unwrap()] += 1;
        }

        let mut position = 0;
        let mut distance = 0;

        while let Some(steps) = (1..=6).rev().find(|steps| counts[(position + steps) % 6] > 0) {
            position = (position + steps) % 6;
            counts[position] -= 1;
            distance += steps;
        }

        distance
    }
}

fn colors() -> impl Iterator<Item = char> {
    "roygbv".chars().cycle()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn snd_examples() {
        assert_eq!(Day2::parse("rybryb").snd(), 32);
        assert_eq!(Day2::parse("vrvbvg").snd(), 33);
        assert_eq!(Day2::parse("groovyyoyo").snd(), 55);
        assert_eq!(Day2::parse("roygbvroygbvroygbv").snd(), 103);
    }

    #[test]
    fn solution() {
        let day = Day2::parse(INPUT);
        assert_eq!(day.fst(), 3341);
        assert_eq!(day.snd(), 5497);
    }
}
