#![feature(test)]

use std::fs;

use anyhow::{Ok, Result};
use itertools::Itertools;

fn main() -> Result<()> {
    let input = fs::read_to_string("./crates/day01/_data/input.txt")?;

    println!("Part 1 result is: {}", process_part_1(&input));
    println!("Part 2 result is: {}", process_part_2(&input));

    Ok(())
}

fn process_part_1(input: &str) -> String {
    get_sorted_by_count(input)
        .into_iter()
        .rev()
        .take(3)
        .product::<u64>()
        .to_string()
}

fn process_part_2(input: &str) -> String {
    get_sorted_by_count(input)
        .into_iter()
        .take(3)
        .product::<u64>()
        .to_string()
}

fn get_sorted_by_count(input: &str) -> Vec<u64> {
    input
        .lines()
        .filter_map(|line| line.parse::<u64>().ok())
        .sorted()
        .chunk_by(|i| *i)
        .into_iter()
        .map(|(i, g)| (i, g.count()))
        .sorted_by_key(|(_, c)| *c)
        .map(|(i, _)| i)
        .collect_vec()
}

#[cfg(test)]
mod tests {
    extern crate test;

    use crate::*;
    use rstest::*;
    use test::Bencher;

    const TEST_CASE: &str = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[fixture]
    fn input() -> String {
        fs::read_to_string("./_data/input.txt").unwrap_or_default()
    }

    #[rstest]
    #[case(TEST_CASE, "186276")]
    fn part_1_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(input));
    }

    #[rstest]
    #[case(TEST_CASE, "193050")]
    fn part_2_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(input));
    }

    #[rstest]
    #[case("145344468")]
    fn part_1_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(&input));
    }

    #[rstest]
    #[case("11290448")]
    fn part_2_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(&input));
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
