use std::{cmp::Reverse, collections::BinaryHeap};

use anyhow::{Result, anyhow};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};
use tap::Pipe;

use crate::components::Tile;

pub struct Region {
    tiles: FxHashMap<(usize, usize), Tile>,
    robots: Vec<(usize, usize)>,
}

impl TryFrom<Vec<&str>> for Region {
    type Error = anyhow::Error;

    fn try_from(value: Vec<&str>) -> Result<Self, Self::Error> {
        let mut tiles = value
            .into_iter()
            .enumerate()
            .flat_map(|(row, line)| {
                line.char_indices()
                    .map(move |(col, c)| Tile::try_from(c).map(|t| ((row, col), t)))
            })
            .collect::<Result<Vec<_>>>()
            .map(FxHashMap::from_iter)?;

        let robots = tiles
            .iter()
            .filter_map(|(pos, t)| if Tile::Robot == *t { Some(*pos) } else { None })
            .collect_vec();

        for robot in robots.iter() {
            tiles.insert(*robot, Tile::Path);
        }

        Ok(Self { tiles, robots })
    }
}

impl Region {
    pub fn get_min_broadcast_instructions(self) -> Result<usize> {
        let mut visited =
            FxHashSet::from_iter([self.robots.iter().flat_map(|r| [r.0, r.1]).collect_vec()]);
        let mut queue = BinaryHeap::from([Reverse((
            0usize,
            self.robots.iter().map(|p| (false, *p)).collect_vec(),
        ))]);

        while let Some(Reverse((dist, val))) = queue.pop() {
            let new_dist = dist
                .checked_add(1)
                .ok_or(anyhow!("distance is too large"))?;

            let positions = val.iter().map(|(_, p)| *p).collect_vec();

            for v in self.get_neighs_parallel(positions) {
                let new_val = v
                    .into_iter()
                    .zip(val.iter())
                    .map(|((t, p), cur)| {
                        if Tile::Crystal == t {
                            *cur
                        } else {
                            (Tile::Shelter == t, p)
                        }
                    })
                    .collect_vec();

                if new_val.iter().all(|(s, _)| *s) {
                    return Ok(new_dist);
                }

                let new_positions = new_val.iter().flat_map(|(_, p)| [p.0, p.1]).collect_vec();
                if visited.contains(&new_positions) {
                    continue;
                }

                visited.insert(new_positions);
                queue.push(Reverse((new_dist, new_val)));
            }
        }

        Err(anyhow!("no path found"))
    }

    pub fn get_min_instructions(self) -> Result<usize> {
        self.robots
            .iter()
            .map(|&r| Region::get_min_instructions_single(&self, r))
            .collect::<Result<Vec<_>>>()?
            .into_iter()
            .sum::<usize>()
            .pipe(Ok)
    }

    fn get_min_instructions_single(&self, robot: (usize, usize)) -> Result<usize> {
        let mut visited = FxHashSet::from_iter([robot]);
        let mut queue = BinaryHeap::from([Reverse((0usize, robot))]);

        while let Some(Reverse((dist, val))) = queue.pop() {
            let new_dist = dist
                .checked_add(1)
                .ok_or(anyhow!("distance is too large"))?;

            for (t, p) in self.get_neighs(val) {
                if visited.contains(&p) {
                    continue;
                }

                if Tile::Shelter == t {
                    return Ok(new_dist);
                }

                if Tile::Path == t {
                    visited.insert(p);
                    queue.push(Reverse((new_dist, p)));
                }
            }
        }

        Err(anyhow!("no path found"))
    }

    fn get_neighs(&self, (x, y): (usize, usize)) -> Vec<(Tile, (usize, usize))> {
        [
            x.checked_add(1)
                .and_then(|x| self.tiles.get(&(x, y)).map(|&t| (t, (x, y)))),
            x.checked_sub(1)
                .and_then(|x| self.tiles.get(&(x, y)).map(|&t| (t, (x, y)))),
            y.checked_add(1)
                .and_then(|y| self.tiles.get(&(x, y)).map(|&t| (t, (x, y)))),
            y.checked_sub(1)
                .and_then(|y| self.tiles.get(&(x, y)).map(|&t| (t, (x, y)))),
        ]
        .into_iter()
        .flatten()
        .collect_vec()
    }

    fn get_neighs_parallel(&self, pos: Vec<(usize, usize)>) -> Vec<Vec<(Tile, (usize, usize))>> {
        [
            pos.iter()
                .map(|(x, y)| {
                    x.checked_add(1)
                        .and_then(|x| self.tiles.get(&(x, *y)).map(|&t| (t, (x, *y))))
                })
                .collect::<Option<Vec<_>>>(),
            pos.iter()
                .map(|(x, y)| {
                    x.checked_sub(1)
                        .and_then(|x| self.tiles.get(&(x, *y)).map(|&t| (t, (x, *y))))
                })
                .collect::<Option<Vec<_>>>(),
            pos.iter()
                .map(|(x, y)| {
                    y.checked_add(1)
                        .and_then(|y| self.tiles.get(&(*x, y)).map(|&t| (t, (*x, y))))
                })
                .collect::<Option<Vec<_>>>(),
            pos.iter()
                .map(|(x, y)| {
                    y.checked_sub(1)
                        .and_then(|y| self.tiles.get(&(*x, y)).map(|&t| (t, (*x, y))))
                })
                .collect::<Option<Vec<_>>>(),
        ]
        .into_iter()
        .flatten()
        .collect_vec()
    }
}
