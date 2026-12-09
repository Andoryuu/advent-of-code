#![feature(test)]

extern crate test;

mod components;

use std::{collections::VecDeque, fs, str::FromStr};

use anyhow::{Ok, Result};

use crate::components::{Board, Tile};

fn main() -> Result<()> {
    let input = fs::read_to_string("./crates/day09/_data/input.txt")?;

    println!("Part 1 result is: {}", process_part_1(&input)?);
    println!("Part 2 result is: {}", process_part_2(&input)?);

    Ok(())
}

fn process_part_1(input: &str) -> Result<String> {
    let mut board = Board::from_str(input)?;
    let mut queue = VecDeque::from_iter(board.get_damaged_coords());

    while let Some((x, y)) = queue.pop_front() {
        if let Some(dirs) = board.get_neighbor_dirs(x, y)
            && let Some(tile) = Tile::from_directions(dirs)
        {
            board.update(x, y, tile);
            board.insert_around(x, y, &mut queue);
        }
    }

    board.get_print_time()
}

fn process_part_2(_input: &str) -> Result<String> {
    Ok("".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;
    use test::Bencher;

    const TEST_CASE: &str = "
...#..
......
F...F.
L..7..
......
...#..";

    const TEST_CASE_2: &str = "
F-7
|#|
L-J";

    const TEST_CASE_3: &str = "
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[fixture]
    fn input() -> String {
        fs::read_to_string("./_data/input.txt").unwrap()
    }

    #[rstest]
    #[case(TEST_CASE, "290521")]
    #[case(TEST_CASE_2, "50104")]
    #[case(TEST_CASE_3, "1853455")]
    fn part_1_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_1(input).unwrap());
    }

    #[rstest]
    #[case(TEST_CASE, "662985")]
    #[case(TEST_CASE_3, "2663193")]
    fn part_2_check(#[case] input: &str, #[case] expected: &str) {
        assert_eq!(expected, process_part_2(input).unwrap());
    }

    #[rstest]
    #[case("7942478303")]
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
    fn part_2_check_bench(b: &mut Bencher) {
        b.iter(|| process_part_2(TEST_CASE));
    }

    #[bench]
    fn part_2_control_bench(b: &mut Bencher) {
        let input = input();
        b.iter(|| process_part_2(&input));
    }
}
