#![feature(test)]

use std::fs;

use anyhow::{Ok, Result};
use itertools::Itertools;
use num::Integer;
use rustc_hash::FxHashSet;

fn main() -> Result<()> {
    let input = fs::read_to_string("./crates/day03/_data/input.txt")?;

    println!("Part 1 result is: {}", process_part_1(&input)?);
    println!("Part 2 result is: {}", process_part_2(&input)?);

    Ok(())
}

fn process_part_1(input: &str) -> Result<String> {
    let trees = parse(input);
    let tree_map: FxHashSet<_> = FxHashSet::from_iter(
        trees
            .iter()
            .flat_map(|(row, line)| line.iter().map(move |col| (*row, *col))),
    );

    let mut count = 0usize;

    for (init_row, line) in trees {
        for &init_col in line.iter() {
            for &next_col in line.iter().skip_while(|&&nc| nc <= init_col) {
                if let Some(next_row) = init_row
                    .checked_add(next_col)
                    .and_then(|c| c.checked_sub(init_col))
                    && tree_map.contains(&(next_row, init_col))
                    && tree_map.contains(&(next_row, next_col))
                {
                    count.inc();
                }
            }
        }
    }

    Ok(count.to_string())
}

fn process_part_2(input: &str) -> Result<String> {
    let trees = parse(input);
    let tree_map: FxHashSet<_> = FxHashSet::from_iter(
        trees
            .iter()
            .flat_map(|(row, line)| line.iter().map(move |col| (*row, *col))),
    );

    let mut count = 0usize;

    for (init_row, init_line) in trees.iter() {
        let init_row = *init_row;
        for (next_row, next_line) in trees.iter().skip_while(|(r, _)| *r < init_row) {
            let next_row = *next_row;
            for &init_col in init_line.iter() {
                for &next_col in next_line.iter().skip_while(|&&nc| nc <= init_col) {
                    if let Some(row_offset) = next_row.checked_sub(init_row)
                        && let Some(left_col) = init_col.checked_sub(row_offset)
                        && let Some(left_row) = init_row
                            .checked_add(next_col)
                            .and_then(|x| x.checked_sub(init_col))
                        && let Some(last_col) = next_col.checked_sub(row_offset)
                        && let Some(last_row) = left_row.checked_add(row_offset)
                        && tree_map.contains(&(last_row, last_col))
                        && tree_map.contains(&(left_row, left_col))
                    {
                        count.inc();
                    }
                }
            }
        }
    }

    Ok(count.to_string())
}

fn parse(input: &str) -> Vec<(usize, Vec<usize>)> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .enumerate()
        .filter_map(|(row, line)| {
            let trees = line
                .char_indices()
                .filter_map(move |(col, car)| if car == '#' { Some(col) } else { None })
                .collect_vec();

            if trees.is_empty() {
                None
            } else {
                Some((row, trees))
            }
        })
        .collect_vec()
}

#[cfg(test)]
mod tests {
    extern crate test;

    use crate::*;
    use rstest::*;
    use test::Bencher;

    const TEST_CASE_1: &str = "
.##..
.##.#
.....
#.##.
..##.";

    const TEST_CASE_2: &str = "
#.#.#
.....
#.#.#
.....
#.#.#";

    const TEST_CASE_3: &str = "
#####
#####
#####
#####
#####";

    const TEST_CASE_4: &str = "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

    const TEST_CASE_5: &str = "
#.###
.##.#
##.##
.#.#.
.##.#";

    const TEST_CASE_6: &str = "
#######
#######
#######
#######
#######
#######
#######";

    #[fixture]
    fn input() -> String {
        fs::read_to_string("./_data/input.txt").unwrap()
    }

    #[rstest]
    #[case(TEST_CASE_1, "2")]
    #[case(TEST_CASE_2, "5")]
    #[case(TEST_CASE_3, "30")]
    fn part_1_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(input).unwrap());
    }

    #[rstest]
    #[case(TEST_CASE_4, "6")]
    #[case(TEST_CASE_5, "5")]
    #[case(TEST_CASE_6, "196")]
    fn part_2_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(input).unwrap());
    }

    #[rstest]
    #[case("294")]
    fn part_1_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(&input).unwrap());
    }

    #[rstest]
    #[case("1317")]
    fn part_2_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(&input).unwrap());
    }

    #[bench]
    fn part_1_check_bench(b: &mut Bencher) {
        b.iter(|| process_part_1(TEST_CASE_1));
    }

    #[bench]
    fn part_1_control_bench(b: &mut Bencher) {
        let input = input();
        b.iter(|| process_part_1(&input));
    }

    #[bench]
    fn part_2_check_bench(b: &mut Bencher) {
        b.iter(|| process_part_2(TEST_CASE_4));
    }

    #[bench]
    fn part_2_control_bench(b: &mut Bencher) {
        let input = input();
        b.iter(|| process_part_2(&input));
    }
}
