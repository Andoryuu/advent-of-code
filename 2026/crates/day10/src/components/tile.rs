use anyhow::anyhow;

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Robot,
    Path,
    Crystal,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '#' => Ok(Tile::Crystal),
            '.' => Ok(Tile::Path),
            '@' => Ok(Tile::Robot),
            'S' => Ok(Tile::Shelter),
            x => Err(anyhow!("unknown tile: {x}")),
        }
    }
}
