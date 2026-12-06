#![feature(integer_casts)]
#![feature(test)]

extern crate test;

use std::{cmp::Reverse, collections::BinaryHeap, fs};

use anyhow::{Ok, Result, anyhow};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};

fn main() -> Result<()> {
    let input = fs::read_to_string("./crates/day06/_data/input.txt")?;

    println!("Part 1 result is: {}", process_part_1(&input)?);
    println!(
        "Part 2 result is: {}",
        process_part_2(&input, (47, 30), (29, 59), (56, 35), 2026)?
    );

    Ok(())
}

fn process_part_1(input: &str) -> Result<String> {
    let lights_map = parse(input)?;
    let (_, (map_a, map_b, map_c)) = get_maps(&lights_map)?;

    for (k, v) in map_a {
        if let Some(&b) = map_b.get(&k)
            && b == v
            && let Some(&c) = map_c.get(&k)
            && c == v
        {
            return Ok(k.to_string());
        }
    }

    Err(anyhow!("no center found"))
}

fn process_part_2(
    input: &str,
    id_1: (isize, isize),
    id_2: (isize, isize),
    id_3: (isize, isize),
    target: usize,
) -> Result<String> {
    let lights_map = parse(input)?;
    let ((_, corner_b, corner_c), (map_a, map_b, map_c)) = get_maps(&lights_map)?;

    let ((map_x_1, map_x_2), (map_y_1, map_y_2), width) = {
        let (b, c) = map_a
            .get(&corner_b)
            .and_then(|&b| map_a.get(&corner_c).map(|&c| (b, c)))
            .ok_or(anyhow!("corner not found"))?;
        if b == c {
            ((map_a.clone(), map_b), (map_a, map_c), b)
        } else if b > c {
            ((map_c.clone(), map_a), (map_c, map_b), c)
        } else {
            ((map_b.clone(), map_a), (map_b, map_c), b)
        }
    };

    let (l_1, l_2, l_3, t) = lights_map
        .keys()
        .filter(|&&k| k == 1 || k == 2 || k == 3 || k == target)
        .map(|k| {
            combine_at(&map_x_1, &map_x_2, k, width)
                .zip(combine_at(&map_y_1, &map_y_2, k, width))
                .map(|t| (*k, t))
                .ok_or(anyhow!("math overflow"))
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .sorted_by_key(|e| e.0)
        .map(|(_, t)| t)
        .collect_tuple()
        .ok_or(anyhow!("missing lights"))?;

    let (dir_x, dir_y) = {
        if l_1.0 != l_2.0 && l_1.1 != l_2.1 && id_1.0 != id_2.0 && id_1.1 != id_2.1 {
            (
                get_direction(l_1.0, l_2.0, id_1.0, id_2.0)?,
                get_direction(l_1.1, l_2.1, id_1.1, id_2.1)?,
            )
        } else if l_1.0 != l_3.0 && l_1.1 != l_3.1 && id_1.0 != id_3.0 && id_1.1 != id_3.1 {
            (
                get_direction(l_1.0, l_3.0, id_1.0, id_3.0)?,
                get_direction(l_1.1, l_3.1, id_1.1, id_3.1)?,
            )
        } else {
            (
                get_direction(l_2.0, l_3.0, id_2.0, id_3.0)?,
                get_direction(l_2.1, l_3.1, id_2.1, id_3.1)?,
            )
        }
    };

    let x =
        t.0.checked_sub(l_1.0)
            .and_then(|s| s.checked_mul(dir_x))
            .and_then(|s| s.checked_add(id_1.0))
            .ok_or(anyhow!("math overflow"))?;

    let y =
        t.1.checked_sub(l_1.1)
            .and_then(|s| s.checked_mul(dir_y))
            .and_then(|s| s.checked_add(id_1.1))
            .ok_or(anyhow!("math overflow"))?;

    Ok(format!("{x},{y}"))
}

fn parse(input: &str) -> Result<FxHashMap<usize, FxHashSet<usize>>> {
    let lights = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.split('-')
                .next_tuple()
                .and_then(|(a, b)| {
                    a.parse::<usize>().ok().zip(
                        b.split(',')
                            .map(|i| i.parse::<usize>().map_err(|e| e.into()))
                            .collect::<Result<Vec<_>>>()
                            .ok(),
                    )
                })
                .ok_or(anyhow!("invalid line: {line}"))
        })
        .collect::<Result<Vec<_>>>()?;

    let mut lights_map: FxHashMap<usize, FxHashSet<usize>> = FxHashMap::default();
    for (from, tos) in lights {
        lights_map
            .entry(from)
            .and_modify(|s| {
                tos.iter().for_each(|&t| {
                    s.insert(t);
                })
            })
            .or_insert_with(|| FxHashSet::from_iter(tos.iter().copied()));

        for to in tos {
            lights_map
                .entry(to)
                .and_modify(|s| {
                    s.insert(from);
                })
                .or_insert_with(|| FxHashSet::from_iter([from]));
        }
    }

    Ok(lights_map)
}

type LightsData = Result<(
    (usize, usize, usize),
    (
        FxHashMap<usize, usize>,
        FxHashMap<usize, usize>,
        FxHashMap<usize, usize>,
    ),
)>;

fn get_maps(lights_map: &FxHashMap<usize, FxHashSet<usize>>) -> LightsData {
    let (corner_a, corner_b, corner_c) = lights_map
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .take(3)
        .collect_tuple()
        .ok_or(anyhow!("wrong amount of corners"))?;

    let (map_a, map_b, map_c) = [corner_a, corner_b, corner_c]
        .into_iter()
        .map(|k| get_distances(k, lights_map))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .collect_tuple()
        .ok_or(anyhow!("wrong amount of maps"))?;

    Ok(((corner_a, corner_b, corner_c), (map_a, map_b, map_c)))
}

fn get_distances(
    start: usize,
    map: &FxHashMap<usize, FxHashSet<usize>>,
) -> Result<FxHashMap<usize, usize>> {
    let mut visited = FxHashMap::from_iter([(start, 0usize)]);
    let mut queue = BinaryHeap::from([Reverse((0usize, start))]);

    while let Some(Reverse((dist, val))) = queue.pop() {
        let ns = map.get(&val).ok_or(anyhow!("unknown value: {val}"))?;
        let new_dist = dist
            .checked_add(1)
            .ok_or(anyhow!("distance is too large"))?;

        for n in ns {
            if visited.contains_key(n) {
                continue;
            }

            visited.insert(*n, new_dist);
            queue.push(Reverse((new_dist, *n)));
        }
    }

    Ok(visited)
}

fn combine_at(
    map_1: &FxHashMap<usize, usize>,
    map_2: &FxHashMap<usize, usize>,
    key: &usize,
    width: usize,
) -> Option<isize> {
    map_1
        .get(key)
        .zip(map_2.get(key))
        .and_then(|(a, b)| a.checked_add(*b))
        .and_then(|s| s.checked_sub(width))
        .and_then(|s| s.checked_div(2))
        .and_then(|s| s.checked_cast::<isize>())
}

fn get_direction(t11: isize, t12: isize, t21: isize, t22: isize) -> Result<isize> {
    t11.checked_sub(t12)
        .map(|s| s.signum())
        .zip(t21.checked_sub(t22).map(|s| s.signum()))
        .map(|(a, b)| if a == b { 1 } else { -1 })
        .ok_or(anyhow!("math overflow"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use test::Bencher;

    const TEST_CASE: &str = "
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[fixture]
    fn input() -> String {
        fs::read_to_string("./_data/input.txt").unwrap()
    }

    #[rstest]
    #[case(TEST_CASE, "6")]
    fn part_1_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(input).unwrap());
    }

    #[rstest]
    #[case(TEST_CASE, "12,22")]
    fn part_2_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(
            expected,
            process_part_2(input, (11, 20), (10, 22), (12, 20), 7).unwrap()
        );
    }

    #[rstest]
    #[case("1533")]
    fn part_1_control(input: String, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(&input).unwrap());
    }

    #[rstest]
    #[case("44,37")]
    fn part_2_control(input: String, #[case] expected: &str) {
        assert_eq!(
            expected,
            process_part_2(&input, (47, 30), (29, 59), (56, 35), 2026).unwrap()
        );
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
        b.iter(|| process_part_2(TEST_CASE, (11, 20), (10, 22), (12, 20), 7));
    }

    #[bench]
    fn part_2_control_bench(b: &mut Bencher) {
        let input = input();
        b.iter(|| process_part_2(&input, (47, 30), (29, 59), (56, 35), 2026));
    }
}
