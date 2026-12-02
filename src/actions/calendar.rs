#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Locale {
    En,
    ZhTw,
    Ja,
}

impl Locale {
    pub fn parse(locale: &str) -> Option<Self> {
        match locale {
            "en" => Some(Self::En),
            "zh_TW" => Some(Self::ZhTw),
            "ja" => Some(Self::Ja),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::ZhTw => "zh_TW",
            Self::Ja => "ja",
        }
    }

    fn names(self) -> [&'static str; 7] {
        match self {
            Self::En => [
                "Sunday",
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
            ],
            Self::ZhTw => ["星期日", "星期一", "星期二", "星期三", "星期四", "星期五", "星期六"],
            Self::Ja => ["日曜日", "月曜日", "火曜日", "水曜日", "木曜日", "金曜日", "土曜日"],
        }
    }
}

pub fn day_of_week(date: &str, locale: Locale) -> Option<&'static str> {
    let (year, month, day) = parse_date(date)?;
    let offsets = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if month < 3 { year - 1 } else { year };
    let index = (y + y / 4 - y / 100 + y / 400 + offsets[(month - 1) as usize] + day).rem_euclid(7);

    Some(locale.names()[index as usize])
}

fn parse_date(date: &str) -> Option<(i32, i32, i32)> {
    let mut parts = date.split('-');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);

    if parts.next().is_some() || year.len() != 4 || month.len() != 2 || day.len() != 2 {
        return None;
    }

    let (year, month, day): (i32, i32, i32) = (year.parse().ok()?, month.parse().ok()?, day.parse().ok()?);
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };

    (1..=days_in_month).contains(&day).then_some((year, month, day))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_weekday_in_each_locale() {
        assert_eq!(day_of_week("2025-04-22", Locale::En), Some("Tuesday"));
        assert_eq!(day_of_week("2025-04-22", Locale::ZhTw), Some("星期二"));
        assert_eq!(day_of_week("2025-04-22", Locale::Ja), Some("火曜日"));
        assert_eq!(day_of_week("2025-12-25", Locale::ZhTw), Some("星期四"));
    }

    #[test]
    fn rejects_impossible_dates() {
        assert_eq!(day_of_week("2025-02-30", Locale::En), None);
        assert_eq!(day_of_week("invalid", Locale::En), None);
        assert_eq!(day_of_week("2025-1-1", Locale::En), None);
        assert_eq!(day_of_week("2024-02-29", Locale::En), Some("Thursday"));
    }
}
