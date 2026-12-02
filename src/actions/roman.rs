const SYMBOLS: [(u32, &str); 13] = [
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

pub fn to_roman(n: u32) -> Option<String> {
    if !(1..=3999).contains(&n) {
        return None;
    }

    let mut rest = n;
    let mut roman = String::new();

    for (value, symbol) in SYMBOLS {
        while rest >= value {
            roman.push_str(symbol);
            rest -= value;
        }
    }

    Some(roman)
}

pub fn from_roman(roman: &str) -> Option<u32> {
    let values: Vec<u32> = roman.chars().map(symbol_value).collect::<Option<_>>()?;

    let mut total = 0;
    for (index, value) in values.iter().enumerate() {
        match values.get(index + 1) {
            Some(next) if value < next => total -= *value as i64,
            _ => total += *value as i64,
        }
    }

    let total = u32::try_from(total).ok()?;

    (to_roman(total)? == roman).then_some(total)
}

fn symbol_value(symbol: char) -> Option<u32> {
    Some(match symbol {
        'I' => 1,
        'V' => 5,
        'X' => 10,
        'L' => 50,
        'C' => 100,
        'D' => 500,
        'M' => 1000,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_become_roman_numerals() {
        assert_eq!(to_roman(1).as_deref(), Some("I"));
        assert_eq!(to_roman(4).as_deref(), Some("IV"));
        assert_eq!(to_roman(9).as_deref(), Some("IX"));
        assert_eq!(to_roman(58).as_deref(), Some("LVIII"));
        assert_eq!(to_roman(1994).as_deref(), Some("MCMXCIV"));
        assert_eq!(to_roman(3999).as_deref(), Some("MMMCMXCIX"));
        assert_eq!(to_roman(0), None);
        assert_eq!(to_roman(4000), None);
    }

    #[test]
    fn roman_numerals_become_integers() {
        assert_eq!(from_roman("MMMDCCXLIX"), Some(3749));
        assert_eq!(from_roman("IIII"), None);
        assert_eq!(from_roman("VV"), None);
        assert_eq!(from_roman(""), None);
        assert_eq!(from_roman("ABC"), None);
        assert_eq!(from_roman("IC"), None);
    }
}
