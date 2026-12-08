#![feature(test)]

extern crate test;

use std::fs;

use anyhow::{Ok, Result, anyhow};
use itertools::Itertools;
use tap::Pipe;

fn main() -> Result<()> {
    let input = fs::read_to_string("./crates/day08/_data/input.txt")?;

    println!("Part 1 result is: {}", process_part_1(&input)?);
    println!("Part 2 result is: {}", process_part_2(&input)?);

    Ok(())
}

fn process_part_1(input: &str) -> Result<String> {
    let (seed, start, length) = parse(input)?;

    let mut field = seed;
    let target_size = start.checked_add(length).ok_or(anyhow!("math overflow"))?;

    let mut n = 0usize;
    while field.len() < target_size {
        let bound = n.checked_mul(2).ok_or(anyhow!("math overflow"))?;
        let mut append = field
            .get(n..=bound)
            .ok_or(anyhow!("out of bounds"))?
            .iter()
            .copied()
            .rev()
            .collect_vec();

        field.append(&mut append);
        n = n.checked_add(1).ok_or(anyhow!("math overflow"))?;
    }

    let from = start.checked_sub(1).ok_or(anyhow!("math overflow"))?;
    let to = start
        .checked_add(length)
        .and_then(|s| s.checked_sub(1))
        .ok_or(anyhow!("math overflow"))?;

    field
        .get(from..to)
        .ok_or(anyhow!("out of bounds"))?
        .iter()
        .collect::<String>()
        .pipe(Ok)
}

fn process_part_2(input: &str) -> Result<String> {
    let extra_start = 100_000_000_000_000usize;

    let (seed, start, length) = parse(input)?;

    let seed_offset = seed.len();
    let start = start
        .checked_add(extra_start)
        .ok_or(anyhow!("math overflow"))?;

    let origins = (0..length)
        .map(|o| {
            start
                .checked_add(o)
                .ok_or(anyhow!("math overflow"))
                .and_then(|s| get_origin(s, seed_offset))
        })
        .collect::<Result<Vec<_>>>()?;

    origins
        .into_iter()
        .map(|o| {
            o.checked_sub(1)
                .and_then(|s| seed.get(s))
                .ok_or(anyhow!("out of bounds"))
        })
        .collect::<Result<String>>()?
        .pipe(Ok)
}

fn parse(input: &str) -> Result<(Vec<char>, usize, usize)> {
    let (raw_seed, raw_start, raw_length) = input
        .lines()
        .filter(|line| !line.is_empty())
        .filter_map(|line| line.split_once(':'))
        .map(|(_, d)| d.trim())
        .take(3)
        .collect_tuple()
        .ok_or(anyhow!("missing data"))?;

    let seed = raw_seed.chars().collect_vec();
    let start = raw_start.parse::<usize>()?;
    let length = raw_length.parse::<usize>()?;

    Ok((seed, start, length))
}

fn get_origin(mut pos: usize, offset: usize) -> Result<usize> {
    while pos > offset {
        let new_pos = pos.checked_sub(offset).ok_or(anyhow!("math overflow"))?;
        pos = get_previous(new_pos);
    }

    Ok(pos)
}

fn get_previous(offset_pos: usize) -> usize {
    let offset_pos = offset_pos as f64;

    let raw = (((offset_pos * 8f64) + 1f64).sqrt() - 1f64) / 2f64;
    let step = raw.ceil();
    let step_offset = ((raw + 1f64 - step) * step).round();
    let prev_pos = step + step - step_offset;

    prev_pos as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use test::Bencher;

    const TEST_CASE: &str = "
Seed: abcde
Password start: 60
Password length: 8";

    #[fixture]
    fn input() -> String {
        fs::read_to_string("./_data/input.txt").unwrap()
    }

    #[rstest]
    #[case(TEST_CASE, "dceacbed")]
    fn part_1_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(input).unwrap());
    }

    #[rstest]
    #[case(TEST_CASE, "edebcaac")]
    fn part_2_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(input).unwrap());
    }

    #[rstest]
    #[case("stbgfjqgvstqfjvs")]
    fn part_1_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(&input).unwrap());
    }

    #[rstest]
    #[case("gfjvvgqtbjvstbgf")]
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
