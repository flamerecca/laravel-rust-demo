use crate::actions::mahjong::tile::Tile;
use crate::actions::mahjong::winning::{Decomposition, Meld};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Wind(pub u8);

impl Wind {
    pub fn parse(name: &str) -> Option<Self> {
        ["east", "south", "west", "north"]
            .iter()
            .position(|wind| *wind == name)
            .map(|index| Self(index as u8))
    }

    fn tile(self) -> Tile {
        Tile(27 + self.0)
    }

    fn label(self) -> &'static str {
        ["東", "南", "西", "北"][usize::from(self.0)]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Flower(pub u8);

impl Flower {
    pub fn parse(name: &str) -> Option<Self> {
        const NAMES: [&str; 8] = [
            "spring",
            "summer",
            "autumn",
            "winter",
            "plum",
            "orchid",
            "bamboo",
            "chrysanthemum",
        ];

        if let Some(position) = NAMES.iter().position(|flower| *flower == name) {
            return Some(Self(position as u8 + 1));
        }

        let number: u8 = name.strip_prefix('f')?.parse().ok()?;

        (1..=8).contains(&number).then_some(Self(number))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Underwater {
    SeaBed,
    RiverBed,
}

#[derive(Clone, Debug)]
pub struct TaiContext {
    pub wind_of_round: Wind,
    pub wind_of_seat: Wind,
    pub has_flowers: bool,
    pub flowers: Vec<Flower>,
    pub is_self_drawn: bool,
    pub underwater: Option<Underwater>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct TaiItem {
    pub name: String,
    pub tai: u32,
}

pub fn total(items: &[TaiItem]) -> u32 {
    items.iter().map(|item| item.tai).sum()
}

pub fn calculate_tai(decomposition: &Decomposition, ctx: &TaiContext) -> Vec<TaiItem> {
    let mut items = Vec::new();
    let mut add = |name: String, tai: u32| items.push(TaiItem { name, tai });

    if ctx.wind_of_seat.0 == 0 {
        add("莊家".into(), 1);
    }
    if ctx.is_self_drawn {
        add("自摸".into(), 1);
    }
    add("門清".into(), 1);

    let triplets: Vec<Tile> = decomposition
        .melds
        .iter()
        .filter_map(|meld| match meld {
            Meld::Triplet(tile) => Some(*tile),
            Meld::Sequence(_) => None,
        })
        .collect();

    for tile in triplets.iter().filter(|tile| tile.is_wind()) {
        let is_round = *tile == ctx.wind_of_round.tile();
        let is_seat = *tile == ctx.wind_of_seat.tile();
        let label = Wind(tile.0 - 27).label();

        match (is_round, is_seat) {
            (true, true) => add(format!("雙風({label})"), 2),
            (true, false) => add(format!("場風({label})"), 1),
            (false, true) => add(format!("門風({label})"), 1),
            _ => {}
        }
    }

    for tile in triplets.iter().filter(|tile| tile.is_dragon()) {
        let label = ["中", "發", "白"][usize::from(tile.0 - 31)];
        add(format!("三元牌({label})"), 1);
    }

    if triplets.len() == decomposition.melds.len() {
        add("碰碰胡".into(), 4);
    }

    if is_one_suit(decomposition) {
        add("清一色".into(), 8);
    }

    if ctx.has_flowers {
        for (name, tai) in flower_items(&ctx.flowers, ctx.wind_of_seat) {
            add(name, tai);
        }
    }

    match (ctx.underwater, ctx.is_self_drawn) {
        (Some(Underwater::SeaBed), true) => add("海底撈月".into(), 1),
        (Some(Underwater::RiverBed), false) => add("河底撈魚".into(), 1),
        _ => {}
    }

    items
}

fn is_one_suit(decomposition: &Decomposition) -> bool {
    let suit = decomposition.pair.suit();

    suit.is_some()
        && decomposition.melds.iter().all(|meld| match meld {
            Meld::Triplet(tile) | Meld::Sequence(tile) => tile.suit() == suit,
        })
}

fn flower_items(flowers: &[Flower], seat: Wind) -> Vec<(String, u32)> {
    let owned = |number: u8| flowers.contains(&Flower(number));
    let mut items = Vec::new();

    for number in [seat.0 + 1, seat.0 + 5] {
        if owned(number) {
            items.push((format!("正花(f{number})"), 1));
        }
    }

    if (1..=4).all(owned) {
        items.push(("花槓(春夏秋冬)".into(), 2));
    }
    if (5..=8).all(owned) {
        items.push(("花槓(梅蘭竹菊)".into(), 2));
    }
    if (1..=8).all(owned) {
        items.push(("八仙過海".into(), 8));
    }

    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actions::mahjong::winning::{Counts, decompositions};

    fn best(hand: &[&str], ctx: &TaiContext) -> Vec<TaiItem> {
        let tiles: Vec<Tile> = hand.iter().map(|name| Tile::parse(name).unwrap()).collect();
        let counts = Counts::from_tiles(&tiles).unwrap();

        decompositions(&counts)
            .iter()
            .map(|decomposition| calculate_tai(decomposition, ctx))
            .max_by_key(|items| total(items))
            .unwrap()
    }

    fn ctx(round: &str, seat: &str) -> TaiContext {
        TaiContext {
            wind_of_round: Wind::parse(round).unwrap(),
            wind_of_seat: Wind::parse(seat).unwrap(),
            has_flowers: false,
            flowers: Vec::new(),
            is_self_drawn: false,
            underwater: None,
        }
    }

    const HAND: [&str; 17] = [
        "1w", "2w", "3w", "4w", "5w", "6w", "7t", "8t", "9t", "2s", "2s", "2s", "east", "east", "east", "red", "red",
    ];

    fn names(items: &[TaiItem]) -> Vec<&str> {
        items.iter().map(|item| item.name.as_str()).collect()
    }

    #[test]
    fn the_dealer_in_the_east_round_earns_dealer_and_double_wind() {
        let mut ctx = ctx("east", "east");
        ctx.has_flowers = true;
        ctx.flowers = vec![Flower::parse("plum").unwrap(), Flower::parse("orchid").unwrap()];

        let items = best(&HAND, &ctx);

        assert!(names(&items).contains(&"莊家"));
        assert!(names(&items).contains(&"雙風(東)"));
        assert!(names(&items).contains(&"正花(f5)"));
        assert_eq!(total(&items), 1 + 1 + 2 + 1);
    }

    #[test]
    fn without_flowers_no_flower_item_appears() {
        let mut ctx = ctx("east", "south");
        ctx.flowers = vec![Flower(1), Flower(2)];

        let items = best(&HAND, &ctx);

        assert!(
            names(&items)
                .iter()
                .all(|name| !name.contains('花') && !name.contains("八仙"))
        );
    }

    #[test]
    fn the_sea_bed_needs_a_self_drawn_win() {
        let mut ctx = ctx("west", "west");
        ctx.underwater = Some(Underwater::RiverBed);
        ctx.is_self_drawn = true;

        let items = best(&HAND, &ctx);

        assert!(names(&items).contains(&"自摸"));
        assert!(!names(&items).contains(&"河底撈魚"));

        ctx.is_self_drawn = false;
        assert!(names(&best(&HAND, &ctx)).contains(&"河底撈魚"));
    }

    #[test]
    fn a_single_suit_hand_earns_the_pure_suit_bonus() {
        let hand = [
            "1s", "2s", "3s", "4s", "5s", "6s", "7s", "8s", "9s", "1s", "1s", "1s", "2s", "2s", "2s", "3s", "3s",
        ];

        assert!(names(&best(&hand, &ctx("east", "south"))).contains(&"清一色"));
    }

    #[test]
    fn all_eight_flowers_earn_the_eight_immortals() {
        let mut ctx = ctx("east", "east");
        ctx.has_flowers = true;
        ctx.flowers = (1..=8).map(Flower).collect();

        let items = best(&HAND, &ctx);

        assert!(names(&items).contains(&"八仙過海"));
        assert_eq!(items.iter().filter(|item| item.name.starts_with("花槓")).count(), 2);
    }

    #[test]
    fn flower_names_parse_in_both_notations() {
        assert_eq!(Flower::parse("plum"), Some(Flower(5)));
        assert_eq!(Flower::parse("f8"), Some(Flower(8)));
        assert_eq!(Flower::parse("f9"), None);
        assert_eq!(Flower::parse("rose"), None);
    }
}
