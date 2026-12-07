#![feature(test)]

extern crate test;

mod components;

use std::{collections::VecDeque, fs, str::FromStr};

use anyhow::{Ok, Result, anyhow};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

use crate::components::RawLocation;

fn main() -> Result<()> {
    let input = fs::read_to_string("./crates/day07/_data/input.txt")?;

    println!("Part 1 result is: {}", process_part_1(&input)?);
    println!("Part 2 result is: {}", process_part_2(&input)?);

    Ok(())
}

fn process_part_1(input: &str) -> Result<String> {
    let locations = parse(input, "SHOVEL")?;

    locations
        .get("SHOVEL")
        .map(|(x, y)| format!("{x},{y}"))
        .ok_or(anyhow!("shovel not found"))
}

fn process_part_2(input: &str) -> Result<String> {
    let locations = parse(input, "X")?;

    locations
        .get("X")
        .map(|(x, y)| format!("{x},{y}"))
        .ok_or(anyhow!("shovel not found"))
}

fn parse(input: &str, target: &str) -> Result<FxHashMap<String, (isize, isize)>> {
    let raw_locations = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(RawLocation::from_str)
        .collect::<Result<Vec<_>>>()?;

    let mut tracking = FxHashSet::from_iter([target.to_owned()]);
    let mut queue = VecDeque::from_iter([target.to_owned()]);
    let mut resolved = FxHashMap::from_iter(raw_locations.iter().filter_map(|l| match l {
        RawLocation::Exact(n, y) => Some((n.to_owned(), *y)),
        _ => None,
    }));

    while let Some(next) = queue.pop_front() {
        if resolved.contains_key(target) {
            break;
        }

        dbg!(&queue);

        tracking.remove(&next);

        let next_locs = raw_locations
            .iter()
            .filter(|l| {
                (match l {
                    RawLocation::Exact(n, _) => n.to_owned(),
                    RawLocation::From(n, _, _) => n.to_owned(),
                    RawLocation::Between(n, _, _) => n.to_owned(),
                }) == next
            })
            .collect_vec();

        for next_loc in next_locs {
            match next_loc {
                RawLocation::Exact(n, y) => {
                    resolved.insert(n.to_owned(), *y);
                }
                RawLocation::From(n, (x, y), on) => {
                    if let Some((on_x, on_y)) = resolved.get(on) {
                        let x = on_x.checked_add(*x).ok_or(anyhow!("math overflow"))?;
                        let y = on_y.checked_add(*y).ok_or(anyhow!("math overflow"))?;

                        resolved.insert(n.to_owned(), (x, y));
                    } else {
                        if !tracking.contains(on) {
                            queue.push_back(on.to_owned());
                            tracking.insert(on.to_owned());
                        }

                        if !tracking.contains(n) {
                            queue.push_back(n.to_owned());
                            tracking.insert(n.to_owned());
                        }
                    }
                }
                RawLocation::Between(n, on1, on2) => {
                    let on1_loc = resolved.get(on1);
                    let on2_loc = resolved.get(on2);

                    if on1_loc.is_none() && !tracking.contains(on1) {
                        queue.push_back(on1.to_owned());
                        tracking.insert(on1.to_owned());
                    }

                    if on2_loc.is_none() && !tracking.contains(on2) {
                        queue.push_back(on2.to_owned());
                        tracking.insert(on2.to_owned());
                    }

                    if let Some((on1_x, on1_y)) = on1_loc
                        && let Some((on2_x, on2_y)) = on2_loc
                    {
                        let x = on1_x
                            .checked_add(*on2_x)
                            .and_then(|s| s.checked_div(2))
                            .ok_or(anyhow!("math overflow"))?;
                        let y = on1_y
                            .checked_add(*on2_y)
                            .and_then(|s| s.checked_div(2))
                            .ok_or(anyhow!("math overflow"))?;

                        resolved.insert(n.to_owned(), (x, y));
                    } else {
                        if !tracking.contains(n) {
                            queue.push_back(n.to_owned());
                            tracking.insert(n.to_owned());
                        }
                    }
                }
            }
        }

        if resolved.contains_key(&next) {
            continue;
        }

        for loc in raw_locations.iter() {
            match loc {
                RawLocation::Exact(_, _) => {}
                RawLocation::From(n, (x, y), on) => {
                    if *on != next {
                        continue;
                    }

                    if let Some((n_x, n_y)) = resolved.get(n) {
                        let x = n_x.checked_sub(*x).ok_or(anyhow!("math overflow"))?;
                        let y = n_y.checked_sub(*y).ok_or(anyhow!("math overflow"))?;

                        resolved.insert(on.to_owned(), (x, y));
                    } else {
                        if !tracking.contains(n) {
                            queue.push_back(n.to_owned());
                            tracking.insert(n.to_owned());
                        }
                    }
                }
                RawLocation::Between(n, on1, on2) => {
                    if *on1 != next && *on2 != next {
                        continue;
                    }

                    if *on1 == next {
                        let on2_loc = resolved.get(on2);
                        let n_loc = resolved.get(n);

                        if on2_loc.is_none() && !tracking.contains(on2) {
                            queue.push_back(on2.to_owned());
                            tracking.insert(on2.to_owned());
                        }

                        if n_loc.is_none() && !tracking.contains(n) {
                            queue.push_back(n.to_owned());
                            tracking.insert(n.to_owned());
                        }

                        if let Some((on2_x, on2_y)) = on2_loc
                            && let Some((n_x, n_y)) = n_loc
                        {
                            let x = n_x
                                .checked_mul(2)
                                .and_then(|s| s.checked_sub(*on2_x))
                                .ok_or(anyhow!("math overflow"))?;

                            let y = n_y
                                .checked_mul(2)
                                .and_then(|s| s.checked_sub(*on2_y))
                                .ok_or(anyhow!("math overflow"))?;

                            resolved.insert(next.to_owned(), (x, y));
                        }
                    } else if *on2 == next {
                        let on1_loc = resolved.get(on1);
                        let n_loc = resolved.get(n);

                        if on1_loc.is_none() && !tracking.contains(on1) {
                            queue.push_back(on1.to_owned());
                            tracking.insert(on1.to_owned());
                        }

                        if n_loc.is_none() && !tracking.contains(n) {
                            queue.push_back(n.to_owned());
                            tracking.insert(n.to_owned());
                        }

                        if let Some((on1_x, on1_y)) = on1_loc
                            && let Some((n_x, n_y)) = n_loc
                        {
                            let x = n_x
                                .checked_mul(2)
                                .and_then(|s| s.checked_sub(*on1_x))
                                .ok_or(anyhow!("math overflow"))?;

                            let y = n_y
                                .checked_mul(2)
                                .and_then(|s| s.checked_sub(*on1_y))
                                .ok_or(anyhow!("math overflow"))?;

                            resolved.insert(next.to_owned(), (x, y));
                        }
                    }
                }
            }
        }

        if !tracking.contains(&next) {
            queue.push_back(next.to_owned());
            tracking.insert(next.to_owned());
        }
    }

    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use test::Bencher;

    const TEST_CASE: &str = "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[fixture]
    fn input() -> String {
        fs::read_to_string("./_data/input.txt").unwrap()
    }

    #[rstest]
    #[case(TEST_CASE, "10185,13797")]
    fn part_1_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(input).unwrap());
    }

    #[rstest]
    #[case("19154,14022")]
    fn part_1_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(&input).unwrap());
    }

    #[rstest]
    #[case("")]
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
    fn part_2_control_bench(b: &mut Bencher) {
        let input = input();
        b.iter(|| process_part_2(&input));
    }
}
