pub const TILE_KINDS: usize = 34;

const HONORS: [&str; 7] = ["east", "south", "west", "north", "red", "green", "white"];

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct Tile(pub u8);

impl Tile {
    pub fn parse(name: &str) -> Option<Self> {
        if let Some(position) = HONORS.iter().position(|honor| *honor == name) {
            return Some(Self(27 + position as u8));
        }

        let mut chars = name.chars();
        let rank = chars.next()?.to_digit(10).filter(|rank| (1..=9).contains(rank))? as u8;
        let suit = match chars.next()? {
            'w' => 0,
            't' => 1,
            's' => 2,
            _ => return None,
        };

        chars.next().is_none().then_some(Self(suit * 9 + rank - 1))
    }

    pub fn name(self) -> String {
        match self.0 {
            0..=26 => format!("{}{}", self.0 % 9 + 1, ['w', 't', 's'][usize::from(self.0 / 9)]),
            _ => HONORS[usize::from(self.0 - 27)].to_string(),
        }
    }

    pub fn is_suited(self) -> bool {
        self.0 < 27
    }

    pub fn suit(self) -> Option<u8> {
        self.is_suited().then_some(self.0 / 9)
    }

    pub fn is_wind(self) -> bool {
        (27..31).contains(&self.0)
    }

    pub fn is_dragon(self) -> bool {
        (31..34).contains(&self.0)
    }

    pub fn all() -> impl Iterator<Item = Tile> {
        (0..TILE_KINDS as u8).map(Tile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_round_trip_through_their_names() {
        for tile in Tile::all() {
            assert_eq!(Tile::parse(&tile.name()), Some(tile));
        }
    }

    #[test]
    fn unknown_tiles_are_rejected() {
        for name in ["0w", "10t", "1x", "flower", "", "1ww"] {
            assert_eq!(Tile::parse(name), None, "{name}");
        }
    }
}
