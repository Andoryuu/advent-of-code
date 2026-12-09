use anyhow::anyhow;

use crate::components::direction::Direction;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile {
    Damaged,
    Obstructing,
    Vertical,
    Horizontal,
    TopRight,
    TopLeft,
    BottomRight,
    BottomLeft,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Tile::Obstructing),
            '.' => Ok(Tile::Damaged),
            '|' => Ok(Tile::Vertical),
            '-' => Ok(Tile::Horizontal),
            'F' => Ok(Tile::BottomRight),
            '7' => Ok(Tile::BottomLeft),
            'L' => Ok(Tile::TopRight),
            'J' => Ok(Tile::TopLeft),
            _ => Err(anyhow!("unknown tile: {value}")),
        }
    }
}

impl Tile {
    pub fn get_ms(self, pos: (usize, usize)) -> Option<usize> {
        pos.1
            .checked_mul(1_000)
            .and_then(|s| s.checked_add(pos.0))
            .and_then(|s| s.checked_add(1))
            .and_then(|s| {
                s.checked_mul(match self {
                    Tile::Damaged => 0,
                    Tile::Obstructing => 0,
                    Tile::Vertical => 2,
                    Tile::Horizontal => 3,
                    Tile::TopRight => 11,
                    Tile::TopLeft => 13,
                    Tile::BottomRight => 5,
                    Tile::BottomLeft => 7,
                })
            })
    }

    pub fn get_dir(&self) -> Option<[Direction; 2]> {
        match self {
            Tile::Damaged => None,
            Tile::Obstructing => None,
            Tile::Vertical => Some([Direction::Up, Direction::Down]),
            Tile::Horizontal => Some([Direction::Left, Direction::Right]),
            Tile::TopRight => Some([Direction::Up, Direction::Right]),
            Tile::TopLeft => Some([Direction::Up, Direction::Left]),
            Tile::BottomRight => Some([Direction::Down, Direction::Right]),
            Tile::BottomLeft => Some([Direction::Down, Direction::Left]),
        }
    }

    pub fn from_directions(dirs: [Direction; 2]) -> Option<Self> {
        match dirs {
            [Direction::Up, Direction::Up]
            | [Direction::Down, Direction::Down]
            | [Direction::Left, Direction::Left]
            | [Direction::Right, Direction::Right] => None,
            [Direction::Up, Direction::Down] | [Direction::Down, Direction::Up] => {
                Some(Tile::Vertical)
            }
            [Direction::Up, Direction::Left] | [Direction::Left, Direction::Up] => {
                Some(Tile::TopLeft)
            }
            [Direction::Up, Direction::Right] | [Direction::Right, Direction::Up] => {
                Some(Tile::TopRight)
            }
            [Direction::Down, Direction::Left] | [Direction::Left, Direction::Down] => {
                Some(Tile::BottomLeft)
            }
            [Direction::Down, Direction::Right] | [Direction::Right, Direction::Down] => {
                Some(Tile::BottomRight)
            }
            [Direction::Left, Direction::Right] | [Direction::Right, Direction::Left] => {
                Some(Tile::Horizontal)
            }
        }
    }
}
