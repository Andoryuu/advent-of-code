#![feature(test)]

extern crate test;

mod components;

use std::{collections::VecDeque, fs, str::FromStr};

use anyhow::{Ok, Result, anyhow};
use itertools::{Itertools, repeat_n};
use rustc_hash::FxHashSet;

use crate::components::{Button, Microwave};

fn main() -> Result<()> {
    let input = fs::read_to_string("./crates/day05/_data/input.txt")?;

    println!("Part 1 result is: {}", process_part_1(&input)?);
    println!("Part 2 result is: {}", process_part_2(&input)?);

    Ok(())
}

fn process_part_1(input: &str) -> Result<String> {
    let buttons = parse(input)?;

    let applied = buttons
        .iter()
        .map(|b| vec![b])
        .chain(repeat_n(buttons.iter(), 2).multi_cartesian_product())
        .chain(repeat_n(buttons.iter(), 3).multi_cartesian_product())
        .map(|buttons| {
            buttons
                .into_iter()
                .try_fold(Microwave::new(), |m, b| m.try_apply(*b))
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(applied.into_iter().unique().sum::<usize>().to_string())
}

fn process_part_2(input: &str) -> Result<String> {
    let buttons = parse(input)?;

    let mut reached = FxHashSet::from_iter(vec![Microwave::new()]);
    let mut queue = VecDeque::from_iter(vec![Microwave::new()]);

    while let Some(next) = queue.pop_front() {
        for &button in buttons.iter() {
            let new = next.try_apply(button)?;
            if !reached.contains(&new) {
                reached.insert(new.clone());
                queue.push_back(new);
            }
        }
    }

    Ok(reached.into_iter().sum::<usize>().to_string())
}

fn parse(input: &str) -> Result<Vec<Button>> {
    input
        .lines()
        .find(|line| !line.is_empty())
        .ok_or(anyhow!("no buttons found"))?
        .split_ascii_whitespace()
        .map(Button::from_str)
        .collect::<Result<Vec<_>>>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use test::Bencher;

    const TEST_CASE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[fixture]
    fn input() -> String {
        fs::read_to_string("./_data/input.txt").unwrap()
    }

    #[rstest]
    #[case(TEST_CASE, "4268")]
    fn part_1_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(input).unwrap());
    }

    #[rstest]
    #[case(TEST_CASE, "35332647")]
    fn part_2_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(input).unwrap());
    }

    #[rstest]
    #[case("26341")]
    fn part_1_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(&input).unwrap());
    }

    #[rstest]
    #[case("40190719")]
    fn part_2_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(&input).unwrap());
    }

    #[bench]
    fn part_1_check_bench(b: &mut Bencher) {
        b.iter(|| process_part_1(TEST_CASE));
    }

    #[bench]
    fn part_1_control_bench(b: &mut Bencher) {
        let input = input();
        b.iter(|| process_part_1(&input));
    }

    #[bench]
    fn part_2_check_bench(b: &mut Bencher) {
        b.iter(|| process_part_2(TEST_CASE));
    }

    #[bench]
    fn part_2_control_bench(b: &mut Bencher) {
        let input = input();
        b.iter(|| process_part_2(&input));
    }
}
