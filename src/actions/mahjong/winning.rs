use crate::actions::mahjong::tile::{TILE_KINDS, Tile};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Meld {
    Triplet(Tile),
    Sequence(Tile),
}

#[derive(Clone, Debug)]
pub struct Decomposition {
    pub melds: Vec<Meld>,
    pub pair: Tile,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Counts(pub [u8; TILE_KINDS]);

impl Counts {
    pub fn from_tiles(tiles: &[Tile]) -> Option<Self> {
        let mut counts = Self([0; TILE_KINDS]);

        for tile in tiles {
            counts.0[usize::from(tile.0)] += 1;
            if counts.0[usize::from(tile.0)] > 4 {
                return None;
            }
        }

        Some(counts)
    }

    pub fn get(&self, tile: Tile) -> u8 {
        self.0[usize::from(tile.0)]
    }

    pub fn total(&self) -> u32 {
        self.0.iter().map(|count| u32::from(*count)).sum()
    }

    pub fn with(mut self, tile: Tile) -> Self {
        self.0[usize::from(tile.0)] += 1;
        self
    }

    pub fn without(mut self, tile: Tile) -> Self {
        self.0[usize::from(tile.0)] -= 1;
        self
    }
}

pub fn decompositions(counts: &Counts) -> Vec<Decomposition> {
    let mut found = Vec::new();

    for pair in Tile::all().filter(|tile| counts.get(*tile) >= 2) {
        let mut rest = *counts;
        rest.0[usize::from(pair.0)] -= 2;

        for melds in meld_sets(&rest, 0) {
            found.push(Decomposition { melds, pair });
        }
    }

    found
}

pub fn is_winning(counts: &Counts) -> bool {
    counts.total() % 3 == 2 && !decompositions(counts).is_empty()
}

fn meld_sets(counts: &Counts, from: usize) -> Vec<Vec<Meld>> {
    let Some(index) = (from..TILE_KINDS).find(|index| counts.0[*index] > 0) else {
        return vec![Vec::new()];
    };

    let tile = Tile(index as u8);
    let mut sets = Vec::new();

    if counts.0[index] >= 3 {
        let mut rest = *counts;
        rest.0[index] -= 3;
        for mut melds in meld_sets(&rest, index) {
            melds.insert(0, Meld::Triplet(tile));
            sets.push(melds);
        }
    }

    if tile.is_suited() && index % 9 <= 6 && counts.0[index + 1] > 0 && counts.0[index + 2] > 0 {
        let mut rest = *counts;
        rest.0[index] -= 1;
        rest.0[index + 1] -= 1;
        rest.0[index + 2] -= 1;
        for mut melds in meld_sets(&rest, index) {
            melds.insert(0, Meld::Sequence(tile));
            sets.push(melds);
        }
    }

    sets
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn counts(names: &[&str]) -> Counts {
        let tiles: Vec<Tile> = names.iter().map(|name| Tile::parse(name).unwrap()).collect();

        Counts::from_tiles(&tiles).unwrap()
    }

    const WINNING: [&str; 17] = [
        "1w", "2w", "3w", "4w", "5w", "6w", "7t", "8t", "9t", "2s", "2s", "2s", "east", "east", "east", "red", "red",
    ];

    #[test]
    fn a_five_melds_and_a_pair_hand_wins() {
        assert!(is_winning(&counts(&WINNING)));
    }

    #[test]
    fn changing_a_tile_breaks_the_win() {
        let mut hand = WINNING;
        hand[16] = "9w";

        assert!(!is_winning(&counts(&hand)));
    }

    #[test]
    fn seven_pairs_do_not_win() {
        let hand = [
            "1w", "1w", "2w", "2w", "3t", "3t", "4t", "4t", "5s", "5s", "6s", "6s", "east", "east", "red", "red",
            "green",
        ];

        assert!(!is_winning(&counts(&hand)));
    }

    #[test]
    fn sequences_do_not_cross_suits_or_honors() {
        let hand = [
            "8w", "9w", "1t", "2s", "3s", "4s", "5s", "6s", "7s", "east", "east", "east", "south", "south", "south",
            "red", "red",
        ];

        assert!(!is_winning(&counts(&hand)));
    }

    #[test]
    fn a_fifth_copy_of_a_tile_is_rejected() {
        let tiles = vec![Tile::parse("1w").unwrap(); 5];

        assert_eq!(Counts::from_tiles(&tiles), None);
    }

    #[test]
    fn every_decomposition_is_reported() {
        let hand = [
            "1w", "1w", "1w", "2w", "2w", "2w", "3w", "3w", "3w", "1t", "2t", "3t", "east", "east", "east", "red",
            "red",
        ];

        assert!(decompositions(&counts(&hand)).len() >= 2);
    }
}
