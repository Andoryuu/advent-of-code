#![feature(test)]

use std::{cmp::Ordering, fs, iter::once};

use anyhow::{Ok, Result, anyhow};
use itertools::Itertools;

fn main() -> Result<()> {
    let input = fs::read_to_string("./crates/day02/_data/input.txt")?;

    println!("Part 1 result is: {}", process_part_1(&input)?);
    println!("Part 2 result is: {}", process_part_2(&input)?);

    Ok(())
}

fn process_part_1(input: &str) -> Result<String> {
    Ok(measure(parse(input)?).to_string())
}

fn process_part_2(input: &str) -> Result<String> {
    let mut inst = parse(input)?;
    inst.sort_by(|&a, &b| {
        if a == b {
            Ordering::Equal
        } else if a == 0 || (a > b && b != 0) {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    });

    Ok(measure(inst).to_string())
}

fn measure(inst: Vec<usize>) -> usize {
    once(0)
        .chain(inst)
        .tuple_windows()
        .filter_map(|(a, b)| {
            (if a < b { Some(b) } else { b.checked_add(6) }).and_then(|b| b.checked_sub(a))
        })
        .sum::<usize>()
}

fn parse(input: &str) -> Result<Vec<usize>> {
    let line = input
        .lines()
        .find(|line| !line.is_empty())
        .ok_or(anyhow!("no instructions"))?;

    line.chars().map(color_index).collect()
}

fn color_index(c: char) -> Result<usize> {
    match c {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        x => Err(anyhow!("unknown color: {x}")),
    }
}

#[cfg(test)]
mod tests {
    extern crate test;

    use crate::*;
    use rstest::*;
    use test::Bencher;

    const TEST_CASE: &str = "";

    #[fixture]
    fn input() -> String {
        fs::read_to_string("./_data/input.txt").unwrap()
    }

    #[rstest]
    #[case("obbvb", "16")]
    #[case("roygbv", "11")]
    #[case("vbgyor", "30")]
    #[case("vvvvvv", "35")]
    fn part_1_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(input).unwrap());
    }

    #[rstest]
    #[case("rybryb", "32")]
    #[case("vrvbvg", "33")]
    #[case("groovyyoyo", "55")]
    #[case("roygbvroygbvroygbv", "103")]
    fn part_2_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(input).unwrap());
    }

    #[rstest]
    #[case("3958")]
    fn part_1_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(&input).unwrap());
    }

    #[rstest]
    #[case("6511")]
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
