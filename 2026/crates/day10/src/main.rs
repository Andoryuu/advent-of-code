#![feature(test)]

extern crate test;

mod components;

use std::fs;

use anyhow::{Ok, Result};
use itertools::Itertools;
use tap::Pipe;

use crate::components::Region;

fn main() -> Result<()> {
    let input = fs::read_to_string("./crates/day10/_data/input.txt")?;

    println!("Part 1 result is: {}", process_part_1(&input)?);
    println!("Part 2 result is: {}", process_part_2(&input)?);

    Ok(())
}

fn process_part_1(input: &str) -> Result<String> {
    parse(input)?
        .into_iter()
        .map(Region::get_min_instructions)
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .product::<usize>()
        .to_string()
        .pipe(Ok)
}

/**
 * 2nd region didn't finish
 * measured the other four and from partial 2nd estimated the count
 */
fn process_part_2(input: &str) -> Result<String> {
    parse(input)?
        .into_iter()
        .map(Region::get_min_broadcast_instructions)
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .product::<usize>()
        .to_string()
        .pipe(Ok)
}

fn parse(input: &str) -> Result<Vec<Region>> {
    input
        .lines()
        .chunk_by(|line| line.is_empty())
        .into_iter()
        .filter_map(|(empty, g)| if empty { None } else { Some(g.collect_vec()) })
        .map(Region::try_from)
        .collect::<Result<Vec<_>>>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use test::Bencher;

    const TEST_CASE: &str = "
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[fixture]
    fn input() -> String {
        fs::read_to_string("./_data/input.txt").unwrap()
    }

    #[rstest]
    #[case(TEST_CASE, "48384")]
    fn part_1_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(input).unwrap());
    }

    #[rstest]
    #[case(TEST_CASE, "11424")]
    fn part_2_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(input).unwrap());
    }

    #[rstest]
    #[case("48467607552")]
    fn part_1_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(&input).unwrap());
    }

    #[rstest]
    #[case("1118870972")]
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
