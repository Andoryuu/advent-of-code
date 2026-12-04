#![feature(test)]

use std::fs;

use anyhow::{Ok, Result, anyhow};
use indicatif::ProgressIterator;
use itertools::Itertools;
use num::Integer;

fn main() -> Result<()> {
    let input = fs::read_to_string("./crates/day04/_data/input.txt")?;

    println!("Part 1 result is: {}", process_part_1(&input)?);
    println!("Part 2 result is: {}", process_part_2(&input)?);

    Ok(())
}

fn process_part_1(input: &str) -> Result<String> {
    input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| (1..=line.len()).find(|&i| can_instruct(line, i)))
        .collect::<Option<Vec<_>>>()
        .map(|list| list.into_iter().sum::<usize>().to_string())
        .ok_or(anyhow!("some barcodes could not be parsed"))
}

fn process_part_2(input: &str) -> Result<String> {
    let code = input
        .lines()
        .filter(|line| !line.is_empty())
        .collect::<String>();

    for i in (1..=code.len()).progress_count(code.len() as u64) {
        if can_instruct(&code, i) {
            return Ok(i.to_string());
        }
    }

    Err(anyhow!("no instructions found"))
}

fn can_instruct(line: &str, instr_len: usize) -> bool {
    line.char_indices()
        .filter_map(|(ix, c)| {
            if c == '?' {
                None
            } else {
                Some((ix.mod_floor(&instr_len), c))
            }
        })
        .unique()
        .map(|(ix, _)| ix)
        .duplicates()
        .next()
        .is_none()
}

#[cfg(test)]
mod tests {
    extern crate test;

    use crate::*;
    use rstest::*;
    use test::Bencher;

    const TEST_CASE: &str = "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const TEST_CASE_2: &str = "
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

    #[fixture]
    fn input() -> String {
        fs::read_to_string("./_data/input.txt").unwrap()
    }

    #[rstest]
    #[case(TEST_CASE, "16")]
    fn part_1_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(input).unwrap());
    }

    #[rstest]
    #[case(TEST_CASE_2, "16")]
    fn part_2_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(input).unwrap());
    }

    #[rstest]
    #[case("7993")]
    fn part_1_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(&input).unwrap());
    }

    #[rstest]
    #[case("1709")]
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
        b.iter(|| process_part_2(TEST_CASE_2));
    }

    #[bench]
    fn part_2_control_bench(b: &mut Bencher) {
        let input = input();
        b.iter(|| process_part_2(&input));
    }
}
