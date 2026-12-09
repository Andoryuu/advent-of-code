use std::{collections::VecDeque, str::FromStr};

use anyhow::{Result, anyhow};
use itertools::Itertools;
use rustc_hash::FxHashMap;
use tap::Pipe;

use crate::components::{Direction, Tile};

pub struct Board {
    tiles: FxHashMap<(usize, usize), Tile>,
}

impl FromStr for Board {
    type Err = anyhow::Error;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let tiles = input
            .lines()
            .filter(|line| !line.is_empty())
            .enumerate()
            .flat_map(|(row, line)| {
                line.char_indices()
                    .map(move |(col, char)| Tile::try_from(char).map(|t| ((row, col), t)))
            })
            .collect::<Result<Vec<_>>>()
            .map(FxHashMap::from_iter)?;

        Ok(Self { tiles })
    }
}

impl Board {
    pub fn insert_around(&self, x: usize, y: usize, queue: &mut VecDeque<(usize, usize)>) {
        if let Some(x) = x.checked_sub(1)
            && let Some(tile) = self.tiles.get(&(x, y))
            && Tile::Damaged == *tile
        {
            queue.push_back((x, y));
        }
        if let Some(x) = x.checked_add(1)
            && let Some(tile) = self.tiles.get(&(x, y))
            && Tile::Damaged == *tile
        {
            queue.push_back((x, y));
        }
        if let Some(y) = y.checked_sub(1)
            && let Some(tile) = self.tiles.get(&(x, y))
            && Tile::Damaged == *tile
        {
            queue.push_back((x, y));
        }
        if let Some(y) = y.checked_add(1)
            && let Some(tile) = self.tiles.get(&(x, y))
            && Tile::Damaged == *tile
        {
            queue.push_back((x, y));
        }
    }

    pub fn update(&mut self, x: usize, y: usize, tile: Tile) {
        self.tiles.insert((x, y), tile);
    }

    pub fn get_print_time(self) -> Result<String> {
        self.tiles
            .into_iter()
            .map(|(pos, t)| t.get_ms(pos).ok_or(anyhow!("math overflow")))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .sum::<usize>()
            .to_string()
            .pipe(Ok)
    }

    pub fn get_damaged_coords(&self) -> Vec<(usize, usize)> {
        self.tiles
            .iter()
            .filter(|(_, t)| Tile::Damaged == **t)
            .map(|(p, _)| *p)
            .collect_vec()
    }

    pub fn get_neighbor_dirs(&self, x: usize, y: usize) -> Option<[Direction; 2]> {
        let neighbs = [
            x.checked_add(1)
                .and_then(|s| self.tiles.get(&(s, y)))
                .and_then(|t| t.get_dir())
                .and_then(|[d1, d2]| {
                    if d1 == Direction::Up || d2 == Direction::Up {
                        Some(Direction::Down)
                    } else {
                        None
                    }
                }),
            x.checked_sub(1)
                .and_then(|s| self.tiles.get(&(s, y)))
                .and_then(|t| t.get_dir())
                .and_then(|[d1, d2]| {
                    if d1 == Direction::Down || d2 == Direction::Down {
                        Some(Direction::Up)
                    } else {
                        None
                    }
                }),
            y.checked_add(1)
                .and_then(|s| self.tiles.get(&(x, s)))
                .and_then(|t| t.get_dir())
                .and_then(|[d1, d2]| {
                    if d1 == Direction::Left || d2 == Direction::Left {
                        Some(Direction::Right)
                    } else {
                        None
                    }
                }),
            y.checked_sub(1)
                .and_then(|s| self.tiles.get(&(x, s)))
                .and_then(|t| t.get_dir())
                .and_then(|[d1, d2]| {
                    if d1 == Direction::Right || d2 == Direction::Right {
                        Some(Direction::Left)
                    } else {
                        None
                    }
                }),
        ]
        .into_iter()
        .flatten()
        .collect_vec();

        if neighbs.len() == 2 {
            neighbs.into_iter().collect_array::<2>()
        } else {
            neighbs
                .into_iter()
                .chain(self.get_damaged_neighbor_dirs(x, y))
                .collect_array::<2>()
        }
    }

    fn get_damaged_neighbor_dirs(&self, x: usize, y: usize) -> Vec<Direction> {
        [
            x.checked_add(1)
                .and_then(|s| self.tiles.get(&(s, y)))
                .and_then(|t| {
                    if Tile::Damaged == *t {
                        Some(Direction::Down)
                    } else {
                        None
                    }
                }),
            x.checked_sub(1)
                .and_then(|s| self.tiles.get(&(s, y)))
                .and_then(|t| {
                    if Tile::Damaged == *t {
                        Some(Direction::Up)
                    } else {
                        None
                    }
                }),
            y.checked_add(1)
                .and_then(|s| self.tiles.get(&(x, s)))
                .and_then(|t| {
                    if Tile::Damaged == *t {
                        Some(Direction::Right)
                    } else {
                        None
                    }
                }),
            y.checked_sub(1)
                .and_then(|s| self.tiles.get(&(x, s)))
                .and_then(|t| {
                    if Tile::Damaged == *t {
                        Some(Direction::Left)
                    } else {
                        None
                    }
                }),
        ]
        .into_iter()
        .flatten()
        .collect_vec()
    }
}
