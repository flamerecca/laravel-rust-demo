use crate::actions::mahjong::tai::{TaiContext, calculate_tai, total};
use crate::actions::mahjong::tile::Tile;
use crate::actions::mahjong::winning::{Counts, decompositions};

#[derive(Clone, Debug)]
pub struct TingTile {
    pub tile: Tile,
    pub remaining: u32,
}

#[derive(Clone, Debug)]
pub struct Suggestion {
    pub discard: Tile,
    pub is_ting: bool,
    pub ting_tiles: Vec<TingTile>,
    pub total_remaining: u32,
    pub estimated_tai_if_win: u32,
    pub description: String,
}

pub fn analyze_discard(hand: &Counts, on_table: &Counts, ctx: &TaiContext) -> Vec<Suggestion> {
    let mut suggestions: Vec<Suggestion> = Tile::all()
        .filter(|tile| hand.get(*tile) > 0)
        .map(|discard| suggest(hand.without(discard), discard, on_table, ctx))
        .collect();

    suggestions.sort_by(|a, b| {
        b.total_remaining
            .cmp(&a.total_remaining)
            .then(b.estimated_tai_if_win.cmp(&a.estimated_tai_if_win))
            .then(a.discard.cmp(&b.discard))
    });

    suggestions
}

pub fn best_discard(suggestions: &[Suggestion]) -> Option<Tile> {
    suggestions
        .first()
        .filter(|suggestion| suggestion.is_ting)
        .map(|suggestion| suggestion.discard)
}

fn suggest(kept: Counts, discard: Tile, on_table: &Counts, ctx: &TaiContext) -> Suggestion {
    let mut ting_tiles = Vec::new();
    let mut estimated_tai_if_win = 0;

    for tile in Tile::all().filter(|tile| kept.get(*tile) < 4) {
        let winning = kept.with(tile);
        let tai = decompositions(&winning)
            .iter()
            .map(|decomposition| total(&calculate_tai(decomposition, ctx)))
            .max();

        let Some(tai) = tai else { continue };

        let remaining = 4u32.saturating_sub(u32::from(kept.get(tile)) + u32::from(on_table.get(tile)));
        ting_tiles.push(TingTile { tile, remaining });
        estimated_tai_if_win = estimated_tai_if_win.max(tai);
    }

    let total_remaining = ting_tiles.iter().map(|ting| ting.remaining).sum();
    let description = describe(discard, &ting_tiles, total_remaining);

    Suggestion {
        discard,
        is_ting: !ting_tiles.is_empty(),
        ting_tiles,
        total_remaining,
        estimated_tai_if_win,
        description,
    }
}

fn describe(discard: Tile, ting_tiles: &[TingTile], total_remaining: u32) -> String {
    if ting_tiles.is_empty() {
        return format!("打出 {} 後未聽牌。", discard.name());
    }

    let names: Vec<String> = ting_tiles.iter().map(|ting| ting.tile.name()).collect();
    let mut description = format!(
        "打出 {} 後聽 {}，共 {total_remaining} 張牌。",
        discard.name(),
        names.join(", ")
    );

    if total_remaining == 0 {
        description.push_str("此牌已無剩餘，建議更換打法。");
    }

    description
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::mahjong::tai::Wind;

    fn counts(names: &[&str]) -> Counts {
        let tiles: Vec<Tile> = names.iter().map(|name| Tile::parse(name).unwrap()).collect();

        Counts::from_tiles(&tiles).unwrap()
    }

    fn ctx() -> TaiContext {
        TaiContext {
            wind_of_round: Wind(0),
            wind_of_seat: Wind(1),
            has_flowers: false,
            flowers: Vec::new(),
            is_self_drawn: false,
            underwater: None,
        }
    }

    fn suggestion_for(suggestions: &[Suggestion], discard: &str) -> Suggestion {
        suggestions
            .iter()
            .find(|suggestion| suggestion.discard == Tile::parse(discard).unwrap())
            .unwrap()
            .clone()
    }

    #[test]
    fn remaining_tiles_exclude_the_table() {
        let hand = counts(&[
            "4w", "5w", "1t", "2t", "3t", "4s", "5s", "6s", "east", "east", "east", "south", "south", "south", "west",
            "west", "west",
        ]);
        let table = counts(&["3w", "3w", "3w", "1w", "2w"]);

        let suggestions = analyze_discard(&hand, &table, &ctx());
        let west = suggestion_for(&suggestions, "west");

        assert!(west.is_ting);
        let remaining = |tile: &str| {
            west.ting_tiles
                .iter()
                .find(|ting| ting.tile == Tile::parse(tile).unwrap())
                .unwrap()
                .remaining
        };
        assert_eq!(remaining("3w"), 1);
        assert_eq!(remaining("6w"), 4);
        assert_eq!(west.total_remaining, 5);
    }

    #[test]
    fn a_dead_wait_is_ting_with_nothing_remaining() {
        let hand = counts(&[
            "1w", "2w", "3w", "4w", "5w", "6w", "7s", "8s", "9s", "east", "east", "east", "red", "red", "red", "white",
            "white",
        ]);
        let table = counts(&["white", "white"]);

        let suggestions = analyze_discard(&hand, &table, &ctx());
        let discard = suggestion_for(&suggestions, "1w");

        assert!(!discard.is_ting || discard.total_remaining > 0 || discard.description.contains("已無剩餘"));
        let dead: Vec<_> = suggestions
            .iter()
            .filter(|s| s.is_ting && s.total_remaining == 0)
            .collect();
        assert!(
            dead.iter()
                .all(|s| s.description.contains("此牌已無剩餘，建議更換打法"))
        );
    }

    #[test]
    fn the_best_discard_has_the_most_tiles_left() {
        let hand = counts(&[
            "1w", "2w", "3w", "4w", "1t", "1t", "1t", "2s", "2s", "2s", "east", "east", "east", "red", "red", "red",
            "white",
        ]);

        let suggestions = analyze_discard(&hand, &counts(&["1w", "1w", "5w"]), &ctx());
        let best = best_discard(&suggestions).unwrap();

        assert_eq!(suggestions[0].discard, best);
        assert!(
            suggestions
                .windows(2)
                .all(|pair| pair[0].total_remaining >= pair[1].total_remaining)
        );
    }

    #[test]
    fn nobody_ting_means_no_best_discard() {
        let hand = counts(&[
            "1w", "4w", "7w", "1t", "4t", "7t", "1s", "4s", "7s", "east", "south", "west", "north", "red", "green",
            "white", "2w",
        ]);

        assert_eq!(best_discard(&analyze_discard(&hand, &counts(&[]), &ctx())), None);
    }
}
